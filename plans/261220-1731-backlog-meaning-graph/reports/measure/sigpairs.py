"""Lists every signal pair of the sampled rows, with the label already given (if any), for reading."""
import collections, json, re, sys
S = sys.argv[1]
sample = json.load(open(f"{S}/sample.json"))
lab = collections.defaultdict(dict)
for l in open(f"{S}/labels.tsv"):
    p = l.rstrip("\n").split("\t")
    lab[p[0]][p[1]] = p[2]; lab[p[1]][p[0]] = p[2]
fname = {l.split("\t")[0]: l.split("\t")[1] for l in open(f"{S}/manifest.tsv")}
def title(i):
    m = re.search(r'^title: *"?(.*?)"?$', open(f"{S}/corpus/{fname[i]}").read(), re.M)
    return (m.group(1) if m else i)[:90]
only = sys.argv[2] if len(sys.argv) > 2 else None
for a, d in sorted(sample.items()):
    for b, sg in d["signals"].items():
        if b not in fname: continue
        if only and only not in sg: continue
        if b in lab[a]: continue
        print(a, b, ",".join(sorted(set(sg))), "|", title(a), "||", title(b))
