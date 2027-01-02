"""the road to the operator's voice service: a second data connection (IPv6, name space "ims"), the SIM's answer, and ESP (this kernel has none)"""
import base64,ctypes,fcntl,hashlib,hmac,ipaddress,os,re,select,socket,struct,subprocess,threading,time
from qmi import Qmi
u8=lambda v:struct.pack('<B',v); u32=lambda v:struct.pack('<I',v)
APN='ims.mnc011.mcc460.gprs'; MUX=7      # the modem refuses requests marked as "IMS"; the full name without the mark is accepted (27 Dec 2026)
def home(imsi):
    """(APN, name of the modem's profile) for the operator of this card; China Telecom's cards all use 011 (tested), the others follow the standard name (not tested)"""
    if not imsi or not imsi[:5].isdigit() or imsi[:5] in('46003','46005','46011','46012'): return APN,b'flip5-ims2'
    mnc={'46002':'00','46004':'00','46007':'00','46008':'00','46006':'01','46009':'01'}.get(imsi[:5],imsi[3:5]).zfill(3)
    return 'ims.mnc%s.mcc%s.gprs'%(mnc,imsi[:3]),b'flip5-ims-'+(imsi[:3]+mnc).encode()
def sh(*a,ok=False):
    r=subprocess.run(a,capture_output=True,text=True)
    if r.returncode and not ok: raise OSError(' '.join(a[:6])+': '+r.stderr.strip()[-120:])
    return r.stdout
def attrs(b):
    o=0
    while o+4<=len(b):
        l,t=struct.unpack_from('<HH',b,o)
        if l<4: break
        yield t&0x3fff,b[o+4:o+l]; o+=(l+3)&~3
def rmflags():
    """data format of the internet channel; it belongs to both, so a new channel must repeat it, otherwise the modem's answers can no longer be read"""
    for n in sorted(os.listdir('/sys/class/net')):
        if not n.startswith('qmapmux'): continue
        k=socket.socket(16,socket.SOCK_RAW,0); k.bind((0,0)); k.send(struct.pack('<IHHIIBBHiII',32,18,1,1,0,0,0,0,socket.if_nametoindex(n),0,0)); d=k.recv(65536); k.close()
        for t,v in attrs(d[32:]):
            if t==18:
                for a,x in attrs(v):
                    if a==2:
                        for b,y in attrs(x):
                            if b==2: return struct.unpack('<I',y[:4])[0]
    raise OSError('no internet channel: its data format is not known')
def newlink(name,mux,flags):
    A=lambda t,v:struct.pack('<HH',len(v)+4,t)+v+bytes(-len(v)%4)
    b=struct.pack('<BBHiII',0,0,0,0,0,0)+A(5,struct.pack('<I',socket.if_nametoindex('rmnet_ipa0')))+A(3,name.encode()+b'\0')+A(18|0x8000,A(1,b'rmnet\0')+A(2|0x8000,A(1,struct.pack('<H',mux))+A(2,struct.pack('<II',flags,0xffffffff))))
    k=socket.socket(16,socket.SOCK_RAW,0); k.bind((0,0)); k.send(struct.pack('<IHHII',16+len(b),16,0x605,1,0)+b); d=k.recv(65536); k.close(); e=struct.unpack_from('<i',d,16)[0]
    if e: raise OSError('channel: '+os.strerror(-e))
