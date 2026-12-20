"""Step 4 of phase 03: recall@1/3/5/10 of declared edges among the embedding search's neighbours.
Usage: python3 recall.py <scratch>   (reads <scratch>/rows.json, manifest.tsv, scores.tsv)
Rank of B for A: 1 + number of rows scored strictly higher for A, within the 'open' set (the `rows` space as the door
sees it) and within 'rows' (open + closed rows) and within 'wide' (rows + plan files). B must be in the set to be ranked; a missing B (a closed
row, for the open set) is counted as not found there."""
import collections, json, sys
S = sys.argv[1]
rows = json.load(open(f"{S}/rows.json"))
kind = {l.split("\t")[0]: l.split("\t")[2].strip() for l in open(f"{S}/manifest.tsv")}
sc = collections.defaultdict(dict)
for l in open(f"{S}/scores.tsv"):
    p = l.rstrip("\n").split("\t")
    if len(p) == 3 and p[1] and p[2]: sc[p[0]][p[1]] = float(p[2])
def rank(a, b, space):
    s = sc[a].get(b)
    if s is None: return None
    ok = {"open": ("open",), "rows": ("open", "closed"), "wide": ("open", "closed", "plan")}[space]
    if kind.get(b) not in ok: return None
    return 1 + sum(1 for o, v in sc[a].items() if v > s and kind.get(o) in ok)
def edges(key):
    out = []
    for i, r in rows.items():
        v = r["links"].get(key)
        for t in (v if isinstance(v, list) else [v] if v else []):
            if not t.startswith(("discussion:", "plan:")): out.append((i, t))
    return out
def table(name, es):
    print(f"\n{name}: {len(es)} edges")
    for space in ("open", "rows", "wide"):
        rk = [rank(a, b, space) for a, b in es if a in sc]
        asked = len(rk); found = [r for r in rk if r]
        row = " ".join(f"@{k}={sum(r <= k for r in found)}/{asked}" for k in (1, 3, 5, 10))
        print(f"  {space:5s} asked={asked} in-space={len(found)} {row}")
        if name == "dependsOn": print("    ranks:", rk)
for k in ("dependsOn", "parent", "discoveredFrom", "mergedInto"):
    table(k, edges(k))
