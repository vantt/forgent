"""Step 5 and 4 of phase 03, numbers from the labels: precision of each deterministic signal and of the embedding
neighbours on the 60 labelled rows. Usage: python3 precision.py <scratch>   (needs sample.json, signals.json, labels.tsv)
Labels: R related, D duplicate, K the other row waits for this one, B this row waits for the other, Xd the other row
(closed or a plan) already did this, Xc the other row (closed or a plan) shares its cause or origin, anything unlisted
is N. "real" = any label; "blocking" = K or B; "open real" = R, D, K or B with an open row."""
import collections, json, math, sys
S = sys.argv[1]
kind = {l.split("\t")[0]: l.split("\t")[2].strip() for l in open(f"{S}/manifest.tsv")}
sample = json.load(open(f"{S}/sample.json"))
sig = json.load(open(f"{S}/signals.json"))
lab = {}
for l in open(f"{S}/labels.tsv"):
    p = l.rstrip("\n").split("\t")
    lab[(p[0], p[1])] = lab[(p[1], p[0])] = p[2]
REAL, BLOCK = {"R", "D", "K", "B", "Xc", "Xd"}, {"K", "B"}
print("signal | pairs touching the 60 rows | real | blocking | precision real | precision blocking")
for s in ("id-named", "footprint"):
    pairs = {(a, b) for a, b in sig[s] if a in sample and b in kind}
    real = sum(lab.get(p) in REAL for p in pairs)
    blk = sum(lab.get(p) in BLOCK for p in pairs)
    print(f"{s} | {len(pairs)} | {real} | {blk} | {real/len(pairs):.2f} | {blk/len(pairs):.2f}")
print("directed and siblings are not on the sample (it holds rows with no edge): read by hand, see the report")
print("\nembedding neighbours, open rows only, 60 rows x top 5")
for k in (1, 3, 5):
    tot = real = blk = 0
    for a, d in sample.items():
        for b, _ in d["near"][:k]:
            tot += 1
            real += lab.get((a, b)) in {"R", "D", "K", "B"}
            blk += lab.get((a, b)) in BLOCK
    print(f"top {k}: {tot} pairs, real relation {real} = {real/tot:.2f}, blocking {blk}")
rows_with = sum(any(lab.get((a, b)) in {"R", "D", "K", "B"} for b, _ in d["near"]) for a, d in sample.items())
print("rows with at least one real open neighbour in the top 5:", rows_with, "of 60")
rows_sig = sum(any(lab.get((a, b)) in REAL for b in d["signals"]) for a, d in sample.items())
print("rows with at least one real pair named by a deterministic signal:", rows_sig, "of 60")
both = sum(any(lab.get((a, b)) in {"R", "D", "K", "B"} for b, _ in d["near"]) or any(lab.get((a, b)) in REAL for b in d["signals"]) for a, d in sample.items())
print("rows covered by either:", both)
n = 60; k = sum(1 for (a, b), l in lab.items() if l in BLOCK and a in sample and (a, b) in lab) // 1
blocking_rows = {a for (a, b), l in lab.items() if l in BLOCK and a in sample}
x = len(blocking_rows)
z = 1.96; p = x / n
lo = (p + z*z/(2*n) - z*math.sqrt(p*(1-p)/n + z*z/(4*n*n))) / (1 + z*z/n)
hi = (p + z*z/(2*n) + z*math.sqrt(p*(1-p)/n + z*z/(4*n*n))) / (1 + z*z/n)
print(f"\nimplicit blocking dependency: {x} of {n} rows ({p:.1%}), 95% interval {lo:.1%} to {hi:.1%}; rows: {sorted(blocking_rows)}")
c = collections.Counter(l for (a, b), l in lab.items() if a in sample)
print("label counts on pairs of the sample (each pair once per sampled row):", dict(c))
