"""a small QMI client over QRTR (each socket is a client of its own, so ModemManager is not disturbed)"""
import socket,struct,time
class Qmi:
    def __init__(s,svc,node=0):
        s.k=socket.socket(42,socket.SOCK_DGRAM); s.t=0; s.svc=svc; s.ev=[]; n,_=s.k.getsockname(); s.k.settimeout(5)
        s.k.sendto(struct.pack('<IIIII',10,svc,0,0,0),(n,0xfffffffe)); s.to=None; end=time.time()+3
        while time.time()<end:
            d,a=s.k.recvfrom(4096)
            if a[1]!=0xfffffffe or len(d)<20: continue
            c,v,i,nn,p=struct.unpack('<IIIII',d[:20])
            if c==4 and v==0 and nn==0 and p==0: break
            if c==4 and v==svc and nn==node: s.to=(nn,p)
        if not s.to: raise OSError('service %d not found'%svc)
    def ask(s,m,*tl,t=10):
        s.t=s.t%65000+1; b=b''.join(struct.pack('<BH',a,len(d))+d for a,d in tl); s.k.sendto(struct.pack('<BHHH',0,s.t,m,len(b))+b,s.to); end=time.time()+t
        while 1:
            s.k.settimeout(max(.01,end-time.time())); d,a=s.k.recvfrom(65536)
            if a!=s.to: continue
            f,x,mm,l=struct.unpack('<BHHH',d[:7]); T=s.tlv(d[7:7+l])
            if f==4: s.ev.append((mm,T)); continue
            if x==s.t and mm==m: r=struct.unpack('<HH',T.get(2,b'\0\0\0\0')[:4]); return (r[1] if r[0] else 0),T
    def event(s,t):
        """next indication or None"""
        if s.ev: return s.ev.pop(0)
        s.k.settimeout(max(.01,t))
        try: d,a=s.k.recvfrom(65536)
        except (socket.timeout,BlockingIOError): return None
        f,x,mm,l=struct.unpack('<BHHH',d[:7]); return (mm,s.tlv(d[7:7+l])) if f==4 else None
    @staticmethod
    def tlv(b):
        o={}; i=0
        while i+3<=len(b): t,l=struct.unpack('<BH',b[i:i+3]); o[t]=b[i+3:i+3+l]; i+=3+l
        return o
