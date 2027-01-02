"""login at the operator's voice service (SIP REGISTER with the SIM, AKAv1-MD5, ipsec-3gpp) and the plain SIP things around it"""
import base64,hashlib,os,queue,re,select,socket,struct,subprocess,threading,time,uuid
import imsnet
def md5(b): return hashlib.md5(b if isinstance(b,bytes) else b.encode()).hexdigest()
def ident():
    """IMSI and IMEI from the modem; they go only to the operator"""
    f=lambda *a:subprocess.run(['mmcli',*a,'-K'],capture_output=True,text=True).stdout; m=f('-m','any'); g=lambda t,k:(re.search(r'%s\s*:\s*(\S+)'%re.escape(k),t) or ['','--'])[1]
    return g(f('-i',g(m,'modem.generic.sim').rsplit('/',1)[-1]),'sim.properties.imsi'),g(m,'modem.3gpp.imei')
class Msg:
    def __init__(s,b):
        h,_,s.body=b.partition(b'\r\n\r\n'); L=re.sub(r'\r\n[ \t]+',' ',h.decode('utf8','replace')).split('\r\n'); s.first=L[0]; s.h=[(k.strip().lower(),v.strip()) for k,v in (l.split(':',1) for l in L[1:] if ':' in l)]
        s.code=int(s.first.split()[1]) if s.first.startswith('SIP/') else 0; s.method='' if s.code else s.first.split()[0]
    S={'v':'via','f':'from','t':'to','i':'call-id','m':'contact','c':'content-type','l':'content-length','k':'supported','e':'content-encoding'}
    def all(s,n): return [v for k,v in s.h if s.S.get(k,k)==n]
    def get(s,n,d=''): return next(iter(s.all(n)),d)
def pars(t): return {k.lower():(a if a or q else b) for k,q,a,b in re.findall(r'([\w-]+)\s*=\s*(")?(?:(?<=")([^"]*)"|([^\s,;"]*))',t)}
class Line:
    """one TCP connection carrying SIP"""
    def __init__(s,k): s.k=k; s.b=b''
    def send(s,b): s.k.sendall(b)
    def read(s,t):
        end=time.time()+t
        while 1:
            s.b=s.b.lstrip(b'\r\n'); i=s.b.find(b'\r\n\r\n')
            if i>=0:
                m=re.search(rb'(?im)^(?:content-length|l)\s*:\s*(\d+)',s.b[:i]); n=i+4+(int(m[1]) if m else 0)
                if len(s.b)>=n: x,s.b=s.b[:n],s.b[n:]; return Msg(x)
            s.k.settimeout(max(.05,end-time.time()))
            try: d=s.k.recv(65536)
            except socket.timeout: return None
            if not d: raise OSError('connection closed')
            s.b+=d
            if len(s.b)>1<<20: raise OSError('message too long')
class UdpLine:
    """one UDP peer carrying SIP"""
    def __init__(s,k,a): s.k,s.a=k,a
    def send(s,b): s.k.sendto(b,s.a)
def hide(t):
    """for the log: no numbers, no addresses, no secrets"""
    t=re.sub(r'(?i)(imei:)[\d-]+',r'\1<number>',t); t=re.sub(r'(?i)(cell-id-3gpp=)[^;\s]+',r'\1…',t); t=re.sub(r'(nonce|response|cnonce|opaque|auts|nextnonce|ck|ik)="[^"]*"',r'\1="…"',t); t=re.sub(r'\d{7,}','<number>',t); return re.sub(r'\[?[0-9a-fA-F]{1,4}(?::[0-9a-fA-F]{0,4}){3,7}\]?','<addr>',t)
def shut(k):
    """closes at once, also when another thread is still waiting on it (a plain close would keep the port taken)"""
    for f in(lambda:k.setsockopt(1,13,struct.pack('ii',1,0)),lambda:k.shutdown(2),k.close):
        try: f()
        except OSError: pass
