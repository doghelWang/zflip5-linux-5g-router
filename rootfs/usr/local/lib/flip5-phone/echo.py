"""echo canceller for calls over the phone's speaker (libspeexdsp): takes the other side's voice, as it comes back through the air, out of the microphone"""
import audioop,ctypes as C
class Canceller:
    N=320      # 20 ms at 16 kHz
    def __init__(s,tail=6400):
        l=s.l=C.CDLL('libspeexdsp.so.1'); l.speex_echo_state_init.restype=l.speex_preprocess_state_init.restype=C.c_void_p; s.e=C.c_void_p(l.speex_echo_state_init(s.N,tail)); s.p=C.c_void_p(l.speex_preprocess_state_init(s.N,16000)); r=C.c_int(16000); l.speex_echo_ctl(s.e,24,C.byref(r)); l.speex_preprocess_ctl(s.p,24,s.e)
        for k,v in((0,1),(6,-18),(20,-45),(22,-18)): x=C.c_int(v); l.speex_preprocess_ctl(s.p,k,C.byref(x))      # noise down 18 dB, rest of the echo down 45 dB, 18 dB while he speaks too
        s.o=C.create_string_buffer(640); s.near=s.far=0.; s.talk=0
    def __del__(s):
        try: s.l.speex_preprocess_state_destroy(s.p); s.l.speex_echo_state_destroy(s.e)
        except Exception: pass
    def run(s,mic,play):
        """one 20 ms piece of microphone and of what went to the speaker -> his voice alone"""
        s.l.speex_echo_cancellation(s.e,mic,play,s.o); a=audioop.rms(mic,2); s.l.speex_preprocess_run(s.p,s.o); x=s.o.raw[:640]; b=audioop.rms(x,2); s.far=max(s.far*.93,audioop.rms(play,2)); s.talk=8 if b>250 and b>a*.25 else max(0,s.talk-1)
        return x if s.far<250 or s.talk else audioop.mul(x,2,.4)      # other side speaks and he does not: a little less still
if __name__=='__main__':
    import math,random,struct,sys,wave
    def rd(f): w=wave.open(f); x=w.readframes(w.getnframes()); w.close(); return list(struct.unpack('<%dh'%(len(x)//2),x))
    far=rd('/run/flip5-greet.wav')[16000:]; n=len(far)//320*320; far=far[:n]; random.seed(1)
    # room: 170 ms later, some reflections, a small speaker that distorts, noise; then he speaks in between (own voice = greeting backwards, lower)
    H=[(2720,.30),(2790,.12),(2995,.10),(3500,.05),(4300,.03)]; near=[int(v*.35) if (i//48000)%2 else 0 for i,v in enumerate(far[::-1])]; cl=lambda v:max(-32768,min(32767,int(v))); spk=[9000*math.tanh(v/9000) for v in far]
    echo=[sum(g*spk[i-d] for d,g in H if i>=d) for i in range(n)]; mic=[cl(echo[i]+near[i]+random.gauss(0,25)) for i in range(n)]
    c=Canceller(); out=[]; P=lambda a:struct.pack('<%dh'%len(a),*a)
    import time; t=time.time()
    for i in range(0,n,320): out+=struct.unpack('<320h',c.run(P(mic[i:i+320]),P([cl(v) for v in far[i:i+320]])))
    t=time.time()-t; e=lambda a,b,f:(sum(x*x for i,x in enumerate(a) if i>64000 and f(i))/max(1,sum(1 for i in range(n) if i>64000 and f(i))))**.5; only=lambda i:not (i//48000)%2 and not ((i+3000)//48000)%2; both=lambda i:(i//48000)%2
    a,b=e(mic,0,only),e(out,0,only); print('only the other side speaks: echo %.0f -> %.0f, %.0f dB less'%(a,b,20*math.log10(a/max(b,1e-3)))); print('both speak: his voice %.0f, after the canceller %.0f'%(e(near,0,both),e(out,0,both))); print('processor %.1f %%'%(t/(n/16000)*100))
