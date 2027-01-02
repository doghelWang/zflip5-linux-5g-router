"""WeChat voice and video calls for flip5-phone: talks to the WeChat program on this phone (agent-wechat, "calls" protocol 5).
Line = the connection that stays open while WeChat is signed in; Call = one call, used by flip5-phone like a normal phone call.
Names, ids and what is said or seen are never written to the log or to a file."""
import base64,json,os,queue,re,select,socket,struct,subprocess,threading,time,urllib.parse,uuid
API=('127.0.0.1',int(os.environ.get('WX_PORT','6174'))); DATA=os.environ.get('WX_DATA','/var/lib/flip5-wechat'); STATE=os.environ.get('WX_RUN','/run/flip5-wechat')+'/state.json'; SHM='/dev/shm/flip5-wxcall'
VIDEO=os.environ.get('WX_VIDEO','/usr/local/lib/flip5-phone/flip5-wxvideo'); FMT=dict(sampleRate=16000,channels=1,frameMs=20)
CAPS=dict(sendCodecs=['h264'],receiveCodecs=['h264','h265'],maxWidth=640,maxHeight=480,maxFps=15)
def token(): return open(DATA+'/data/api-token').read().strip()
def http(p):
    import urllib.request
    r=urllib.request.Request('http://%s:%d/v1%s'%(*API,p),headers={'Authorization':'Bearer '+token()})
    with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(r,timeout=8) as f: return json.loads(f.read(8_000_000) or b'null')
