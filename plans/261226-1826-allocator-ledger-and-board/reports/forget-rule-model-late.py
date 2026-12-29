"""The same rule with numbers a clone waived (writer declared lost) whose originals may arrive late, or twice."""
import random,sys
from functools import reduce
sys.argv=[sys.argv[0],'0',*sys.argv[1:]]
exec(open(__file__.replace('-late','')).read().split('N=int(')[0])
Z=(0,frozenset(),frozenset())
def fold(st,e):
    rec,cnt=dict(st[0]),dict(st[1]); w,n=e['w'],e['n']; u,l,ms=cnt.get(w,Z)
    if n<=u and n not in ms: return st
    ms=(ms|set(range(u+1,n)))-{n}; keep=e['kind'] not in('forget','tick')
    cnt[w]=(max(u,n),l|{n} if keep else l,ms)
    if keep: rec[w,n]=(e['x'],e['kind'])
    for v,k in e['names']:
        rec.pop((v,k),None); u,l,ms=cnt.get(v,Z)
        cnt[v]=(max(u,k),l-{k},(ms|set(range(u+1,k)))-{k})
    return rec,cnt
def merge(a,b):
    cnt={}
    for w in {*a[1],*b[1]}:
        (u,l,p),(v,m,q)=a[1].get(w,Z),b[1].get(w,Z)
        ca=lambda n:n<=u and n not in p; cb=lambda n:n<=v and n not in q
        cnt[w]=(max(u,v),frozenset(n for n in l|m if (n in l or not ca(n)) and (n in m or not cb(n))),frozenset(n for n in p|q if not ca(n) and not cb(n)))
    return {d:r for d,r in {**a[0],**b[0]}.items() if d[1] in cnt[d[0]][1]},cnt
bad={};late=0;lo,hi=int(sys.argv[2]),int(sys.argv[3])
for seed in range(lo,hi):
    rng=random.Random(seed); ev=gen(rng,1,rng.random()<.5); hole={k for k in ev if rng.random()<.12}
    def F():
        S=cut(rng,ev); L=order(rng,S); gone=[e for e in L if (e['w'],e['n']) in hole and rng.random()<.6]
        back=[e for e in gone if rng.random()<.5]; rng.shuffle(back)
        g={(e['w'],e['n']) for e in gone}; seq=[e for e in L if (e['w'],e['n']) not in g]+back
        if seq and rng.random()<.3: seq=seq+[rng.choice(seq)]
        return {(e['w'],e['n']) :e for e in seq},reduce(fold,seq,({},{})),len(back)
    (a,A,x),(b,B,y),(c,C,z)=F(),F(),F(); late+=x+y+z
    def norm(s): return s[0],{w:v for w,v in s[1].items()}
    U={**a,**b,**c}; want={(e['w'],e['n']) for e in live(list(U.values()))}
    M=merge(merge(A,B),C)
    for n,ok in(('comm',merge(A,B)==merge(B,A)),('assoc',M==merge(A,merge(B,C))),('idem',merge(A,A)==A),('exact',set(M[0])==want)):
        if not ok: bad[n]=bad.get(n,0)+1
print(lo,hi,'violations',bad,'late originals',late)
