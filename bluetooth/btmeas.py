"""Listens to the Bluetooth chip's own diary: how long every sound packet waits. Sends nothing. btmeas.py SECONDS"""
import socket,struct,sys,time,subprocess,re,ctypes,os,threading
T=int(sys.argv[1]); l=ctypes.CDLL(None,use_errno=True); s=socket.socket(31,socket.SOCK_RAW,1); a=struct.pack('HHH',31,0xffff,2)
assert l.bind(s.fileno(),a,6)==0,os.strerror(ctypes.get_errno())
m=re.search(r'ACL (\S+) handle (\d+)',subprocess.run(['hcitool','con'],capture_output=True,text=True).stdout); mac,h=m[1],int(m[2])
s.settimeout(.5); t0=time.time(); q=[]; W=[]; cur=[t0,0,0,0,0]; tick=t0
def lab():
    r=subprocess.run('hcitool rssi %s; hcitool lq %s; hcitool afh %s'%(mac,mac,mac),shell=True,capture_output=True,text=True).stdout
    n=re.findall(r'(?:value|quality): (-?\d+)',r); f=re.search(r'0x(\w+)',r); return '%4s dB  quality %s  channels %d'%(n[0] if n else '?',n[1] if len(n)>1 else '?',bin(int(f[1],16)).count('1') if f else 0)
print('time      packets  worst wait  over100 over200  link',flush=True)
while time.time()-t0<T:
    try: b=s.recv(2048)
    except socket.timeout: b=b''
    n=time.time()
    if len(b)>10:
        op=b[0]|b[1]<<8; d=b[6:]
        if op==4 and (d[0]|d[1]<<8)&0xfff==h and len(d)>200: q.append(n); cur[1]+=1
        elif op==3 and d[0]==0x13:
            for i in range(d[2]):
                e=d[3+i*4:7+i*4]
                if (e[0]|e[1]<<8)&0xfff==h:
                    for _ in range(min(len(q),e[2]|e[3]<<8)):
                        w=(n-q.pop(0))*1000; W.append(w); cur[2]=max(cur[2],w); cur[3]+=w>100; cur[4]+=w>200
    if len(q)>12: q=[]
    if n-tick>=10: threading.Thread(target=lambda c=cur,z=time.strftime('%T'):print(z,'%6d %8.0f ms %7d %7d   '%(c[1],c[2],c[3],c[4])+lab(),flush=True)).start(); cur=[n,0,0,0,0]; tick=n; 
W.sort(); k=len(W)
if k: print('all: %d packets, median %.0f ms, 99%% under %.0f ms, worst %.0f ms, over 100 ms: %d, over 200 ms: %d'%(k,W[k//2],W[int(k*.99)],W[-1],sum(w>100 for w in W),sum(w>200 for w in W)))
j=subprocess.run(['journalctl','--since','@%d'%t0,'--no-pager','-o','short-unix'],capture_output=True,text=True).stdout.splitlines()
p=None; br=[]; op=[]
for x in j:
    t=float(x.split()[0]) if x[:1].isdigit() else 0
    if 'radio: o' in x or 'Initializing HW' in x: op.append(t)
    if 'Pausing IO thread' in x: p=t
    if 'IO thread resumed' in x and p: br.append((p,t-p)); p=None
print('channel opened/changed:',len([x for x in op]),'| breaks of the sound:',' '.join('%s %.2fs'%(time.strftime('%T',time.localtime(a)),d) for a,d in br) or 'none'); print('==END')
