"""Step 6 of phase 03: would a wide space (closed rows + plan files) find the labelled "already done / same cause" cases
the open-row space misses, and at what noise? Usage: python3 wide.py <scratch> [kinds]  (kinds: comma list of closed, plan; default both; needs scores.tsv, labels.tsv, sample.json)
Advice rule under test = the one measured in measure-advice-floor.md: show at most 3 rows scored at or above a floor.
The ranking is over the wide set only (closed rows and plan files), as a separate `rows-closed` space would rank it."""
import collections, json, sys
S = sys.argv[1]
kind = {l.split("\t")[0]: l.split("\t")[2].strip() for l in open(f"{S}/manifest.tsv")}
sc = collections.defaultdict(dict)
for l in open(f"{S}/scores.tsv"):
    p = l.rstrip("\n").split("\t")
    if len(p) == 3 and p[1] and p[2]:
        sc[p[0]][p[1]] = float(p[2])
lab = {}
for l in open(f"{S}/labels.tsv"):
    p = l.rstrip("\n").split("\t")
    lab[(p[0], p[1])] = p[2]
sample = json.load(open(f"{S}/sample.json"))
opens = [i for i in sc]
KINDS = tuple(sys.argv[2].split(",")) if len(sys.argv) > 2 else ("closed", "plan")
def top(a, floor, n=3, kinds=KINDS):
    hs = sorted(((v, b) for b, v in sc[a].items() if kind.get(b) in kinds), reverse=True)
    return [(b, v) for v, b in hs if v >= floor][:n]
print("floor | open rows given advice | mean rows named | sample: rows advised, pairs shown, pairs labelled same-cause/done (Xd|Xc), precision | cases found: Xd rows, Xc rows")
for floor in (0.90, 0.91, 0.92, 0.925, 0.93, 0.935, 0.94, 0.95):
    given = sum(bool(top(a, floor)) for a in opens)
    named = sum(len(top(a, floor)) for a in opens) / len(opens)
    shown = real = 0; advised = 0; xd = set(); xc = set()
    for a in sample:
        t = top(a, floor)
        advised += bool(t)
        for b, v in t:
            shown += 1
            l = lab.get((a, b))
            if l in ("Xd", "Xc"):
                real += 1
                (xd if l == "Xd" else xc).add(a)
    print(f"{floor:.3f} | {given}/{len(opens)} = {given/len(opens):.0%} | {named:.2f} | {advised}/60, {shown}, {real} ({len(xd)}d|{len(xc)}c rows), "
          f"{(real/shown if shown else 0):.2f} | Xd rows {len(xd)}, Xc rows {len(xc)}, any {len(xd|xc)}")
print("\nlabelled same-cause/done pairs (score, rank among closed+plan, rank among open only for the same row's best open hit):")
for (a, b), l in sorted(lab.items()):
    if l in ("Xd", "Xc") and kind.get(b) in KINDS:
        s = sc[a].get(b)
        rank = 1 + sum(1 for o, v in sc[a].items() if kind.get(o) in ("closed", "plan") and v > (s or 0)) if s is not None else None
        print(f"  {l} {a} {b} score={s} wide-rank={rank}")
