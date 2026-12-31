import os,struct,subprocess,time,json,threading,re
src=open('src/main.rs').read(); D=src[src.index('fn sample()'):]
F='/tmp/n.fifo'
try: os.unlink(F)
except OSError: pass
os.mkfifo(F); hold=os.open(F,os.O_RDWR); open('/tmp/n.fb','wb').write(bytes(736*748*4))
d=dict(bat=62,plug=True,chg=True,w=7.7,left=5.2,lim=90,wifi=[True,True],wn='Home',hn='Mine',px='on',busy='',cl=['Laptop'],bt='',snd='vibrate',vol=4,bri=220,guard=False,ans=True,hello=False,sms=3,wx=2,last=['Test','made up'],call='',mob=dict(st='on',bars=3,op='Op',tech='5G'),temp=38,cpu=7,apps='TV Assistant Antigravity WeChat Music Call SMS Camera Battery Earphones Sound Ringtone Answering Guard Power'.split(),hl=dict(lv=0,cap=94,cyc=697,txt='x'),hist=[[1440-i*15,50,False] for i in range(97)])
bad=0
for FL in (True,):
    p=subprocess.Popen(['./target/release/flip5-ui',*__import__('sys').argv[1:],'--fb','/tmp/n.fb','--touch',F,'--size','0.92','--flip',str(int(FL))],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1); L=[]
    threading.Thread(target=lambda q=p,l=L:[l.append(json.loads(x)) for x in q.stdout],daemon=True).start()
    say=lambda **m:(p.stdin.write(json.dumps(m)+'\n'),p.stdin.flush()); say(d=d); say(show=1); time.sleep(1)
    ev=lambda ty,c,v:struct.pack('llHHi',0,0,ty,c,v); k=.95; ox,oy=374*.05,333*.05
    def pos(x,y): X=x*k+ox;Y=y*k+oy; a=X/748 if FL else 1-X/748; b=Y/720 if FL else 1-(Y+54)/720; return ev(3,0,int(a*4095))+ev(3,1,int(b*4095))
    dn=lambda x,y:os.write(hold,pos(x,y)+ev(1,330,1)+ev(0,0,0)); mv=lambda x,y:os.write(hold,pos(x,y)+ev(0,0,0)); up=lambda:os.write(hold,ev(1,330,0)+ev(0,0,0))
    def tap(x,y,r=.7): dn(x,y);time.sleep(.06);up();time.sleep(.006);dn(x+2,y);time.sleep(.05);up();time.sleep(r)
    def sw(a,b,c,e,s=.16,r=.9):
        dn(a,b);n=int(s*120)
        for i in range(1,n+1): time.sleep(1/120);mv(a+(c-a)*i/n,b+(e-b)*i/n)
        up();time.sleep(r)
    def ops(): r=[(m['op'],m.get('n') or m.get('k') or m.get('v')) for m in L if m.get('op') not in(None,'act')]; L.clear(); return r
    def st(): L.clear(); say(stat=1); time.sleep(.15); return [m for m in L if 'frames' in m][0]
    def chk(n,g,w):
        global bad
        if g!=w: bad+=1
        print(FL,n,'ok' if g==w else 'WRONG %r want %r'%(g,w))

    wid=[0]; W=dict(Music=dict(n='music',st='playing',title='Made up',artist='x',pos=3,len=100,vs=dict(s='')),SMS=dict(n='phone',view='sms',sms=[]),Sound=dict(n='sound',m='ring'))
    W['Wi-Fi']=dict(n='wifi',on=True,ssid='Home',nets=[dict(ssid='N%d'%i,sig=.5,sec=True) for i in range(12)],kb='')

    def go(n,c=6,rest=.55):
        def f(*g):
            st(); time.sleep(.05); st()
            for i in range(c):
                a=g[i%len(g)]; sw(*a,.18,rest)
                if i==c//2: d['cpu']=(d['cpu']+3)%50; say(d=d)      # new data arrives in the middle, as in real life
            q=st(); tot.append(q); print('%-26s pictures %3d  each %4.1f ms  worst %4.1f  late %d  longest gap %4.1f'%(n,q['frames'],q['mean_ms'],q['worst_ms'],q['late'],q['gap']),flush=True)
        return f
    tot=[]; time.sleep(2)
    go('home, left and right')((600,300,250,300),(250,300,600,300)); go('quick settings, down and up')((374,30,374,380),(374,600,374,200))
    tap(656,392); go('Settings, up and down')((374,560,374,200),(374,200,374,560)); sw(10,400,420,400); W['Wi-Fi']['nets']=[dict(ssid='Net %d'%i,sig=.5,sec=True) for i in range(26)]
    d['win']=dict(W['Wi-Fi'],id=50); say(d=d); time.sleep(.8); go('Wi-Fi list')((374,600,374,200),(374,200,374,600)); d['win']=dict(n='phone',view='sms',id=51,sms=[dict(id=str(i),id_who=str(i%14),who='Somebody %d'%(i%14),text='made up words, some of them, to fill the line and more '*2,at='12:00',out=i%3==0,new=False) for i in range(120)]); say(d=d); time.sleep(.8); go('Messages')((374,600,374,200),(374,200,374,600)); tap(300,180); go('one conversation')((374,600,374,200),(374,200,374,600))
    d['win']=dict(n='ring',id=52,now='Bells',list=['Bells','Digital','Harp','Marimba','Piano','Off']); say(d=d); time.sleep(.8); go('Ringtone')((374,600,374,200),(374,200,374,600))
    print('ALL: %d pictures, late %d'%(sum(q['frames'] for q in tot),sum(q['late'] for q in tot))); p.stdin.close(); p.wait(3)
