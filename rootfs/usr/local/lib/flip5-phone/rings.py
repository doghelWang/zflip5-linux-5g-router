"""makes the ringtones (own melodies, made of sine waves; nothing copied): rings.py DIRECTORY"""
import sys,os,wave,numpy as np
R=48000; N={n:i for i,n in enumerate(['C','Cs','D','Ds','E','F','Fs','G','Gs','A','As','B'])}
def hz(n): return 440*2**((N[n[:-1]]+12*(int(n[-1])+1)-69)/12)
# partials: (multiple of the tone, loudness, seconds to fade)
I=dict(marimba=[(1,1,.34),(3.93,.28,.09),(9.6,.09,.035)],bell=[(1,1,1.1),(2,.45,.8),(3.01,.25,.5),(4.17,.16,.32),(5.43,.08,.2)],harp=[(k,1/k**1.6,.95/k**.6) for k in range(1,8)],piano=[(k*(1+.0004*k*k)**.5,1/k**1.25,1.1/k**.75) for k in range(1,10)],bass=[(1,1,.5),(2,.35,.3),(3,.12,.2)],soft=[(1,1,.7),(2,.18,.45),(3,.05,.3)])
def tone(o,at,n,ins,vol=1.,pan=0.,hold=None):
    f=hz(n); d=min(3.,5*max(p[2] for p in I[ins])); t=np.arange(int(d*R))/R; x=sum(a*np.sin(2*np.pi*f*m*t)*np.exp(-t/s) for m,a,s in I[ins] if f*m<16000)*np.minimum(1,t/.004)
    if hold: x*=np.clip((hold+.08-t)/.08,0,1)
    i=int(at*R); x=x[:len(o)-i]*vol; o[i:i+len(x),0]+=x*(1-pan)**.5; o[i:i+len(x),1]+=x*(1+pan)**.5
def song(sec,parts):
    """parts: instrument, loudness, beat length, 'note note . note+note ...' (. = rest)"""
    o=np.zeros((int(sec*R),2)); 
    for ins,vol,beat,txt in parts:
        for i,g in enumerate(txt.split()):
            if g=='.' or i*beat>=sec: continue
            for j,n in enumerate(g.split('+')): tone(o,i*beat,n,ins,vol*(1.12 if i%4==0 else 1),.35*np.sin(i*.9+j))
    w=o.copy()      # a small room
    for d,a in((.031,.22),(.047,.17),(.071,.13),(.113,.09),(.167,.06)): k=int(d*R); w[k:]+=o[:-k,::-1]*a
    w[-R//10:]*=np.linspace(1,0,R//10)[:,None]; return w/abs(w).max()*.86
S=dict(
 Marimba=song(6.4,[('marimba',1,.15,'E5 . G5 C6 . G5 A5 . E5 . G5 D6 . C6 G5 . F5 . A5 C6 . A5 E6 . D6 C6 A5 G5 . C6 . .'),('bass',.5,.6,'C3 C3 A2 A2 F2 F2 G2 G2')]),
 Bells=song(7.0,[('bell',1,.28,'G5 . D6 B5 . E6 D6 . A5 . C6 G5 . B5 . .'),('soft',.45,1.12,'G3+B3 E3+G3 C4+E4 D4+Fs4')]),
 Harp=song(6.4,[('harp',1,.125,'D4 A4 D5 Fs5 A5 D6 . A5 B3 Fs4 B4 D5 Fs5 B5 . Fs5 G3 D4 G4 B4 D5 G5 . D5 A3 E4 A4 Cs5 E5 A5 . .')]),
 Piano=song(7.2,[('piano',1,.2,'A4 C5 E5 . D5 C5 . G4 F4 A4 C5 . E5 D5 C5 . . . '),('piano',.45,.8,'A2+E3 F2+C3 C3+G3 G2+D3'),]),
 Digital=song(5.0,[('soft',1,.1,'E6 B5 E6 . Gs6 . E6 . B5 E6 Gs6 . B6 . . . Cs6 A5 Cs6 . E6 . Cs6 . Gs6 Fs6 E6 . . . . .'),('bass',.4,.4,'E3 E3 E3 E3 A2 A2 B2 B2')]))
if __name__=='__main__':
    d=sys.argv[1]; os.makedirs(d,exist_ok=True)
    for n,x in S.items():
        w=wave.open(d+'/'+n+'.wav','wb'); w.setparams((2,2,R,0,'NONE','')); w.writeframes((x*32767).astype('<i2').tobytes()); w.close(); print(n,'%.1f s, loudness %.2f'%(len(x)/R,(x**2).mean()**.5))