class Bearer:
    def __init__(s,imsi=''):
        apn,pn=home(imsi); s.w=Qmi(1); s.k=Qmi(1); s.h=None; s.dev='ims0'
        e,T=s.w.ask(0x2A,(0x10,u8(0))); b=T.get(1,b'\0'); i=1; s.q=None
        for _ in range(b[0]):
            n=b[i+2]
            if b[i+3:i+3+n]==pn: s.q=b[i+1]
            i+=3+n
        if not s.q:
            e,T=s.w.ask(0x27,(1,u8(0)),(0x10,pn),(0x11,u8(2)),(0x14,apn.encode()),(0x1F,u8(1)))
            if e: raise OSError('profile: %d'%e)
            s.q=T[1][1]
    def up(s):
        s.fl=rmflags()
        s.k.ask(0xA2,(0x10,u32(4)+u32(1)),(0x11,u8(MUX)),(0x13,u32(1))); s.k.ask(0x4D,(1,u8(6)))
        e,T=s.k.ask(0x20,(0x31,u8(s.q)),(0x19,u8(6)),t=40)
        if e: raise OSError('refused %s'%{hex(i):v.hex() for i,v in T.items() if i in(0x10,0x11)})
        s.h=T[1]; time.sleep(.3); e,T=s.k.ask(0x2D,(0x10,u32(0x1ffff)))
        s.ip=str(ipaddress.ip_address(T[0x25][:16])); s.pcscf=[str(ipaddress.ip_address(T[0x2e][1+i*16:17+i*16])) for i in range(T[0x2e][0])]; s.mtu=struct.unpack('<I',T[0x29])[0] if 0x29 in T else 1400
        if not s.pcscf: raise OSError('no call server given')
        sh('ip','netns','add','ims',ok=True); sh('ip','netns','exec','ims','ip','link','del',s.dev,ok=True); sh('ip','link','del',s.dev,ok=True)
        newlink(s.dev,MUX,s.fl); sh('ip','link','set',s.dev,'netns','ims')
        n=('ip','netns','exec','ims'); sh(*n,'sysctl','-qw','net.ipv6.conf.%s.accept_ra=0'%s.dev,'net.ipv6.conf.%s.dad_transmits=0'%s.dev,'net.ipv6.conf.%s.addr_gen_mode=1'%s.dev,ok=True)
        sh(*n,'ip','link','set','lo','up'); sh(*n,'ip','link','set',s.dev,'mtu',str(min(1500,max(1280,s.mtu))),ok=True); sh(*n,'ip','link','set',s.dev,'up'); sh(*n,'ip','-6','addr','add',s.ip+'/64','dev',s.dev,'nodad'); sh(*n,'ip','-6','route','replace','default','dev',s.dev)
    def down(s):
        if s.h:
            try: s.k.ask(0x21,(1,s.h),t=5)
            except OSError: pass
            s.h=None
        sh('ip','netns','exec','ims','ip','link','del',s.dev,ok=True)
    def lost(s):
        """True when the network has closed it"""
        while 1:
            e=s.k.event(0)
            if not e: return False
            if e[0]==0x22 and e[1].get(1,b'\2')[0]!=2: return True
def enter():
    """this program goes into the name space (QMI sockets are opened before)"""
    f=os.open('/run/netns/ims',os.O_RDONLY); r=ctypes.CDLL(None,use_errno=True).setns(f,0x40000000); os.close(f)
    if r: raise OSError('name space')
def sim(rand,autn):
    """the SIM's answer: (res,ck,ik), or auts if its counter is out of step"""
    q=Qmi(11); d=b'\x10'+rand+b'\x10'+autn
    for ctx in(3,):
        e,T=q.ask(0x34,(1,b'\0\0'),(2,u8(ctx)+struct.pack('<H',len(d))+d),t=15)
        if e: raise OSError('SIM: error %d'%e)
        r=T.get(0x11,b''); r=r[2:2+struct.unpack('<H',r[:2])[0]] if len(r)>2 else b''
        if r[:1]==b'\xdb':
            o=[]; i=1
            for _ in range(3): o.append(r[i+1:i+1+r[i]]); i+=1+r[i]
            return tuple(o),None
        if r[:1]==b'\xdc': return None,r[2:2+r[1]]
        raise OSError('SIM: status %s'%T.get(0x10,b'').hex())
from cryptography.hazmat.primitives.ciphers import Cipher,algorithms,modes
class Sa:
    """one set of keys: out {server port: spi}, inn {spi of ours}, pc = our own port that belongs to these keys only"""
    def __init__(s,alg,ealg,ck,ik,out,inn,pc=0,ok=True):
        s.out,s.inn,s.pc,s.ok=dict(out),set(inn),pc,ok; s.aes=ealg=='aes-cbc'; s.des=ealg=='des-ede3-cbc'; s.ck=ck; s.h,s.ik=(hashlib.md5,ik) if 'md5' in alg else (hashlib.sha1,ik+bytes(4)); s.sq={}; s.seen={}
    def crypt(s,iv,d,enc):
        a=algorithms.AES(s.ck) if s.aes else algorithms.TripleDES(s.ck+s.ck[:8]); c=Cipher(a,modes.CBC(iv)); c=c.encryptor() if enc else c.decryptor(); return c.update(d)+c.finalize()
