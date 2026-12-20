import re,sys,glob
rows=[]
for p in sorted(glob.glob(sys.argv[1]+'/cargo-log-*/cargo.log')):
    lines=open(p,errors='replace').read().split('\n')
    cur=None; panics={}
    # collect panic messages: "---- name stdout ----" followed by "thread '..' panicked at file:line:\nmsg"
    i=0
    while i<len(lines):
        l=lines[i]
        m=re.match(r'=== CRATE (\S+)',l)
        if m: cur=m.group(1)
        m=re.match(r'---- (\S+) stdout ----',l)
        if m:
            name=m.group(1); msg=''
            for j in range(i+1,min(i+25,len(lines))):
                if 'panicked at' in lines[j]:
                    msg=' '.join(x.strip() for x in lines[j+1:j+3])
                    break
            panics[name]=msg[:240]
        m=re.match(r'test (\S+) \.\.\. FAILED',l)
        if m: rows.append((cur,m.group(1),panics.get(m.group(1),'')))
        i+=1
    # fill late panics
    rows=[(c,n,panics.get(n,m) if not m else m) for c,n,m in rows]
for r in rows: print('\t'.join(r))
