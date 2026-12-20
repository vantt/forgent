"""Step 6 of phase 03: the labelled sample. 60 open rows drawn with seed 261220 from the open rows that have no declared
edge at all (no dependsOn, parent, discoveredFrom, mergedInto of their own and none pointing at them), then for each the
candidate pairs to read: its 5 nearest open rows by the embedding search plus every pair a deterministic signal names.
Usage: python3 sample.py <scratch>   (needs rows.json, scores.tsv, signals.json) -> <scratch>/sample.json"""
import collections, json, random, sys
S = sys.argv[1]
rows = json.load(open(f"{S}/rows.json"))
kind = {l.split("\t")[0]: l.split("\t")[2].strip() for l in open(f"{S}/manifest.tsv")}
sc = collections.defaultdict(dict)
for l in open(f"{S}/scores.tsv"):
    p = l.rstrip("\n").split("\t")
    if len(p) == 3 and p[1] and p[2]:
        sc[p[0]][p[1]] = float(p[2])
sig = json.load(open(f"{S}/signals.json"))
touched = set()
for i, r in rows.items():
    for k in ("dependsOn", "parent", "discoveredFrom", "mergedInto"):
        v = r["links"].get(k)
        for t in (v if isinstance(v, list) else [v] if v else []):
            touched |= {i, t}
free = sorted(i for i in rows if i not in touched and i in sc)
random.Random(261220).shuffle(free)
pick = sorted(free[:60])
out = {}
for a in pick:
    near = sorted((b for b in sc[a] if kind.get(b) == "open"), key=lambda b: -sc[a][b])[:5]
    sigs = collections.defaultdict(list)
    for s, pairs in sig.items():
        for x, y in pairs:
            if x == a:
                sigs[y].append(s)
            elif y == a and s in ("footprint", "siblings"):
                sigs[x].append(s)
    out[a] = {"near": [(b, round(sc[a][b], 3)) for b in near], "signals": {b: v for b, v in sigs.items()}}
json.dump(out, open(f"{S}/sample.json", "w"), indent=1)
print(len(free), "rows without any edge;", len(pick), "sampled")
