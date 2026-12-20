"""Precision of the embedding neighbours by score, open rows only, top 5 per sampled row (labels from labels.tsv).
Usage: python3 bands.py <scratch>"""
import json, sys
S = sys.argv[1]
sample = json.load(open(f"{S}/sample.json"))
lab = {}
for l in open(f"{S}/labels.tsv"):
    p = l.rstrip("\n").split("\t"); lab[(p[0], p[1])] = lab[(p[1], p[0])] = p[2]
pairs = [(a, b, s) for a, d in sample.items() for b, s in d["near"]]
print("score floor | pairs | real relation (R, D, K, B) | precision | rows with any")
for t in (0.0, 0.88, 0.90, 0.91, 0.92, 0.93, 0.94, 0.96):
    sel = [(a, b) for a, b, s in pairs if s >= t]
    real = sum(lab.get(p) in {"R", "D", "K", "B"} for p in sel)
    rows = len({a for a, b in sel})
    print(f"{t:.2f} | {len(sel)} | {real} | {real/len(sel) if sel else 0:.2f} | {rows}")
