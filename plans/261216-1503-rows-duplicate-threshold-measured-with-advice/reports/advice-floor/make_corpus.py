import json,subprocess,os,re,sys
S=sys.argv[1]
g=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True,check=True).stdout
pairs=json.load(open("plans/261210-1810-semantic-search-space/reports/rows-pairs.json"))["pairs"]
ids={p[k] for p in pairs for k in "ab"}
first={}
cur=None
for l in g("log","--reverse","--no-renames","--diff-filter=A","--name-only","--format=@%H","--","plans/backlog/").splitlines():
    if l.startswith("@"):cur=l[1:]
    elif l.endswith(".md"):
        n=os.path.basename(l)
        for i in ([m.group(1)] if (m:=re.match(r"(p-[a-z0-9]+)-",n)) and m.group(1) in ids else [x for x in ids if x.startswith("wf-") and n.startswith(x)]):
            first.setdefault(i,(cur,l))
print("missing",ids-set(first))
man=[];seen=set()
for i,(c,p) in first.items():
    n=os.path.basename(p);open(f"{S}/corpus/{n}","w").write(g("show",f"{c}:{p}"));man.append((i,n,"L"));seen.add(i)
for p in g("ls-files","plans/backlog/*.md").split():
    t=open(p).read();i=re.search(r"^id: *(\S+)",t,re.M);st=re.search(r"^status: *(\S+)",t,re.M)
    if not i or not st or st.group(1) in("done","dropped"):continue
    i=i.group(1);n=os.path.basename(p)
    if i in seen: man=[(a,b,c+"O") if a==i else (a,b,c) for a,b,c in man]
    else: open(f"{S}/corpus/{n}","w").write(t);man.append((i,n,"O"))
open(f"{S}/manifest.tsv","w").write("".join("\t".join(m)+"\n" for m in man));print(len(man),sum("L" in m[2] for m in man),sum("O" in m[2] for m in man))
