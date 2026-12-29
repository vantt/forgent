"""Merge laws of three ways to forget. Events: dict(w,n,seen,ts,kind,x[,names]). Delivery is gap-free per writer and causal."""
import random,sys,itertools
W=7
def gen(rng,skew,away):
    ws='ABC'; know={w:{} for w in ws}; ev={}; off={w:(rng.choice([0,0,9,30]) if skew else 0) for w in ws}; t=0; xs=0
    for _ in range(rng.randint(8,30)):
        t+=rng.choice([0,0,1,3,5]); w=rng.choice(ws)
        if rng.random()<(.25 if away else .7):
            o=rng.choice([v for v in ws if v!=w])
            for v,n in know[o].items(): know[w][v]=max(know[w].get(v,0),n)
        S=[e for e in ev.values() if know[w].get(e['w'],0)>=e['n']]
        L=live(S); byx={}
        for e in L: byx.setdefault((e['x']),[]).append(e)
        r=rng.random(); names=()
        openx=[x for x,es in byx.items() if not any(e['kind'] in('end','unhold') for e in es)]
        endx=[x for x,es in byx.items() if any(e['kind'] in('end','unhold') for e in es)]
        if r<.25 or not byx: xs+=1; x=('h' if rng.random()<.3 else 'e')+str(xs); k='hold' if x[0]=='h' else 'assign'
        elif r<.55 and openx: x=rng.choice(openx); k='pause' if rng.random()<.3 else 'run'; 
        elif r<.75 and openx: x=rng.choice(openx); k='unhold' if x[0]=='h' else 'end'
        elif endx: x=rng.choice(endx); k='forget'; names=tuple((e['w'],e['n']) for e in byx[x])
        else: x='tick'; k='tick'
        if x[0]=='h' and k in('run','pause'): x='tick';k='tick'
        n=know[w].get(w,0)+1; know[w][w]=n
        ev[w,n]=dict(w=w,n=n,seen=dict(know[w]),ts=t+off[w],kind=k,x=x,names=names)
    return ev
def live(S):
    gone={d for e in S for d in e['names']}
    return [e for e in S if (e['w'],e['n']) not in gone and e['kind'] not in('forget','tick')]
def cut(rng,ev):
    c={}
    for w in 'ABC':
        ns=[n for v,n in ev if v==w]
        if ns:
            n=rng.randint(0,max(ns))
            if n: 
                for v,m in ev[w,n]['seen'].items(): c[v]=max(c.get(v,0),m)
    return {k:e for k,e in ev.items() if e['n']<=c.get(k[0],0)}
def order(rng,S):
    left=dict(S); done={}; out=[]
    while left:
        r=[e for e in left.values() if all(done.get(v,0)>=m-(1 if v==e['w'] else 0) for v,m in e['seen'].items()) and done.get(e['w'],0)==e['n']-1]
        e=rng.choice(r); out.append(e); done[e['w']]=e['n']; del left[e['w'],e['n']]
    return out
class Named:            # the new rule: forgetting is an event that names records
    def zero(s): return ({}, {})
    def fold(s,st,e):
        rec,cnt=dict(st[0]),{w:(u,l) for w,(u,l) in st[1].items()}
        d=(e['w'],e['n']); u,l=cnt.get(e['w'],(0,frozenset()))
        if e['n']<=u: return st
        keep=e['kind'] not in('forget','tick')
        cnt[e['w']]=(e['n'],l|{e['n']} if keep else l)
        if keep: rec[d]=(e['x'],e['kind'],e['ts'])
        for w,n in e['names']:
            rec.pop((w,n),None); u,l=cnt[w]; cnt[w]=(u,l-{n})
        return rec,cnt
    def merge(s,a,b):
        cnt={}
        for w in {*a[1],*b[1]}:
            if w not in a[1] or w not in b[1]: cnt[w]=a[1].get(w) or b[1].get(w); continue
            (u,l),(v,m)=a[1][w],b[1][w]
            cnt[w]=(max(u,v),frozenset(n for n in l|m if (n in l or n>u) and (n in m or n>v)))
        rec={d:r for d,r in {**a[0],**b[0]}.items() if d[1] in cnt[d[0]][1]}
        return rec,cnt
class Horizon:          # refuted 3: an entry goes by its age. 1 is the same with only ended ones going
    def __init__(s,endonly): s.eo=endonly
    def zero(s): return ({},0)
    def sweep(s,rows,h):
        return {x:r for x,r in rows.items() if x[0]=='h' or max(i[2] for i in r)>=h-W or (s.eo and not any(i[1]=='end' for i in r))}
    def fold(s,st,e): 
        if e['kind']in('forget','tick'): return s.merge(st,({},e['ts']))
        return s.merge(st,({e['x']:frozenset([(e['w'],e['n'],e['ts'] ) if 0 else ((e['w'],e['n']),e['kind'],e['ts'])])},e['ts']))
    def merge(s,a,b):
        h=max(a[1],b[1]); A,B=s.sweep(a[0],h),s.sweep(b[0],h)
        return s.sweep({x:A.get(x,frozenset())|B.get(x,frozenset()) for x in {*A,*B}},h),h
def run(rule,seeds,skew,away):
    bad={}; 
    for seed in range(seeds):
        rng=random.Random(seed); ev=gen(rng,skew,away); F=lambda S:__import__('functools').reduce(rule.fold,order(rng,S),rule.zero())
        a,b,c=[cut(rng,ev) for _ in range(3)]; A,B,C=F(a),F(b),F(c); m=rule.merge
        def chk(n,ok):
            if not ok: bad[n]=bad.get(n,0)+1
        chk('order',A==F(a)); chk('comm',m(A,B)==m(B,A)); chk('assoc',m(m(A,B),C)==m(A,m(B,C))==m(m(A,C),B)); chk('idem',m(A,A)==A)
        chk('merge=fold',m(A,B)==F({**a,**b}))
        if isinstance(rule,Named):
            U={**a,**b}; got=set(m(A,B)[0]); want={(e['w'],e['n']) for e in live(list(U.values()))}
            chk('exact',got==want)
            named={d for e in U.values() for d in e['names']}
            chk('hold/pause lost',all(k in got for k,e in U.items() if e['kind'] in('hold','pause') and k not in named))
            nf=sum(len(e['names']) for e in U.values()); bad['_forgotten']=bad.get('_forgotten',0)+nf
            # an ended thing may only stand open again through a record its forgetting never saw
            ghosts=[k for k in got if ev[k]['x'] in {e['x'] for e in U.values() if e['names']}]
            bad['_late records after a forget']=bad.get('_late records after a forget',0)+len(ghosts)
    return bad
N=int(sys.argv[1])
for skew,away in itertools.product((0,1),(0,1)):
    print('clocks apart' if skew else 'clocks in step','| often away' if away else '| often synced')
    for n,r in(('refuted 1, ended by age',Horizon(True)),('refuted 3, all by age',Horizon(False)),('NEW, forget is an event',Named())): print('  ',n,run(r,N if n[0]=='N' else N//10,skew,away))
