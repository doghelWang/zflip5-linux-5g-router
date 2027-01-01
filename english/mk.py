import json,hashlib,re
def blocks(f):
    o=[]
    for l in open(f):
        l=l.strip()
        if l.startswith('# '): n,v=l[2:].split('|'); o.append(dict(name=n,level=int(v),rows=[]))
        elif l: o[-1]['rows'].append(l.split('|'))
    return o
A={}
def au(t,v='a'): k=hashlib.sha1((v+t).encode()).hexdigest()[:10]; A[k]=(t,v); return k
S=[];U=[]
for u in blocks('lessons.txt'):
    ids=[]
    for r in u['rows']: assert len(r)==3,r; ids.append(au(r[0])); S.append(dict(id=ids[-1],en=r[0],cue=r[1],tip=r[2],a=ids[-1]))
    U.append(dict(name=u['name'],level=u['level'],ids=ids))
ids=[]
for l in open('fix.txt'):
    b,g,z,t=l.strip().split('|'); k=au(g); i='f'+k; ids.append(i); S.append(dict(id=i,en=g,cue="Something is wrong here. Say it right.",tip=t,a=k,bad=b))
T=[dict(name=t['name'],level=t['level'],turns=[dict(ask=a,aa=au(a,'b'),en=c,goal=d,a=au(c)) for a,b,c,d in t['rows']]) for t in blocks('talks.txt')]
P=[dict(en=a,cue=b,level=int(c),a=au(a)) for a,b,c in (l.strip().split('|') for l in open('test.txt'))]
assert len({s['id'] for s in S})==len(S)
json.dump(dict(items=S,units=U,fix=ids,talks=T,test=P),open('out/lessons.json','w'),ensure_ascii=False); json.dump(A,open('audio.json','w')); print(len(S),'sentences',len(U),'units',len(ids),'fix',len(T),'talks',len(A),'sounds')
