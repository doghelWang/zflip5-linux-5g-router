"""speech codecs of the mobile network through ctypes, and their RTP packing (RFC 4867)"""
import ctypes as C
WB=[132,177,253,285,317,365,397,461,477,40]; NB=[95,103,118,134,148,159,204,244,39]
class Amr:
    def __init__(s,wide,octet,mode=None):
        s.wide,s.oct=wide,octet; s.n=320 if wide else 160; s.rate=16000 if wide else 8000; s.bits=WB if wide else NB; s.mode=(2 if wide else 7) if mode is None else mode
        if wide:
            s.D=C.CDLL('libopencore-amrwb.so.0'); s.E=C.CDLL('libvo-amrwbenc.so.0'); s.D.D_IF_init.restype=s.E.E_IF_init.restype=C.c_void_p; s.d=C.c_void_p(s.D.D_IF_init()); s.e=C.c_void_p(s.E.E_IF_init())
        else:
            s.D=s.E=C.CDLL('libopencore-amrnb.so.0'); s.D.Decoder_Interface_init.restype=s.D.Encoder_Interface_init.restype=C.c_void_p; s.d=C.c_void_p(s.D.Decoder_Interface_init()); s.e=C.c_void_p(s.D.Encoder_Interface_init(0))
        s.o=C.create_string_buffer(1280); s.f=C.create_string_buffer(128)
    def __del__(s):
        try: (s.D.D_IF_exit if s.wide else s.D.Decoder_Interface_exit)(s.d); (s.E.E_IF_exit if s.wide else s.E.Encoder_Interface_exit)(s.e)
        except Exception: pass
    def encode(s,pcm):
        n=s.E.E_IF_encode(s.e,s.mode,pcm,s.f,0) if s.wide else s.E.Encoder_Interface_Encode(s.e,s.mode,pcm,s.f,0)
        ft=s.f.raw[0]>>3&15; b=s.f.raw[1:n]
        if s.oct: return bytes((0xf0,ft<<3|4))+b
        k=s.bits[ft]; v=int.from_bytes(b,'big')>>(len(b)*8-k); v|=(15<<6|ft<<1|1)<<k; t=k+10; p=-t%8; return (v<<p).to_bytes((t+p)//8,'big')
    def frames(s,p):
        """RTP payload -> frames in storage form"""
        o=[]
        if s.oct:
            i=1; T=[]
            while i<len(p):
                t=p[i]; i+=1; T.append(t>>3&15)
                if not t&128: break
            for ft in T: n=(s.bits[ft]+7)//8 if ft<len(s.bits) else 0; o.append(bytes((ft<<3|4,))+p[i:i+n]); i+=n
            return o
        L=len(p)*8; v=int.from_bytes(p,'big'); g=lambda a,n:v>>(L-a-n)&((1<<n)-1); a=4; T=[]
        while a+6<=L:
            f,ft=g(a,1),g(a+1,4); a+=6; T.append(ft)
            if not f: break
        for ft in T:
            n=s.bits[ft] if ft<len(s.bits) else 0
            if a+n>L: break
            m=(n+7)//8; o.append(bytes((ft<<3|4,))+((g(a,n)<<(m*8-n)).to_bytes(m,'big') if n else b'')); a+=n
        return o
    def decode(s,f):
        """one frame, None = lost"""
        x=f or bytes((15<<3|4,)); ft=x[0]>>3&15; k=(s.bits[ft]+7)//8 if ft<len(s.bits) else 0
        if ft<14 and (ft>=len(s.bits) or len(x)<1+k): x=bytes((15<<3|4,))      # a kind that does not exist, or cut off: as if nothing came
        b=C.create_string_buffer(x+bytes(64))
        (s.D.D_IF_decode if s.wide else s.D.Decoder_Interface_Decode)(s.d,b,s.o,0 if f else 1); return s.o.raw[:s.n*2]
if __name__=='__main__':
    import math,struct
    for w in(True,False):
        for oc in(0,1):
            a=Amr(w,oc); x=[int(8000*math.sin(2*math.pi*440*i/a.rate)) for i in range(a.n*50)]; y=b''
            for i in range(50):
                p=a.encode(struct.pack('<%dh'%a.n,*x[i*a.n:(i+1)*a.n])); f=a.frames(p); assert len(f)==1; y+=a.decode(f[0])
            z=struct.unpack('<%dh'%(len(y)//2),y)[a.n*10:]; best=max(sum(z[i+d]*x[a.n*10+i] for i in range(2000)) for d in range(0,a.rate//440+1)); e=(sum(v*v for v in z[:2000])*sum(v*v for v in x[a.n*10:a.n*10+2000]))**.5
            print('wide' if w else 'narrow','octet' if oc else 'compact','%d bytes, likeness %.2f'%(len(p),best/e))
