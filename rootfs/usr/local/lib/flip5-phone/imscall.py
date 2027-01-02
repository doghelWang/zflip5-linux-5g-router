"""one phone call: INVITE and what follows, SDP, RTP with AMR"""
import ipaddress,os,queue,random,re,socket,struct,threading,time,uuid
import amr
from imssip import hide,pars
OFFER=[(104,'AMR-WB/16000','mode-change-capability=2;max-red=0'),(110,'AMR-WB/16000','octet-align=1;mode-change-capability=2;max-red=0'),(102,'AMR/8000','mode-change-capability=2;max-red=0'),(108,'AMR/8000','octet-align=1;mode-change-capability=2;max-red=0'),(105,'telephone-event/16000','0-15'),(100,'telephone-event/8000','0-15')]
def soon():
    """sound must not wait for other programs"""
    try: os.sched_setscheduler(0,os.SCHED_RR,os.sched_param(15))
    except OSError: pass
class Rtp:
    def __init__(s,me,log): s.k=socket.socket(10,2); s.port=0; s.log=log; s.on=False; s.got=s.sent=s.lost=0; s.to=None; s.to_ip=None; s.skips=0; s.keys=queue.Queue(); s.mute=False; s.rk=socket.socket(10,2); s.their=None; s.cnt=0; s.jit=0.; s.qmax=s.q0=0; s.far=[]; s.ss=random.randrange(1<<32); s.tsn=0; s.octets=0; s.J={}; s.jumps=0; s.stall=0.
    def bind(s,me):
        for _ in range(50):
            p=random.randrange(50000,60000,2)
            try: s.k.bind((me,p)); s.rk.bind((me,p+1)); s.port=p; s.k.settimeout(.5); s.rk.settimeout(.5); return
            except OSError: pass
        raise OSError('no port')
    def start(s,to,pt,wide,octet,mode,evt,mic,out):
        """mic() -> 20 ms of sound, out(sound)"""
        s.to=(str(ipaddress.ip_address(to[0])),to[1]); s.to_ip=socket.inet_pton(10,s.to[0]); s.pt,s.evt=pt,evt; s.c=amr.Amr(wide,octet,mode); s.x=amr.Amr(wide,octet,mode); s.mic,s.out=mic,out
        if s.on: return
        s.on=True; threading.Thread(target=s.rtcp,daemon=True).start(); threading.Thread(target=s.rx,daemon=True).start(); threading.Thread(target=s.tx,daemon=True).start(); threading.Thread(target=s.speak,daemon=True).start()
    def rx(s):
        soon()
        while s.on:
            try: d,a=s.k.recvfrom(4096)
            except socket.timeout: continue
            except OSError: return
            sip=a[0].split('%')[0]
            # Compare remote RTP peer in binary IPv6 form (`inet_pton`): carrier SBCs may advertise
            # non-canonical IPv6 text in SDP vs kernel-formatted `recvfrom` peer addresses.
            try: same_ip=socket.inet_pton(10,sip)==s.to_ip
            except OSError: same_ip=False
            if not same_ip or len(d)<13 or d[0]>>6!=2:
                if s.skips<5: s.skips+=1; s.log('   rtp rx skip(hdr): same_ip=%s port=%d exp_port=%d len=%d v=%d pt=%d exp_pt=%d'%(same_ip,a[1],s.to[1],len(d),d[0]>>6 if d else -1,(d[1]&127) if len(d)>1 else -1,s.pt))
                continue
            n=12+4*(d[0]&15)
            if d[0]&16:
                if len(d)<n+4: continue
                n+=4+4*struct.unpack('>H',d[n+2:n+4])[0]
            if len(d)<=n: continue
            if d[1]&127!=s.pt:
                if s.skips<5: s.skips+=1; s.log('   rtp rx skip(pt): pt=%d exp_pt=%d len=%d'%(d[1]&127,s.pt,len(d)))
                continue
            q,ts,ss=struct.unpack('>HII',d[2:12]); s.got+=1; now=time.monotonic()
            if ss!=s.their: s.their=ss; s.T0=None; s.q0=q; s.cnt=0; s.jit=0.; s.tr=None
            s.cnt+=1; s.qmax=q if s.cnt==1 or (q-s.qmax)&65535<32768 else s.qmax; tr=now*s.x.rate-ts
            if s.tr is not None and abs(tr-s.tr)<s.x.rate: s.jit+=(abs(tr-s.tr)-s.jit)/16
            s.tr=tr
            if s.T0 is None: s.T0=ts
            i=((ts-s.T0+(1<<31))&0xffffffff)-(1<<31)
            for z,f in enumerate(s.c.frames(d[n:])): s.J[i//s.x.n+z]=(now,f)
    def speak(s):
        """The clock of the other side counts, not the packet numbers: in pauses it sends almost nothing, and the pause must stay as long as it was.
        Starts 60 ms behind and takes more only when packets really come unevenly"""
        soon(); at=None; quiet=0; t=time.monotonic(); back=3; late=0; new=-1<<40; sil=bytes(s.x.n*2); sid=8 if not s.x.wide else 9
        while s.on:
            t+=.02; d=t-time.monotonic()
            if d>0: time.sleep(d)
            elif d<-.3: t=time.monotonic()
            K=list(s.J)
            if at is None:
                if not K: s.out(sil); continue
                at=min(K)-back; quiet=9
            f=s.J.pop(at,None); far=max(K)-at if K else 0
            for k in K:
                if k<at: s.J.pop(k,None); late+=1; new=max(new,k)      # came too late
            if late>=3: back=min(10,back+1); at=min(at-1,new+1-back); late=0; new=-1<<40; s.jumps+=1; s.out(s.c.decode(None)); continue      # they are behind us (a stop, a slower clock): wait for them, or everything would be too late from now on
            if far>back+6 and quiet>2: at+=1; f=s.J.pop(at,None) or f      # catches up in a pause
            elif far>40: at=max(K)-back; f=s.J.pop(at,None)
            ft=f[1][0]>>3&15 if f else None
            if f and ft<sid: s.out(s.c.decode(f[1])); quiet=0
            elif f: s.c.decode(f[1]); s.out(sil); quiet=max(quiet,3)
            elif quiet<3: s.lost+=1; quiet+=1; s.out(s.c.decode(None))
            else: s.out(sil); quiet+=1
            at+=1
    def rtcp(s):
        """tells the other side how its sound arrives, and reads how ours arrives there"""
        t=0
        while s.on:
            try: d,a=s.rk.recvfrom(2048); s.report(d)
            except socket.timeout: pass
            except OSError: return
            if time.monotonic()-t>4 and s.sent>20:
                t=time.monotonic(); n=time.time()+2208988800; hi,lo=int(n),int(n%1*(1<<32)); ex=((s.qmax-s.q0)&65535)+1 if s.cnt else 0
                p=struct.pack('>BBHIIIIII',0x81 if s.cnt else 0x80,200,12 if s.cnt else 6,s.ss,hi&0xffffffff,lo,s.tsn&0xffffffff,s.sent,s.octets)
                if s.cnt: p+=struct.pack('>IIIIII',s.their,max(0,ex-s.cnt)&0xffffff,s.qmax,int(s.jit),0,0)
                try: s.rk.sendto(p+struct.pack('>BBHI',0x81,202,2,s.ss)+b'\1\1f\0',(s.to[0],s.to[1]+1))
                except OSError: pass
    def report(s,d):
        i=0
        while i+8<=len(d):
            c,pt,l=struct.unpack('>BBH',d[i:i+4]); e=i+4+l*4; o=i+(28 if pt==200 else 8)
            if pt in(200,201):
                for _ in range(c&31):
                    if o+24>len(d): break
                    ss,x,_,jt,lsr,dl=struct.unpack('>IIIIII',d[o:o+24]); o+=24
                    if ss!=s.ss: continue
                    n=time.time()+2208988800; mid=int(n*65536)&0xffffffff; r=((mid-lsr-dl)&0xffffffff)/65.536 if lsr else None
                    s.far.append(((x>>24)/2.56,x&0xffffff,jt*1000/s.x.rate,r if r and r<5000 else None))
            i=max(e,i+4)
    def quality(s):
        """in words, for the log"""
        o='their sound: %d packets, %d lost, uneven by %.0f ms'%(s.got,max(0,((s.qmax-s.q0)&65535)+1-s.cnt) if s.cnt else 0,s.jit*1000/s.x.rate if s.on or s.cnt else 0)
        if s.far: R=[f[3] for f in s.far if f[3]]; o+='; ours over there: %d lost, uneven by %.0f ms (most %.0f)'%(s.far[-1][1],s.far[-1][2],max(f[2] for f in s.far))+(', way there and back %.0f ms'%(sum(R)/len(R)) if R else '')
        o+='; waited %d times, longest stop here %.0f ms'%(s.jumps,s.stall*1000)
        return o+('' if s.far else '; the other side sends no report')
    def tx(s):
        q=random.randrange(65536); ts=random.randrange(1<<31); ss=s.ss; soon(); st=s.x.n; t=time.monotonic(); first=True; ev=None
        while s.on:
            pcm=s.mic(st)
            if ev is None and s.evt and not s.keys.empty(): ev=['0123456789*#'.index(s.keys.get()),0,ts]
            if ev:
                ev[1]+=1; end=ev[1]>8; p=struct.pack('>BBH',ev[0],(128 if end else 0)|10,min(ev[1],8)*st); s.k.sendto(struct.pack('>BBHII',128,s.evt|(128 if ev[1]==1 else 0),q,ev[2],ss)+p,s.to); ev=None if ev[1]>10 else ev
            else: s.k.sendto(struct.pack('>BBHII',128,s.pt|(128 if first else 0),q,ts,ss)+s.x.encode(bytes(st*2) if s.mute or not pcm else pcm),s.to); first=False
            q=(q+1)&65535; ts=(ts+st)&0xffffffff; s.tsn=ts; s.octets+=32; s.sent+=1; t+=.02; d=t-time.monotonic(); time.sleep(d) if d>0 else None
            s.stall=max(s.stall,-d)
            if d<-.1: k=int(-d/.02); t+=k*.02; ts=(ts+k*st)&0xffffffff      # we were held up: the time that passed counts, it is not sent afterwards
    def stop(s): s.on=False; time.sleep(.05); s.k.close(); s.rk.close()
class Call:
    def __init__(s,ims,mic,out,tell): s.i=ims; s.mic,s.out,s.tell=mic,out,tell; s.id=uuid.uuid4().hex; s.tag=uuid.uuid4().hex[:10]; s.cs=0; s.rtp=Rtp(ims.me,ims.log); s.rtp.bind(ims.me); s.sv=random.randrange(1<<30); s.remote=''; s.rr=[]; s.target=''; s.to=''; s.state='dialing'; s.q=queue.Queue(); s.early=False; s.why=''; s.L=ims.line; s.inv=None; s.iv=''; s.cut=0.
    def sdp(s,use=None):
        L=use or OFFER; a=['v=0','o=- %d %d IN IP6 %s'%(s.sv,s.sv,s.i.me),'s=-','c=IN IP6 '+s.i.me,'b=AS:41','t=0 0','m=audio %d RTP/AVP %s'%(s.rtp.port,' '.join(str(p) for p,_,_ in L)),'b=RS:0','b=RR:2000']
        for p,n,f in L: a+=['a=rtpmap:%d %s'%(p,n+('/1' if n.startswith('AMR') else '')),'a=fmtp:%d %s'%(p,f)]
        return ('\r\n'.join(a+['a=ptime:20','a=maxptime:240','a=sendrecv',''])).encode()
    def media(s,b):
        """their answer: codec and address"""
        t=b.decode('utf8','replace'); m=re.search(r'(?m)^m=audio (\d+) \S+ ([\d ]+)',t)
        if not m: return False
        sec=t[m.start():]; raw_ip=(re.findall(r'(?m)^c=IN IP[46] (\S+)',sec) or re.findall(r'(?m)^c=IN IP[46] (\S+)',t))[0]; ip=str(ipaddress.ip_address(raw_ip)); P=[int(x) for x in m[2].split()]; R={int(a):b for a,b in re.findall(r'(?m)^a=rtpmap:(\d+) (\S+)',sec)}; F={int(a):b.strip() for a,b in re.findall(r'(?m)^a=fmtp:(\d+) (.*)$',sec)}
        pt=next((p for p in P if R.get(p,'').upper().startswith('AMR')),None)
        if pt is None or not int(m[1]): return False
        w=R[pt].upper().startswith('AMR-WB'); f=pars(F.get(pt,'').replace(';',' ; ')); oc=f.get('octet-align')=='1'; ms=[int(x) for x in re.findall(r'\d+',(re.findall(r'mode-set\s*=\s*"?([\d,\s]+)',F.get(pt,'')) or [''])[0])] ; mode=max([x for x in ms if x<=(2 if w else 7)] or ms) if ms else None
        rate='16000' if w else '8000'; ev=next((p for p in P if R.get(p,'').lower()=='telephone-event/'+rate),None) or next((p for p in P if 'telephone-event' in R.get(p,'')),None)
        s.i.log('   sdp: m=%s pt=%d(%s) fmtp=%r ip_changed=%s port=%s dirs=%s'%(m[2],pt,R.get(pt,''),F.get(pt,''),raw_ip!=ip,m[1],re.findall(r'(?m)^a=(sendrecv|sendonly|recvonly|inactive|curr:.*|des:.*)$',sec)))
        s.i.log('   sound: %s, %s, mode %s, keys %s'%('AMR-WB 16 kHz' if w else 'AMR 8 kHz','octet' if oc else 'compact',mode,ev is not None)); s.rtp.start((ip,int(m[1])),pt,w,oc,mode,ev,s.mic,s.out); s.used=[(pt,'AMR-WB/16000' if w else 'AMR/8000',F.get(pt,'') or 'max-red=0')]+([(ev,'telephone-event/'+rate,'0-15')] if ev else []); return True
    def head(s,method,uri,cs=None):
        return ['%s %s SIP/2.0'%(method,uri),s.i.via(),*s.i.common(),'From: '+('<%s>;tag=%s'%(s.me_,s.tag) if s.me_ else s.m.get('to')+('' if 'tag=' in s.m.get('to') else ';tag='+s.tag)),'To: '+(s.to or '<%s>'%s.uri),'Call-ID: '+s.id,'CSeq: %d %s'%(cs or s.cs,method)]
    def ask(s,method,extra=(),body=b'',uri=None,cs=None,wait=True,via=''):
        if cs is None and method not in('ACK','CANCEL'): s.cs+=1
        h=s.head(method,uri or s.target or s.uri,cs)+['Route: '+r for r in s.rr]+list(extra)+['Content-Length: %d'%len(body),'','']; k=(s.id,str(cs or s.cs),method)
        if via: h[1]=via
        if method=='INVITE': s.iv=h[1]      # CANCEL and the answer to a refusal carry the same mark (RFC 3261 9.1, 17.1.1.3)
        q=queue.Queue() if wait else None
        if wait: s.i.wait[k]=q
        s.i.send(s.L,'\r\n'.join(h).encode()+body); return q
    def learn(s,m):
        if m.get('contact'): s.target=(re.findall(r'<([^>]+)>',m.get('contact')) or [s.target])[0]
        if m.all('record-route') and not s.fix: s.rr=[x for v in m.all('record-route') for x in re.findall(r'<[^>]+>',v)][::-1]; s.fix=True
        if 'tag=' in m.get('to'): s.to=m.get('to')
    def dial(s,num):
        i=s.i; s.me_=next((u for u in i.uris if u.startswith('sip:')),i.uris[0] if i.uris else i.pub); s.fix=False
        s.uri='tel:'+num if num.startswith('+') else 'tel:%s;phone-context=%s'%(num,i.dom); s.rr=['<sip:[%s]:%d;lr>'%(i.server,i.pps)]+i.route; s.cs=0
        x=[i.contact(),'P-Preferred-Identity: <%s>'%s.me_,'P-Preferred-Service: urn:urn-7:3gpp-service.ims.icsi.mmtel','Accept-Contact: *;+g.3gpp.icsi-ref="urn%3Aurn-7%3A3gpp-service.ims.icsi.mmtel"','Supported: 100rel,timer','Session-Expires: 1800','Allow: INVITE,ACK,CANCEL,BYE,UPDATE,PRACK,MESSAGE,NOTIFY,OPTIONS,INFO','P-Early-Media: supported','Accept: application/sdp','Require: sec-agree','Proxy-Require: sec-agree','Content-Type: application/sdp']
        s.tell('dialing'); s.q=s.ask('INVITE',x,s.sdp()); s.ic=s.cs; threading.Thread(target=s.follow,daemon=True).start()
    def follow(s):
        end=time.time()+90
        while s.state!='ended' or time.time()<s.cut:
            try: m=s.q.get(timeout=1)
            except queue.Empty:
                if s.state not in('active','ended') and time.time()>end: s.hangup('No answer')
                continue
            s.i.log('  <-',hide(m.first)+(' + sound' if m.body else ''))
            for n in('warning','reason'): m.get(n) and s.i.log('    ',n,hide(m.get(n)))
            if 100<m.code<200:
                s.learn(m)
                if s.state!='ended' and m.body and 'sdp' in m.get('content-type') and not s.rtp.on: s.media(m.body)
                if '100rel' in m.get('require').lower() and m.get('rseq'): s.ask('PRACK',['RAck: %s %s'%(m.get('rseq'),m.get('cseq'))])
                if m.code in(180,183) and s.state=='dialing': s.state='ringing' if m.code==180 else s.state; s.tell(s.state)
            elif 200<=m.code<300:
                s.learn(m); s.ask('ACK',cs=s.ic,wait=False)
                if s.state=='ended': s.ask('BYE',wait=False); return      # taken in the same moment as he hung up
                if m.body and not s.rtp.on: s.media(m.body)
                if s.state!='ended' and s.state!='active': s.state='active'; s.tell('active')
            elif m.code>=300:
                s.to=m.get('to') or s.to; s.ask('ACK',cs=s.ic,wait=False,uri=s.uri,via=s.iv); s.cut=0.; s.end({486:'Busy',600:'Busy',603:'Declined',404:'This number does not exist',480:'Cannot be reached now',487:'Call ended'}.get(m.code,'Not connected (%d)'%m.code))
    def end(s,why):
        if s.state=='ended': return
        s.state='ended'; s.why=why; s.rtp.stop(); s.tell('ended')
    def hangup(s,why='Call ended'):
        if s.state=='active': q=s.ask('BYE')
        elif s.state!='ended':
            h=s.head('CANCEL',s.uri,s.ic)+['Route: '+r for r in s.rr]+['Content-Length: 0','','']; h[1]=s.iv or h[1]; s.cut=time.time()+8; s.i.send(s.L,'\r\n'.join(h).encode())
        s.end(why)
    # ---- incoming call handling (restrict `183 Session Progress` to precondition/QoS offers)
    def incoming(s,m,L):
        s.L=L; s.m=m; s.state='incoming'; s.id=m.get('call-id'); s.to=m.get('from'); s.me_=''; s.fix=True; s.rr=[x for v in m.all('record-route') for x in re.findall(r'<[^>]+>',v)]; s.target=(re.findall(r'<([^>]+)>',m.get('contact')) or [''])[0]; s.uri=s.target; s.rseq=0; s.ans_sdp=b''
        s.i.reply(m,L,100,'Trying')
        req=m.get('require').lower(); sup=m.get('supported').lower(); rel='100rel' in req
        ex=[s.i.contact()]
        if rel: s.rseq+=1; ex+=['Require: 100rel','RSeq: %d'%s.rseq]
        if ('precondition' in req or (m.body and b'a=des:qos' in m.body)) and m.body and s.media(m.body):
            s.ans_sdp=s.sdp(s.used); s.i.reply(m,L,183,'Session Progress',s.tag,ex+['Content-Type: application/sdp'],s.ans_sdp)
            r180=[s.i.contact()]
            if rel: s.rseq+=1; r180+=['Require: 100rel','RSeq: %d'%s.rseq]
            s.i.reply(m,L,180,'Ringing',s.tag,r180)
        else: s.i.reply(m,L,180,'Ringing',s.tag,ex)
    def answer(s):
        m=s.m; b=s.ans_sdp
        if not b:
            if m.body and s.media(m.body): b=s.sdp(s.used)
            elif not m.body: b=s.sdp()
            else: s.i.reply(m,s.L,488,'Not Acceptable Here',s.tag); return s.end('No common speech codec')
        s.i.reply(m,s.L,200,'OK',s.tag,[s.i.contact(),'Allow: INVITE,ACK,CANCEL,BYE,UPDATE,PRACK,INFO,OPTIONS','Content-Type: application/sdp'],b); s.state='active'; s.tell('active')
    def reject(s): s.i.reply(s.m,s.L,603,'Decline',s.tag); s.end('Declined')
    def request(s,m,L):
        """something from the other side within this call"""
        if m.method=='CANCEL' and s.state=='incoming': s.i.reply(m,L,200,'OK',s.tag); s.i.reply(s.m,s.L,487,'Request Terminated',s.tag); s.end('Missed call')
        elif m.method=='ACK' and m.body and not s.rtp.on: s.media(m.body)
        elif m.method=='BYE': s.i.reply(m,L,200,'OK',s.tag); s.end('Call ended')
        elif m.method in('UPDATE','INVITE'):
            b=b''
            if m.body and s.rtp.on: b=s.sdp(s.used)
            s.i.reply(m,L,200,'OK',s.tag,[s.i.contact()]+(['Content-Type: application/sdp'] if b else []),b)
        elif m.method!='ACK': s.i.reply(m,L,200,'OK',s.tag)