def cell_info(q=None):
    """Query live 3GPP access type + utran-cell-id-3gpp via QMI NAS Get System Info (0x4D).
    Note: `q` should be opened in the host netns before entering `ims` netns because QRTR is netns-isolated.
    Required in `P-Access-Network-Info` on VoNR/VoLTE networks so S-CSCF pre-paging (`OPTIONS`) dispatches `INVITE`."""
    try:
        q=q or imsnet.Qmi(3); e,T=q.ask(0x4D,t=3)
        if e: return None,None
        if 0x50 in T and 0x5e in T and 0x5f in T and len(T[0x50])>=3 and len(T[0x5e])>=8:
            plmn=T[0x5f][1:7].split(b'\xff')[0].decode('ascii','ignore')
            tac=T[0x50][:3].hex()
            nci='%09x'%(struct.unpack('<Q',T[0x5e][:8])[0]&0xfffffffff)
            if len(plmn)>=5: return '3GPP-NR-TDD',plmn+tac+nci
        if 0x18 in T and len(T[0x18])>=29:
            b=T[0x18]
            cid_v=b[11]; cid=struct.unpack_from('<I',b,12)[0]; plmn=b[20:26].split(b'\xff')[0].decode('ascii','ignore'); tac_v=b[26]; tac=struct.unpack_from('<H',b,27)[0]
            if cid_v and tac_v and len(plmn)>=5: return '3GPP-E-UTRAN-FDD','%s%04x%07x'%(plmn,tac,cid&0xfffffff)
    except Exception: pass
    return None,None
def keepalive(k):
    k.setsockopt(1,9,1); [k.setsockopt(6,o,v) for o,v in((4,240),(5,20),(6,3))]
