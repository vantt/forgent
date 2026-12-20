import re,sys
def parse(path):
    lines=open(path,errors='replace').read().split('\n')
    out=[]
    for i,l in enumerate(lines):
        m=re.match(r'^not ok (\d+) - (.*)$',l)
        if not m: continue
        title=m.group(2); err='';loc=''
        for j in range(i+1,min(i+60,len(lines))):
            s=lines[j]
            if s.startswith('# Subtest') or re.match(r'^(not )?ok \d+ ',s): break
            t=s.strip()
            if t.startswith('location:') and not loc:
                mm=re.search(r"test[\\/]+([^']*?\.test\.mjs)",t.replace('\\\\','/'))
                loc=mm.group(1).replace('\\','/') if mm else t
            if t.startswith('error:') and not err:
                e=t[6:].strip()
                if e in('|-','|'): e=(lines[j+1].strip()+' '+lines[j+2].strip()).strip()
                err=e
        out.append((loc,title[:110],err[:300]))
    return out
for p in sys.argv[1:]:
    for r in parse(p): print('\t'.join(r))
