import json,sys,os,collections
S=sys.argv[1];sc=collections.defaultdict(dict)
for f in("s1.tsv","s2.tsv"):
    if os.path.exists(f"{S}/{f}"):
        for l in open(f"{S}/{f}"):
            p=l.rstrip("\n").split("\t")
            if len(p)==3 and p[2]: sc[p[0]][p[1]]=float(p[2])
kind={l.split("\t")[0]:l.split("\t")[2].strip() for l in open(f"{S}/manifest.tsv")}
opn={i for i,k in kind.items() if "O" in k}
pairs=json.load(open("plans/261210-1810-semantic-search-space/reports/rows-pairs.json"))["pairs"]
R=0.956
print("queried",len(sc))
def rank(a,b):
    # b handed in with today's open rows
    s=sc[a].get(b)
    if s is None:return None,None
    return s,1+sum(1 for o,v in sc[a].items() if o in opn and o not in(a,b) and v>s)
for cls in("duplicate","distinct"):
  for p in sorted((p for p in pairs if p["class"]==cls),key=lambda p:p["tier"]):
    s,r1=rank(p["a"],p["b"]);_,r2=rank(p["b"],p["a"]);p["s"]=s;p["r"]=(r1,r2)
    if cls=="duplicate":print(p["tier"],p["a"],p["b"],s,r1,r2)
for t in(.93,.95,.956,.96,.97):
    print("refuse",t,{k:sum((p["s"] or 0)>=t for p in pairs if p["class"]==c and p["tier"].startswith(q)) for k,c,q in(("t1","duplicate","1"),("rec","duplicate","1-rec"),("t2","duplicate","2"),("dist","distinct",""))})
print("floor top | missed t1 pairs advised (either dir min/ max) t2 | open rows: share refused, share advised, mean advised")
Q=[i for i in sc if kind[i]=="O"]
for fl in(.84,.88,.89,.90,.91,.92,.93):
  for top in(1,3,5):
    def adv(p,j):return p["s"] and fl<=p["s"]<R and p["r"][j]<=top
    m1=[p for p in pairs if p["class"]=="duplicate" and p["tier"][0]=="1" and (p["s"] or 0)<R]
    m2=[p for p in pairs if p["class"]=="duplicate" and p["tier"][0]=="2" and (p["s"] or 0)<R]
    n=[len([v for v in sorted((v for o,v in sc[i].items() if o in opn and o!=i),reverse=True)[:top] if fl<=v<R]) for i in Q]
    ref=sum(any(o in opn and v>=R for o,v in sc[i].items()) for i in Q)
    f=lambda m:f"{sum(bool(adv(p,0)) for p in m)}/{sum(bool(adv(p,1)) for p in m)} of {len(m)}"
    print(fl,top,"|",f(m1),"|",f(m2),"|",len(Q),ref,f"{sum(x>0 for x in n)/len(Q):.0%}",f"{sum(n)/len(Q):.2f}")
