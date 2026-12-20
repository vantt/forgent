"""Step 2 of phase 03: the corpus files. Open rows as they read on main today, closed rows as they read the commit
before they left plans/backlog/, plan files (plans/*/plan.md) as they read today.
Usage (from the repository root): python3 make_corpus.py <scratch>   (scratch has an empty corpus/ folder)
Writes <scratch>/corpus/*, <scratch>/manifest.tsv  (id, file, kind) with kind open|closed|plan."""
import os, re, subprocess, sys
S = sys.argv[1]
def g(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout
def rid(text, fallback):
    m = re.search(r"^id: *(\S+)", text, re.M)
    return m.group(1) if m else fallback
man, seen = [], set()
for p in g("ls-files", "plans/backlog/*.md").split("\n"):
    if not p.endswith(".md") or os.path.basename(p) == "backlog.md": continue
    t = open(p).read(); i = rid(t, None)
    if not i or i in seen: continue
    seen.add(i); n = os.path.basename(p)
    open(f"{S}/corpus/{n}", "w").write(t); man.append((i, n, "open"))
cur = None
for l in g("log", "--no-renames", "--diff-filter=D", "--name-only", "--format=@%H", "--", "plans/backlog/").splitlines():
    if l.startswith("@"): cur = l[1:]; continue
    if not l.endswith(".md") or os.path.basename(l) == "backlog.md": continue
    r = subprocess.run(["git", "show", f"{cur}^:{l}"], capture_output=True, text=True)
    if r.returncode: continue
    i = rid(r.stdout, None)
    if not i or i in seen: continue
    seen.add(i); n = os.path.basename(l)
    open(f"{S}/corpus/{n}", "w").write(r.stdout); man.append((i, n, "closed"))
for p in sorted(g("ls-files", "plans/*/plan.md").split("\n")):
    if not p.endswith("plan.md"): continue
    d = p.split("/")[1]; i = "plan:" + d; n = d + "-plan.md"
    open(f"{S}/corpus/{n}", "w").write(open(p).read()); man.append((i, n, "plan"))
open(f"{S}/manifest.tsv", "w").write("".join("\t".join(m) + "\n" for m in man))
import collections; print(collections.Counter(m[2] for m in man))