class Ims:
    n=0
    def __init__(s,b,imsi,imei,log=print):
        s.b,s.log=b,log; s.dom='ims.mnc%s.mcc%s.3gppnetwork.org'%(imsi[3:5].zfill(3),imsi[:3]); s.priv=imsi+'@'+s.dom; s.pub='sip:'+s.priv; s.me=b.ip; s.imei=imei; s.cid=uuid.uuid4().hex; s.cseq=0; s.tag=uuid.uuid4().hex[:10]; s.esp=None; s.nc=0; s.pc=5062+(os.getpid()+Ims.n*7)%800*2; Ims.n+=1; s.ps=s.pc+1; s.uris=[]; s.route=[]; s.line=None; s.exp=0; s._pani=(0,''); s.nas=None
        s.inst='<urn:gsma:imei:%s-%s-0>'%(imei[:8],imei[8:14])
    def pani(s):
        now=time.monotonic()
        if now-s._pani[0]<5 and s._pani[1]: return s._pani[1]
        acc,cid=cell_info(s.nas)
        if acc and cid: val='%s;utran-cell-id-3gpp=%s'%(acc,cid)
        else:
            rat=getattr(s,'rat','5gnr')
            val='3GPP-E-UTRAN-FDD' if 'lte' in rat else '3GPP-NR-TDD'
        s._pani=(now,val); return val
    def reg(s,port,auth,sec,extra=(),exp=600000):
        s.cseq+=1; u='sip:'+s.dom
        h=['REGISTER %s SIP/2.0'%u,'Via: SIP/2.0/TCP [%s]:%d;branch=z9hG4bK%s;rport'%(s.me,port,uuid.uuid4().hex[:14]),'Max-Forwards: 70','From: <%s>;tag=%s'%(s.pub,s.tag),'To: <%s>'%s.pub,'Call-ID: %s'%s.cid,'CSeq: %d REGISTER'%s.cseq,
           'Contact: <sip:[%s]:%d;transport=tcp>;+sip.instance="%s";+g.3gpp.icsi-ref="urn%%3Aurn-7%%3A3gpp-service.ims.icsi.mmtel";audio;+g.3gpp.smsip;+g.3gpp.mid-call;+g.3gpp.srvcc-alerting;expires=%d'%(s.me,port,s.inst,exp),'Expires: %d'%exp,'Authorization: '+auth,'Supported: path,gruu,sec-agree,100rel,timer','Require: sec-agree','Proxy-Require: sec-agree','Security-Client: '+sec,'Allow: INVITE,ACK,CANCEL,BYE,UPDATE,PRACK,MESSAGE,NOTIFY,OPTIONS,INFO,REFER','P-Access-Network-Info: '+s.pani(),'User-Agent: flip5',*extra,'Content-Length: 0','','']
        return '\r\n'.join(h).encode()
    def offer(s,uc,us,pc): return ','.join('ipsec-3gpp;alg=%s;ealg=%s;prot=esp;mod=trans;spi-c=%d;spi-s=%d;port-c=%d;port-s=%d'%(a,e,uc,us,pc,s.ps) for a in('hmac-sha-1-96','hmac-md5-96') for e in('aes-cbc','null'))
    def proof(s):
        """the Authorization line for the question we have answered last; every use has its own number"""
        p=s.q; s.nc+=1; nc='%08x'%s.nc; cn=uuid.uuid4().hex[:16]; u='sip:'+s.dom; ha2=md5('REGISTER:'+u)
        if 'auth' in (p.get('qop') or ''): r=md5('%s:%s:%s:%s:auth:%s'%(s.ha1,p['nonce'],nc,cn,ha2)); more=',qop=auth,nc=%s,cnonce="%s"'%(nc,cn)
        else: r=md5('%s:%s:%s'%(s.ha1,p['nonce'],ha2)); more=''
        return 'Digest username="%s",realm="%s",uri="%s",nonce="%s",response="%s",algorithm=%s'%(s.priv,s.realm,u,p['nonce'],r,p.get('algorithm','AKAv1-MD5'))+more+(',opaque="%s"'%p['opaque'] if p.get('opaque') else '')
    def solve(s,m):
        """401: the SIM answers. (keys of this login, the server's choice of encryption, Security-Verify), or None when the SIM's counter is out of step"""
        p=pars(m.get('www-authenticate')); n=base64.b64decode(p['nonce']+'==='); ok,auts=imsnet_sim(n[:16],n[16:32])
        if auts is not None: s.log('   SIM counter out of step'); return None
        res,ck,ik=ok; best=None
        for x in ','.join(m.all('security-server')).split(','):
            q=pars(x)
            if 'ipsec-3gpp' in x and q.get('alg') and (best is None or float(q.get('q') or .1)>float(best.get('q') or .1)): best=q
        s.q=p; s.nc=0; s.realm=p['realm']; s.ha1=md5(('%s:%s:'%(s.priv,s.realm)).encode()+res)
        return (ck,ik),best,['Security-Verify: '+','.join(m.all('security-server'))] if best else []
    def welcome(s,m):
        """what the 200 says"""
        s.uris=re.findall(r'<([^>]+)>',','.join(m.all('p-associated-uri'))) or s.uris; s.route=[x for v in m.all('service-route') for x in re.findall(r'<[^>]+>',v)] or s.route; e=re.search(r'expires=(\d+)',m.get('contact')); s.exp=int(e[1] if e else m.get('expires','3600') or 3600)
    def login(s,server):
        """REGISTER, the SIM's answer, encrypted REGISTER. Returns the final code"""
        s.server=server; spi=lambda:int.from_bytes(os.urandom(3),'big')+0x1000; s.uc,s.us=spi(),spi(); s.sec=sec=s.offer(s.uc,s.us,s.pc)
        k=socket.socket(10,1); k.settimeout(8); k.connect((server,5060)); port=k.getsockname()[1]; L=Line(k); L.send(s.reg(port,'Digest username="%s",realm="%s",uri="sip:%s",nonce="",response=""'%(s.priv,s.dom,s.dom),sec)); m=L.read(12)
        while m and 100<=m.code<200: m=L.read(12)
        k.close()
        if not m: raise OSError('no answer to the first login step')
        s.log('step 1:',m.code,s.pani().split(';')[0])
        for n in('warning','reason','retry-after'): m.get(n) and s.log('  ',n,hide(m.get(n)))
        if m.code!=401: return m.code,m
        x=s.solve(m)
        if not x: return -1,m
        (ck,ik),best,s.ver=x
        if best:
            s.log('   encryption:',best.get('alg'),best.get('ealg','null')); s.pps,s.ppc=int(best['port-s']),int(best['port-c'])
            s.esp=imsnet.Esp(s.me,server,s.b.dev,imsnet.Sa(best['alg'],best.get('ealg','null'),ck,ik,{s.pps:int(best['spi-s']),s.ppc:int(best['spi-c'])},(s.uc,s.us),s.pc))
        else: s.log('   the server wants no encryption'); s.pps=5060
        k=socket.socket(10,1); k.setsockopt(1,2,1); k.bind(('::',s.pc if best else 0)); k.settimeout(10); k.connect((server,s.pps)); s.line=Line(k); s.auth=True; s.line.send(s.reg(s.ps if best else k.getsockname()[1],s.proof(),sec,s.ver)); m=s.line.read(15)
        while m and 100<=m.code<200: m=s.line.read(15)
        if not m: raise OSError('no answer to the second login step (%d good, %d bad packets)'%((s.esp.good,s.esp.bad) if s.esp else (0,0)))
        s.log('step 2:',m.code)
        for n in('warning','reason'): m.get(n) and s.log('  ',n,hide(m.get(n)))
        if m.code==200: s.welcome(m); s.log('   numbers given: %d, valid %d s, routes %d'%(len(s.uris),s.exp,len(s.route)))
        return m.code,m
    def sub_reg(s):
        """3GPP TS 24.229 5.1.1.3: subscribe to the reg event package so S-CSCF confirms active MT bindings"""
        if not s.line or not s.uris: return
        me=next((u for u in s.uris if u.startswith('sip:')),s.uris[0])
        cid=uuid.uuid4().hex; tag=uuid.uuid4().hex[:10]; q=queue.Queue(); k=(cid,'1','SUBSCRIBE'); s.wait[k]=q
        rr=['<sip:[%s]:%d;lr>'%(s.server,s.pps)]+s.route
        h=['SUBSCRIBE %s SIP/2.0'%me,s.via(),*s.common(),'From: <%s>;tag=%s'%(me,tag),'To: <%s>'%me,'Call-ID: '+cid,'CSeq: 1 SUBSCRIBE',
           s.contact(),'Event: reg','Expires: 600000','Accept: application/reginfo+xml','P-Preferred-Identity: <%s>'%me]+['Route: '+r for r in rr]+['Content-Length: 0','','']
        try:
            s.send(s.line,'\r\n'.join(h).encode()); m=q.get(timeout=8)
            while m and 100<=m.code<200: m=q.get(timeout=8)
            s.log('sub reg:',hide(m.first) if m else 'no answer')
            for n in('warning','reason','expires'): m and m.get(n) and s.log('   sub>',n+':',hide(m.get(n)))
        except Exception as e: s.log('sub reg:',repr(e)[:80])
        finally: s.wait.pop(k,None)
    def told(s,b):
        """sends a REGISTER on the line in use and waits for the answer"""
        q=queue.Queue(); k=(s.cid,str(s.cseq),'REGISTER'); s.wait[k]=q
        try:
            s.send(s.line,b); m=q.get(timeout=12)
            while 100<=m.code<200: m=q.get(timeout=12)
            return m
        except queue.Empty: return None
        finally: s.wait.pop(k,None)
    def refresh(s):
        """renews the login while the old one stays in use (3GPP TS 24.229 5.1.1.4): new keys and a new line are made ready first, then it changes over"""
        if not s.line or not getattr(s,'alive',False): return 0
        spi=lambda:int.from_bytes(os.urandom(3),'big')+0x1000; uc,us=spi(),spi(); pc=s.pc
        while pc in(s.pc,s.ps): pc=7000+int.from_bytes(os.urandom(2),'big')%400*2
        sec=s.offer(uc,us,pc); sa=k=None; done=False
        try:
            m=s.told(s.reg(s.ps if s.esp else 5060,s.proof(),sec,s.ver))
            if m and m.code==401 and s.esp:
                x=s.solve(m)
                if not x or not x[1]: return 401
                (ck,ik),best,ver=x; pps,ppc=int(best['port-s']),int(best['port-c'])
                sa=imsnet.Sa(best['alg'],best.get('ealg','null'),ck,ik,{pps:int(best['spi-s']),ppc:int(best['spi-c'])},(uc,us),pc,False); s.esp.add(sa)
                k=socket.socket(10,1); k.setsockopt(1,2,1); k.bind(('::',pc)); k.settimeout(10); k.connect((s.server,pps)); L=Line(k); L.send(s.reg(s.ps,s.proof(),sec,ver)); m=L.read(15)
                while m and 100<=m.code<200: m=L.read(15)
                if m and m.code==200:
                    s.esp.commit(sa); old=s.line; s.ver,s.sec,s.pc,s.uc,s.us,s.pps,s.ppc=ver,sec,pc,uc,us,pps,ppc; keepalive(k); k.settimeout(None); s.line=L; done=True
                    threading.Thread(target=s.reader,args=(L,),daemon=True).start(); t=threading.Timer(20,shut,(old.k,)); t.daemon=True; t.start()
            if m and m.code==200: s.welcome(m); s.log('login renewed without a break, %s keys, valid %d s'%('new' if sa else 'same',s.exp)); s.sub_reg(); return 200
            s.log('renewal:',m.code if m else 'no answer',*[hide(m.get(n)) for n in('warning','reason') if m and m.get(n)]); return m.code if m else 0
        except Exception as e: s.log('renewal:',hide(repr(e))[:100]); return 0
        finally:
            if sa and not done: s.esp.drop(sa); k and shut(k)
    def logout(s,gone=False):
        """gone: the network is away, nobody to say goodbye to"""
        if not s.line: s.esp and s.esp.close(); return
        if getattr(s,'lst',None): s.alive=False; shut(s.lst)
        if getattr(s,'udp',None):
            try: s.udp.close()
            except OSError: pass
        try:
            if gone or not hasattr(s,'auth'): raise OSError('network gone')
            s.line.send(s.reg(s.ps if s.esp else 5060,s.proof(),s.sec,s.ver,0)); m=s.line.read(6); s.log('logout:',m.code if m else 'no answer')
        except OSError as e: s.log('logout:',e)
        shut(s.line.k); s.esp and s.esp.close()
    # ---- after the login: one place that reads everything and hands it on
    def begin(s,on_request):
        s.wait={}; s.on_request=on_request; s.alive=True; s.wl=threading.Lock(); s.line.k.settimeout(None); threading.Thread(target=s.reader,args=(s.line,),daemon=True).start()
        k=socket.socket(10,1); k.setsockopt(1,2,1); k.bind(('::',s.ps)); k.listen(4); s.lst=k; threading.Thread(target=s.accept,daemon=True).start()
        u=socket.socket(10,2); u.setsockopt(1,2,1); u.bind(('::',s.ps)); u.settimeout(2); s.udp=u; threading.Thread(target=s.udpread,daemon=True).start()
    def accept(s):
        srv=socket.inet_pton(10,s.server)
        while s.alive:
            try: c,a=s.lst.accept()
            except OSError: return
            if socket.inet_pton(10,a[0].split('%')[0])!=srv: c.close(); continue
            s.log('inbound tcp accepted on',s.ps)
            threading.Thread(target=s.reader,args=(Line(c),),daemon=True).start()
    def udpread(s):
        srv=socket.inet_pton(10,s.server)
        while s.alive:
            try: d,a=s.udp.recvfrom(65536)
            except socket.timeout: continue
            except OSError: return
            if not d or socket.inet_pton(10,a[0].split('%')[0])!=srv: continue
            try:
                m=Msg(d.lstrip(b'\r\n'))
                if m.code and m.get('cseq'): q=s.wait.get((m.get('call-id'),m.get('cseq').split()[0],m.get('cseq').split()[-1])); q and q.put(m)
                elif not m.code and m.method: s.on_request(m,UdpLine(s.udp,a))
            except Exception as e: s.log('udp request:',repr(e)[:120])
    def reader(s,L):
        while s.alive:
            try: m=L.read(3600)
            except OSError as e:
                if L is s.line and s.alive: s.log('line to the call server closed'); s.alive=False
                elif s.alive: s.log('inbound tcp closed:',repr(e)[:60])
                return
            except Exception as e: s.log('a message that cannot be read:',repr(e)[:80]); continue      # it is already out of the buffer
            if not m: continue
            if m.code and not m.get('cseq'): continue
            if m.code: q=s.wait.get((m.get('call-id'),m.get('cseq').split()[0],m.get('cseq').split()[-1])); q and q.put(m)
            else:
                try: s.on_request(m,L)
                except Exception as e: s.log('request:',repr(e)[:150])
    def send(s,L,b):
        with s.wl: L.send(b)
    def common(s): return ['Max-Forwards: 70','P-Access-Network-Info: '+s.pani(),*s.ver,'User-Agent: flip5']
    def via(s): return 'Via: SIP/2.0/TCP [%s]:%d;branch=z9hG4bK%s;rport'%(s.me,s.ps,uuid.uuid4().hex[:14])
    def contact(s,full=False):
        more=';+g.3gpp.smsip;+g.3gpp.mid-call;+g.3gpp.srvcc-alerting' if full else ''
        return 'Contact: <sip:[%s]:%d;transport=tcp>;+sip.instance="%s";+g.3gpp.icsi-ref="urn%%3Aurn-7%%3A3gpp-service.ims.icsi.mmtel";audio%s'%(s.me,s.ps,s.inst,more)
    def reply(s,m,L,code,why,tag='',extra=(),body=b'',rr=True):
        h=['SIP/2.0 %d %s'%(code,why)]+['Via: '+v for v in m.all('via')]+(['Record-Route: '+v for v in m.all('record-route')] if rr else [])+['From: '+m.get('from'),'To: '+m.get('to')+(';tag='+tag if tag and 'tag=' not in m.get('to') else ''),'Call-ID: '+m.get('call-id'),'CSeq: '+m.get('cseq'),*(['P-Access-Network-Info: '+s.pani(),'User-Agent: flip5'] if 100<code<300 else []),*extra,'Content-Length: %d'%len(body),'','']
        raw='\r\n'.join(h).encode()+body; s.send(L,raw); return raw
imsnet_sim=imsnet.sim
