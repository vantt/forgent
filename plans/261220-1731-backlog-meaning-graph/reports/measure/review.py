"""Step 6b of phase 03: the reading sheet for the labelled sample. For each sampled row: its title and the start of its
Why, then its candidate pairs (5 nearest open rows, 3 nearest closed rows, 3 nearest plans, every pair a signal names)
with score and title. Usage: python3 review.py <scratch> <first> <last>  (prints sample rows first..last-1)"""
import collections, json, re, sys
S, lo, hi = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
kind, fname = {}, {}
for l in open(f"{S}/manifest.tsv"):
    i, f, k = l.rstrip("\n").split("\t")
    kind[i], fname[i] = k, f
sc = collections.defaultdict(dict)
for l in open(f"{S}/scores.tsv"):
    p = l.rstrip("\n").split("\t")
    if len(p) == 3 and p[1] and p[2]:
        sc[p[0]][p[1]] = float(p[2])
sample = json.load(open(f"{S}/sample.json"))
def title(i):
    t = open(f"{S}/corpus/{fname[i]}").read()
    m = re.search(r'^title: *"?(.*?)"?$', t, re.M)
    return (m.group(1) if m else fname[i])[:120]
def why(i, n=330):
    t = open(f"{S}/corpus/{fname[i]}").read()
    m = re.search(r"# Why\s+(.*?)(?:\n# |\Z)", t, re.S)
    return re.sub(r"\s+", " ", m.group(1) if m else t[:n])[:n]
for a in sorted(sample)[lo:hi]:
    print(f"\n=== {a} | {title(a)}\n    why: {why(a)}")
    seen = set()
    def show(tag, b, extra=""):
        if b in seen:
            return
        seen.add(b)
        print(f"  [{tag}] {b} {sc[a].get(b, 0):.3f} {extra}| {title(b)}")
    for k, n in (("open", 5), ("closed", 3), ("plan", 3)):
        for b in sorted((b for b in sc[a] if kind.get(b) == k), key=lambda b: -sc[a][b])[:n]:
            show(k, b)
    for b, v in sample[a]["signals"].items():
        if b in fname:
            show("sig", b, "(" + ",".join(v) + ") ")