class Esp:
    """transport mode between this phone and the call server. The kernel's TCP and UDP run through a TUN device, this wraps and unwraps"""
    def __init__(s,me,peer,dev,sa):
        s.me,s.peer=socket.inet_pton(10,me),socket.inet_pton(10,peer); s.sas=[sa]; s.bad=s.good=s.miss=s.tunerr=s.odd=0
        s.r=socket.socket(10,socket.SOCK_RAW,50); s.r.setsockopt(1,25,dev.encode()+b'\0'); s.r.setsockopt(1,8,1<<20)
        s.t=os.open('/dev/net/tun',os.O_RDWR); fcntl.ioctl(s.t,0x400454ca,struct.pack('16sH22x',b'imsec0',0x1001)); s.name='imsec0'
        sh('sysctl','-qw','net.ipv6.conf.imsec0.addr_gen_mode=1','net.ipv6.conf.imsec0.accept_ra=0',ok=True); sh('ip','link','set','imsec0','mtu','1400','up'); sh('ip','-6','route','replace',peer+'/128','dev','imsec0','src',me,'metric','10'); sh('ip','-6','route','replace',peer+'/128','dev',dev,'metric','2000')
        s.on=True; threading.Thread(target=s.run,daemon=True).start()
    def add(s,sa): s.sas=[sa]+s.sas
    def drop(s,sa): s.sas=[a for a in s.sas if a is not sa]
    def commit(s,sa): sa.ok=True; s.sas=[sa]+[a for a in s.sas if a is not sa][:1]      # the set before stays for what is still on its way
    def pick(s,sp,dp):
        """the keys for a packet from our port sp to the server's port dp"""
        L=[a for a in s.sas if dp in a.out]
        return next((a for a in L if a.pc and a.pc==sp),None) or next((a for a in L if a.ok),None)
    def wrap(s,a,nh,d,spi):
        n=a.sq[spi]=a.sq.get(spi,0)+1; b=16 if a.aes else 8 if a.des else 4; p=-(len(d)+2)%b; d+=bytes(range(1,p+1))+bytes((p,nh))
        if a.aes or a.des: iv=os.urandom(b); d=iv+a.crypt(iv,d,True)
        d=struct.pack('>II',spi,n)+d; return d+hmac.new(a.ik,d,a.h).digest()[:12]
    def unwrap(s,p):
        if len(p)<24: return None
        spi,n=struct.unpack('>II',p[:8]); a=next((a for a in s.sas if spi in a.inn),None)
        if not a or not hmac.compare_digest(hmac.new(a.ik,p[:-12],a.h).digest()[:12],p[-12:]): return None
        top,mask=a.seen.get(spi,(0,0))
        if n+256<=top or n<=top and mask>>(top-n)&1:
            s.odd+=1
            if s.odd<20: print('esp: packet out of order, number %d, newest %d'%(n,top),flush=True)
            top=max(top,n); mask|=1
        a.seen[spi]=(n,(mask<<min(n-top,256)|1)&((1<<256)-1)) if n>top else (top,mask|1<<min(top-n,255))
        d=p[8:-12]
        if a.aes or a.des:
            b=16 if a.aes else 8
            if len(d)<2*b or len(d)%b: return None
            d=a.crypt(d[:b],d[b:],False)
        if d[-2]+2>len(d): return None
        return d[-1],d[:-2-d[-2]]
    def run(s):
        while s.on:
            for f in select.select([s.r,s.t],[],[],1)[0]:
                try:
                    if f is s.r:
                        p,a=s.r.recvfrom(65536)
                        if socket.inet_pton(10,a[0].split('%')[0])!=s.peer: continue
                        x=s.unwrap(p)
                        if not x: s.bad+=1; continue
                        s.good+=1; nh,d=x
                        try: os.write(s.t,struct.pack('>IHBB',6<<28,len(d),nh,64)+s.peer+s.me+d)
                        except OSError: s.tunerr+=1
                    else:
                        p=os.read(s.t,65536)
                        if p[0]>>4!=6 or p[24:40]!=s.peer or p[6] not in(6,17): continue
                        sp,dp=struct.unpack('>HH',p[40:44]); a=s.pick(sp,dp)
                        if a: s.r.sendto(s.wrap(a,p[6],p[40:],a.out[dp]),(socket.inet_ntop(10,s.peer),0))
                        else: s.miss+=1
                except OSError: pass
                except Exception: s.bad+=1      # one broken packet must not end the calls
    def close(s): s.on=False; time.sleep(.05); s.r.close(); os.close(s.t)
