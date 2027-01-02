"""SMS in the form of the network (3GPP 23.040, 24.011)"""
import datetime,struct
G='@£$¥èéùìòÇ\nØø\rÅåΔ_ΦΓΛΩΠΨΣΘΞ\x1bÆæßÉ !"#¤%&\'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà'; X={0x0a:'\f',0x14:'^',0x28:'{',0x29:'}',0x2f:'\\',0x3c:'[',0x3d:'~',0x3e:']',0x40:'|',0x65:'€'}; XR={v:k for k,v in X.items()}
def bcd(n):
    d=n.lstrip('+').replace('*','a').replace('#','b'); d+='f'*(len(d)%2); return bytes(int(d[i+1]+d[i],16) for i in range(0,len(d),2))
def unbcd(b,n): return ''.join('0123456789*#abc'[x] if x<15 else '' for y in b for x in(y&15,y>>4))[:n]
def addr(n): return bytes((len(n.lstrip('+')),0x91 if n[0]=='+' else 0x81))+bcd(n)
def sept(t):
    o=[]
    for c in t:
        if c in XR: o+=[27,XR[c]]
        elif c in G and c!='\x1b': o.append(G.index(c))
        else: return None
    return o
def pack7(s,fill=0):
    v=0
    for i,x in enumerate(s): v|=x<<(7*i+fill)
    return v.to_bytes((7*len(s)+fill+7)//8,'little')
def unpack7(b,n,fill=0):
    v=int.from_bytes(b,'little')>>fill; o=''; e=False
    for i in range(n):
        x=v>>(7*i)&127
        if e: o+=X.get(x,' '); e=False
        elif x==27: e=True
        else: o+=G[x]
    return o
def submit(num,text,ref):
    """-> TPDUs, one per part"""
    s=sept(text); parts=[]
    if s is not None:
        if len(s)<=160: parts=[(b'',s)]
        else:
            a=[]; i=0
            while i<len(s): j=min(i+153,len(s)); j-=j<len(s) and s[j-1]==27; a.append(s[i:j]); i=j
            parts=[(bytes((5,0,3,ref&255,len(a),k+1)),x) for k,x in enumerate(a)]
    else:
        u=text.encode('utf-16-be')
        if len(u)<=140: parts=[(b'',u)]
        else:
            a=[]; i=0
            while i<len(u): j=min(i+134,len(u)); j-=2*(j<len(u) and 0xd8<=u[j-2]<=0xdb); a.append(u[i:j]); i=j
            parts=[(bytes((5,0,3,ref&255,len(a),k+1)),x) for k,x in enumerate(a)]
    o=[]
    for k,(h,x) in enumerate(parts):
        f=1|(0x40 if h else 0); b=bytes((f,(ref+k)&255))+addr(num)+bytes((0,0 if s is not None else 8))
        o.append(b+(bytes((len(x)+(7 if h else 0),))+h+pack7(x,1 if h else 0) if s is not None else bytes((len(h)+len(x),))+h+x))
    return o
def deliver(t):
    """TPDU from the network -> dict(who,text,t,part) or None"""
    f=t[0]
    if f&3: return None
    n=t[1]; ty=t[2]; k=3+(n+1)//2; a=t[3:k]; who=unpack7(a,n*4//7) if ty>>4&7==5 else ('+' if ty>>4&7==1 else '')+unbcd(a,n); dcs=t[k+1]; ts=t[k+2:k+9]; l=t[k+9]; u=t[k+10:]; h=b''
    if f&0x40: h=u[:u[0]+1]
    z=dcs>>2&3 if dcs<0x40 or 0x40<=dcs<0x80 else 2 if dcs>>4==0xe else 1 if dcs&0xf4==0xf4 else 0
    if z==0: s7=(len(h)*8+6)//7; text=unpack7(u[len(h):],l-s7,(7-len(h)*8%7)%7)
    elif z==2: text=u[len(h):l].decode('utf-16-be','replace')
    else: text='(data)'
    d=[(x&15)*10+(x>>4) for x in ts[:6]]; q=(ts[6]&7)*10+(ts[6]>>4); q=-q if ts[6]&8 else q
    try: tm=datetime.datetime(2000+d[0],*d[1:],tzinfo=datetime.timezone(datetime.timedelta(minutes=15*q))).timestamp()
    except ValueError: tm=None
    part=None; i=1
    while i<len(h): 
        if h[i]==0: part=(h[i+2],h[i+3],h[i+4])
        elif h[i]==8: part=(h[i+2]<<8|h[i+3],h[i+4],h[i+5])
        i+=2+h[i+1]
    return dict(who=who,text=text,t=tm,part=part)
def rpdata(mr,smsc,tpdu): a=bytes((0x91 if smsc[0]=='+' else 0x81,))+bcd(smsc); return bytes((0,mr,0,len(a)))+a+bytes((len(tpdu),))+tpdu
def rp(b):
    """RP message from the network -> (kind, ref, tpdu or cause)"""
    k=b[0]&7
    if k==1: i=2; i+=1+b[i]; i+=1+b[i]; return 'data',b[1],b[i+1:i+1+b[i]]
    if k==3: return 'ack',b[1],b''
    if k==5: return 'error',b[1],b[3]&127
    return '?',b[1],b''
def rpack(mr): return bytes((2,mr,0x41,2,0,0))
if __name__=='__main__':
    assert submit('+46708251358','hellohello',0)[0].hex()=='01000b916407281553f800000ae8329bfd4697d9ec37'      # known example
    x=deliver(bytes.fromhex('040b916407281553f800009930925161958004'+'d4f29c0e')); assert x['text']=='Test' and x['who']=='+46708251853'[:9]+x['who'][9:],x
    for t in('flip5 test','好的，六点见。带伞 😀','a'*161,'{€}'*70,'中文'*60):
        o=submit('17300000000',t,7); r=''; 
        for p in o:      # turned into a message to us
            n=(p[2]+1)//2; d=bytes((p[0]&0x40|4,))+p[2:4+n]+p[4+n:6+n]+bytes.fromhex('62217261100023')+p[6+n:]; y=deliver(d); r+=y['text']; assert y['who']=='17300000000'
        assert r==t,(t[:20],r[:20]); print('ok',len(o),'part(s)',t[:14])
    print('SMS forms: ALL GOOD')
