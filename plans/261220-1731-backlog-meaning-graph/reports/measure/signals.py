"""Step 5 of phase 03: the four deterministic signals as candidate-pair generators over the open rows, with how many
declared edges each reaches. Run from the repository root: python3 signals.py <scratch>  (writes <scratch>/signals.json)
A pair is (A, B): "row A relates to row B", B any row id known to the corpus (open or closed).
  id-named     A's text contains B's id.
  directed     A's text has a directed phrase ("waits for|after|blocked by|depends on|requires|prerequisite of|
               needs|replaces|supersedes|builds on" followed by a row id) -> pair (A, id).
  footprint    a plan whose frontmatter `source:` cites A and a plan that cites B list a shared footprint path
               (plans/** and changelog.d/** ignored; a path listed by 10 or more plans is too common to count).
  siblings     A and B have the same parent and no dependsOn between them."""
import collections, glob, json, re, sys
S = sys.argv[1]
rows = json.load(open(f"{S}/rows.json"))
man = [l.rstrip("\n").split("\t") for l in open(f"{S}/manifest.tsv")]
kind = {m[0]: m[2] for m in man}
def body(raw):
    # the rendered frontmatter repeats the declared edges; only the prose may count as a signal
    parts = raw.split("---", 2)
    return parts[2] if raw.startswith("---") and len(parts) == 3 else raw
text = {m[0]: body(open(f"{S}/corpus/{m[1]}").read()) for m in man if m[2] == "open"}
ids = {i for i in kind if not i.startswith("plan:")}
ID = re.compile(r"\b(p-[a-z0-9]{6,12}|STR\d+[a-z]?)\b")
PHRASE = re.compile(r"(waits? for|after|blocked by|depends? on|requires?|prerequisite(?: of)?|needs?|replaces|supersedes|builds on)"
                    r"[^.\n]{0,40}?\b(p-[a-z0-9]{6,12}|STR\d+[a-z]?)\b", re.I)
sig = {"id-named": set(), "directed": set(), "footprint": set(), "siblings": set()}
for a, t in text.items():
    for b in set(ID.findall(t)):
        if b != a and b in ids:
            sig["id-named"].add((a, b))
    for m in PHRASE.finditer(t):
        b = m.group(2)
        if b != a and b in ids:
            sig["directed"].add((a, b))
cites = collections.defaultdict(set)
for p in glob.glob("plans/*/plan.md"):
    raw = open(p).read()
    fm = raw.split("---")[1] if raw.startswith("---") else ""
    src = re.search(r"^source:\n((?:  - .*\n)+)", fm, re.M)
    foot = re.search(r"^footprint:\n((?:  - .*\n)+)", fm, re.M)
    if not src or not foot:
        continue
    cited = {i for i in ID.findall(src.group(1)) if i in ids}
    paths = {x.strip()[2:].strip() for x in foot.group(1).splitlines()}
    paths = {x for x in paths if not x.startswith("plans/") and not x.startswith("changelog.d")}
    for i in cited:
        cites[i] |= paths
users = collections.Counter(x for ps in cites.values() for x in ps)
byrow = {i: {x for x in ps if users[x] < 10} for i, ps in cites.items()}
for a in rows:
    for b in byrow:
        if a != b and a in byrow and byrow[a] & byrow[b]:
            sig["footprint"].add((a, b))
kids = collections.defaultdict(list)
for i, r in rows.items():
    if r["links"].get("parent"):
        kids[r["links"]["parent"]].append(i)
dep = {(i, d) for i, r in rows.items() for d in ([r["links"]["dependsOn"]] if isinstance(r["links"].get("dependsOn"), str) else (r["links"].get("dependsOn") or []))}
for p, ks in kids.items():
    for a in ks:
        for b in ks:
            if a < b and (a, b) not in dep and (b, a) not in dep:
                sig["siblings"].add((a, b))
decl = {"dependsOn": dep,
        "parent": {(i, r["links"]["parent"]) for i, r in rows.items() if r["links"].get("parent")},
        "discoveredFrom": {(i, r["links"]["discoveredFrom"]) for i, r in rows.items() if r["links"].get("discoveredFrom")}}
print("pairs per signal:", {k: len(v) for k, v in sig.items()}, "| rows reached through a plan footprint:", len(byrow))
print("declared edges reached by each signal (either direction):")
for k, e in decl.items():
    line = {s: sum(((a, b) in v or (b, a) in v) for a, b in e) for s, v in sig.items()}
    print(f"  {k:15s} n={len(e)}", line)
json.dump({k: sorted(v) for k, v in sig.items()}, open(f"{S}/signals.json", "w"))