class Ws:
    """a small WebSocket client"""
    def __init__(s,path):
        s.k=socket.create_connection(API,6); s.b=b''; s.lock=threading.Lock(); key=base64.b64encode(os.urandom(16)).decode(); s.dead=False
        s.k.sendall(('GET %s HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: %s\r\nSec-WebSocket-Version: 13\r\nAuthorization: Bearer %s\r\n\r\n'%(path,key,token())).encode())
        while b'\r\n\r\n' not in s.b:
            d=s.k.recv(4096)
            if not d: raise OSError('no answer from the WeChat program')
            s.b+=d
        h,s.b=s.b.split(b'\r\n\r\n',1); c=h.split(b' ',2)[1]
        if c!=b'101': s.k.close(); raise OSError('the WeChat program refuses calls (%s)'%c.decode())
        s.k.setsockopt(6,1,1); s.k.settimeout(75)      # it sends a ping every 15 s
    def need(s,n):
        while len(s.b)<n:
            d=s.k.recv(262144)
            if not d: raise OSError('connection closed')
            s.b+=d
        x,s.b=s.b[:n],s.b[n:]; return x
    def frame(s,op,d):
        m=os.urandom(4); n=len(d); h=bytes([128|op])+(bytes([128|n]) if n<126 else b'\xfe'+struct.pack('>H',n) if n<65536 else b'\xff'+struct.pack('>Q',n))+m
        if n: d=(int.from_bytes(d,'little')^int.from_bytes((m*(n//4+1))[:n],'little')).to_bytes(n,'little')
        with s.lock: s.k.sendall(h+d)
    def send(s,o): s.frame(2,o) if isinstance(o,(bytes,bytearray)) else s.frame(1,json.dumps(o).encode())
    def get(s):
        """next message: dict or bytes"""
        buf=b''; kind=0
        while 1:
            a,b=s.need(2); n=b&127
            if n==126: n=struct.unpack('>H',s.need(2))[0]
            elif n==127: n=struct.unpack('>Q',s.need(8))[0]
            if n>4_000_000: raise OSError('message too long')
            d=s.need(n); op=a&15
            if op==9: s.frame(10,d); continue
            if op==10: continue
            if op==8: raise OSError('closed by the WeChat program')
            kind=op or kind; buf+=d
            if a&128: return json.loads(buf) if kind==1 else buf
    def close(s):
        s.dead=True
        try: s.frame(8,b'\x03\xe8')
        except OSError: pass
        try: s.k.shutdown(2)
        except OSError: pass
        s.k.close()
class Video:
    """the picture program: draws the other side, films this one"""
    def __init__(s,call,log):
        s.c=call; s.log=log; s.p=None; s.lock=threading.Lock(); s.on=False; s.fmt=(0,640,480,15,0)
        s.q=queue.Queue(60); threading.Thread(target=s.run,daemon=True).start()
    def run(s):
        a=['-','-']; pw='/sys/bus/platform/devices/ac15000.cci/power/control'; s.pw=''
        if os.environ.get('WX_CAMERA')=='test': a=['test','-']
        else:
            try:
                if os.path.exists('/run/flip5-watch.json'): raise OSError('the home guard is using the camera')
                subprocess.run(['/usr/local/sbin/flip5-camera','start'],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,timeout=40); src=open('/usr/local/sbin/flip5-photo').read(); i=src.index('def main():'); g={}
                import sys,types; old=sys.argv; sys.argv=['x','--small','/run/x.jpg']
                try: exec(compile(src[:i],'flip5-photo','exec'),g)
                finally: sys.argv=old
                open(pw,'w').write('on'); s.pw=pw; g['mode'](2104,1560); a=[g['V'],g['SD']]
            except (Exception,SystemExit) as e: s.log('camera:',str(e)[:80]); s.c.nocam()
        if s.c.over: return s.off()
        try: t=int(json.load(open('/etc/flip5/camera.json'))['rotate'])
        except Exception: t=270
        try: t+=180*bool(json.load(open('/etc/flip5/cover.json')).get('flip'))
        except Exception: pass
        s.p=subprocess.Popen([VIDEO,*a,str(t%360)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL); s.t=t%360; s.on=True; s.say('S',' '.join(map(str,s.fmt)).encode()); s.say('C',b'1' if s.c.cam else b'0')
        threading.Thread(target=s.feed,daemon=True).start(); f=s.p.stdout; s.c.started and s.c.tell('')
        while 1:
            h=f.read(8)
            if len(h)<8: break
            n=struct.unpack('<I',h[4:])[0]; d=f.read(n)
            if h[:1]==b'F': s.c.picture(d,h[1])
            elif h[:1]==b'N': s.c.want_key()
            elif h[:1]==b'I': s.log('video:',d.decode())
        s.on=False; s.p.wait(); s.off(); s.c.over or s.c.tell('')
    def off(s):
        if s.pw:
            try: open(s.pw,'w').write('auto')
            except OSError: pass
            s.pw=''
    def feed(s):
        while s.on:
            try: x=s.q.get(timeout=.5)
            except queue.Empty: continue
            try: s.p.stdin.write(x); s.p.stdin.flush()
            except (OSError,ValueError): return
    def say(s,t,d=b'',fl=0):
        x=t.encode()+bytes([fl,0,0])+struct.pack('<I',len(d))+d
        try: s.q.put_nowait(x)
        except queue.Full:      # far behind: throw the old pictures away and ask for a whole one
            while not s.q.empty(): s.q.get()
            s.c.want_key()
    def end(s):
        if s.p and s.p.poll() is None:
            s.say('Q')
            try: s.p.wait(2.5)
            except subprocess.TimeoutExpired: s.p.kill()
class Call:
    """one call, seen from flip5-phone. tell(state): dialing, ringing, incoming, active, ended"""
    wx=True
    def __init__(s,line,mic,out,tell,video,cid='',rev=0): s.l=line; s.mic,s.out,s.tell=mic,out,tell; s.video=video; s.id=cid; s.inc=bool(cid); s.gone=False; s.rev=rev; s.tok=''; s.why='Call ended'; s.over=False; s.m=None; s.muted=False; s.cam=video; s.far_cam=video; s.far_mute=False; s.nocamera=False; s.got=s.sent=0; s.vg=s.vs=0; s.v=None; s.tr={}; s.seq={}; s.started=False; s.mine=False; s.t=0; s.cnt=0; s.rtp=s
    def quality(s): return 'heard %.0f s, sent %.0f s, pictures %d in, %d out'%(s.got/50,s.sent/50,s.vg,s.vs)
    # orders
    def dial(s,who):
        r=s.l.ask('call.dial',target=dict(kind='direct',contactId=who),callType='video' if s.video else 'voice',**(dict(cameraEnabled=True) if s.video else {}))
        s.claim(r) if r.get('status')=='accepted' else s.end({'busy':'You are already in a WeChat call','unsupported':'This contact cannot be called','forbidden':'WeChat does not allow this call'}.get(r.get('code'),'WeChat did not accept the call'))
    def answer(s,video=True):
        s.cam=s.video and video; r=s.l.ask('call.answer',callId=s.id,expectedRevision=s.rev,**(dict(cameraEnabled=s.cam) if s.video else {}))
        if r.get('status')!='accepted':
            if r.get('code')=='outcome_unknown': s.finish()
            else: s.gone=True; s.l.drop(s)
        s.claim(r) if r.get('status')=='accepted' else s.end({'already_claimed':'Answered on another device','offer_expired':'The caller has hung up','stale':'The caller has hung up'}.get(r.get('code'),'The call could not be answered'))
    def claim(s,r):
        s.mine=True; s.id=r.get('callId') or s.id; s.tok=r.get('ownerToken') or ''; s.l.late(s)
        if s.over: s.finish()      # he hung up while it was still being set up
    def reject(s): s.end('Declined'); s.finish()
    def hangup(s,why='Call ended'):
        if s.over: return
        s.end(why); s.finish()
    def finish(s):
        """really ends it at WeChat. A call must never go on unseen: when nothing helps, the connection is closed, that ends it too"""
        if not s.id or s.gone: return
        def go():
            for i in range(6):
                if s.gone: return
                k='call.reject' if s.inc and not s.mine else 'call.hangup' if s.inc or s.started else 'call.cancel'
                r=s.l.ask(k,callId=s.id,expectedRevision=s.rev)
                if r.get('status')!='error': return
                if r.get('code') not in('stale','outcome_unknown','busy','media_not_ready','invalid_request'): break
                time.sleep(.25)
            if s.mine and not s.gone and s.l.w: s.l.log('the call did not end, closing the connection'); s.l.w.close()
        threading.Thread(target=go,daemon=True).start()
    @property
    def mute(s): return s.muted
    @mute.setter
    def mute(s,on): s.muted=on; s.id and s.mine and s.l.ask('call.mute',wait=False,callId=s.id,muted=on)
    def nocam(s): s.cam=False; s.nocamera=True; s.l.ask('call.camera',wait=False,callId=s.id,enabled=False); s.tell('')
    def camera(s,on):
        if on and s.nocamera: return
        s.cam=on; s.l.ask('call.camera',wait=False,callId=s.id,enabled=on); s.v and s.v.say('C',b'1' if on else b'0')
    def want_key(s):
        t=next((i for i,x in s.tr.items() if x['media']=='video' and x['direction']=='receive'),None)
        if s.m and t and time.monotonic()-s.t>1:
            s.t=time.monotonic()
            try: s.m.send(dict(type='video.request_keyframe',trackId=t))
            except OSError: pass
    # events of the line
    def state(s,v):
        s.rev=v.get('revision',s.rev); st=v['state']
        if st in('ended','uncertain'): s.gone=True; s.l.drop(s)
        if s.over: return
        if st=='ringing' and not s.started and s.mine and v.get('direction')=='outgoing': s.tell('ringing')
        elif st=='connected' and s.mine and not s.started: s.started=True; threading.Thread(target=s.media,daemon=True).start()
        elif st in('ending','ended','uncertain'): s.end(s.why if s.why!='Call ended' else {True:'Call ended',False:'Answered on another device' if v.get('direction')=='incoming' and st!='ended' else 'Missed call' if v.get('direction')=='incoming' and not s.mine else 'No answer' if not s.started else 'Call ended'}[s.started])
    def peer(s,k):
        w={'busy':'The line is busy','rejected':'Declined','no_response':'No answer','cancelled':'Missed call' if not s.mine else 'Call ended'}.get(k)
        if w and not s.started: s.why=w
        if k in('acknowledged','invited') and s.mine and not s.started: s.tell('ringing')
    def control(s,c):
        if c.get('kind')=='camera': s.far_cam=bool(c.get('enabled'))
        elif c.get('kind')=='microphone': s.far_mute=bool(c.get('muted'))
        s.tell('')
    def end(s,why):
        if s.over: return
        s.over=True; s.why=why; m,s.m=s.m,None; m and m.close(); s.v and s.v.end(); s.tell('ended')
    # sound and picture
    def head(s,t,kind,fl,d):
        q=s.seq[t['id']]=s.seq.get(t['id'],-1)+1; return b'WXCM'+struct.pack('>BBHIIQQI',3,kind,fl,t['id'],t['generation'],q,int(time.monotonic()*1e6),len(d))+d
    def track(s,t):
        if t.get('direction')=='send' and s.m and (t['media']=='audio' or t.get('active',True)) and s.tr.get(t['id'],{}).get('generation')!=t['generation']: s.m.send(dict(type='track.start',trackId=t['id'],generation=t['generation'])); s.seq.pop(t['id'],None)
        s.tr[t['id']]=t
        if t['media']=='video' and t['direction']=='send' and s.v: f=t['format']; s.v.fmt=(f.get('rotationDegrees') or 0,f['maxWidth'],f['maxHeight'],f['maxFps'],f.get('bitrateKbps') or 0); s.v.say('S',' '.join(map(str,s.v.fmt)).encode()); s.v.say('K')
    def media(s):
        try:
            m=Ws('/v1/accounts/%s/calls/%s/media'%(urllib.parse.quote(s.l.a,safe=''),urllib.parse.quote(s.id,safe=''))); m.send(dict(type='media.attach',supportedProtocolVersions=[3,4,5],clientId=s.l.me,ownerToken=s.tok)); s.m=m
            if s.over: return m.close()
            if s.video: s.v=Video(s,s.l.log)
            while 1:
                x=m.get()
                if isinstance(x,bytes): s.packet(x); continue
                k=x.get('type')
                if k=='media.ready':
                    for t in x['sendTracks']+x['receiveTracks']: s.track(t)
                    s.tell('active'); threading.Thread(target=s.speak,daemon=True).start(); s.muted and s.l.ask('call.mute',wait=False,callId=s.id,muted=True)
                elif k in('track.added','track.updated'): s.track(x['track'])
                elif k=='track.removed': s.tr.pop(x.get('trackId'),None)
                elif k=='video.keyframe_requested': s.v and s.v.say('K')
                elif k=='call.error': s.l.log('media:',x.get('code'))
        except (OSError,ValueError,KeyError) as e:
            if not s.over: s.l.log('media connection:',str(e)[:90]); s.hangup('Connection lost')
    def packet(s,b):
        if len(b)<36 or b[:4]!=b'WXCM' or b[4]!=3: return
        kind,fl,tid,gen,_,_,n=struct.unpack('>BHIIQQI',b[5:36]); d=b[36:36+n]
        if kind==1:
            for i in range(0,len(d)-1,640): s.got+=1; s.cnt=s.got; s.out(d[i:i+640])
        elif kind in(2,3) and s.v: s.vg+=1; s.far_cam or s.control(dict(kind='camera',enabled=True)); s.v.say('5' if kind==2 else 'H',d,fl&12)
    def speak(s):
        """20 ms of the microphone at a time, in step with the clock"""
        nx=time.monotonic()
        while s.m and not s.over:
            x=s.mic(320); nx+=.02; w=nx-time.monotonic()
            if w>0: time.sleep(w)
            elif w<-.3: nx=time.monotonic()
            t=next((t for t in list(s.tr.values()) if t['media']=='audio' and t['direction']=='send'),None)
            if not t or not s.m: continue
            try: s.m.send(s.head(t,1,0,bytes(640) if x is None or s.muted else x)); s.sent+=1
            except (OSError,AttributeError): return
    def picture(s,d,fl):
        t=next((t for t in list(s.tr.values()) if t['media']=='video' and t['direction']=='send'),None)
        if not t or not t.get('active',True) or not s.m or not s.cam: return
        try: s.m.send(s.head(t,3,fl&15,d)); s.vs+=1
        except (OSError,AttributeError): pass
class Line:
    """arrive(call, contact id) is called for every incoming call"""
    def __init__(s,arrive,log,changed=lambda:None): s.arrive=arrive; s.changed=changed; s.log=log; s.w=None; s.a=s.me=''; s.on=False; s.calls={}; s.wait={}; s.early={}; s.why=''; threading.Thread(target=s.keep,daemon=True).start()
    def signed_in(s):
        try: return json.load(open(STATE)).get('state')=='on'
        except (OSError,ValueError): return False
    def keep(s):
        n=0
        while 1:
            if not s.signed_in(): n=0; time.sleep(5); continue
            try: s.session(); n=0
            except (OSError,ValueError,KeyError,IndexError) as e:
                if str(e)!=s.why: s.why=str(e); s.log('WeChat calls:',s.why[:100])
            s.on=False; s.w=None; s.changed()
            for c in list(s.calls.values()): c.gone=True; c.end('Connection lost')
            s.calls.clear(); s.early.clear()
            for q in list(s.wait.values()): q.put(dict(status='error',code='closed'))
            n+=1; time.sleep(min(60,2*n))
    def session(s):
        L=http('/accounts'); L=L.get('items',L.get('accounts',[])) if isinstance(L,dict) else L; s.a=L[0]['id']; w=Ws('/v1/accounts/%s/calls/socket'%urllib.parse.quote(s.a,safe='')); w.send(dict(type='call.hello',supportedProtocolVersions=[3,4,5])); h=w.get()
        if h.get('type')!='hello': raise OSError('the WeChat program speaks another version')
        s.me=h['clientId']; s.w=w; s.on=True; s.why=''; s.changed(); s.tx('call.ready',ready=True,format=FMT,scope=dict(kind='all'),video=CAPS); s.log('WeChat calls ready')
        if h.get('currentOffer'): s.offer(h['currentOffer'])
        try:
            while 1: s.event(w.get())
        finally: w.close()
    def tx(s,kind,**k): r=uuid.uuid4().hex[:12]; s.w.send(dict(type=kind,requestId=r,**k)); return r
    def ask(s,kind,wait=True,**k):
        """order to the WeChat program -> its answer. Never repeated by itself"""
        if not s.w: return dict(status='error',code='closed')
        r=uuid.uuid4().hex[:12]; q=s.wait[r]=queue.Queue()
        try:
            s.w.send(dict(type=kind,requestId=r,**k)); return q.get(timeout=25) if wait else {}
        except (OSError,queue.Empty,AttributeError): return dict(status='error',code='outcome_unknown')
        finally: s.wait.pop(r,None)
    def late(s,c):
        """events that came before the answer to our order"""
        s.calls[c.id]=c; [s.event(e) for e in s.early.pop(c.id,[])]
    def drop(s,c): s.calls.pop(c.id,None)
    def offer(s,o):
        if o.get('kind')!='direct' or o['callId'] in s.calls:
            if o['callId'] in s.calls: s.calls[o['callId']].rev=o['revision']
            return
        c=s.arrive(o['callId'],o['revision'],o['callType']=='video',o['callerId'])
        if c: s.calls[o['callId']]=c
    def event(s,e):
        if not isinstance(e,dict): return
        k=e.get('type')
        if k=='command.result':
            q=s.wait.get(e.get('requestId')); q and q.put(e)
            if e.get('status')=='error' and not q: s.log('order refused:',e.get('code'))
        elif k=='call.offered': s.offer(e['offer'])
        elif k in('call.state','call.control','call.peer_status'):
            i=e['call']['callId'] if k=='call.state' else e['callId']; c=s.calls.get(i)
            if not c: s.early.setdefault(i,[]).append(e); len(s.early)>8 and s.early.pop(next(iter(s.early))); return
            c.state(e['call']) if k=='call.state' else c.control(e['control']) if k=='call.control' else c.peer(e['status']['kind'])
        elif k=='call.error': s.log('line:',e.get('code'))
def name(i):
    """how this contact is called in the list, else empty"""
    try:
        d=json.load(open(STATE))
        for k in('chats','contacts'):
            for x in d.get(k) or []:
                if x.get('id')==i and x.get('name'): return x['name']
    except (OSError,ValueError): pass
    return ''
