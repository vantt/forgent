"""Step 7 of phase 03: baseline graph-health numbers from the door's answers (the numbers phase 09 will print).
Usage: python3 health.py <scratch>   (needs rows.json from dump_edges.py; calls `fgos backlog query ready`)
Edge model: ordering edges are dependsOn (row waits for target) and parent (the parent waits for its child); the
others (discoveredFrom, mergedInto, source) are provenance and count only as "has an edge"."""
import collections, json, subprocess, sys
S = sys.argv[1]
rows = json.load(open(f"{S}/rows.json"))
ready = json.loads(subprocess.run(["fgos", "backlog", "query", "ready", "--json"], capture_output=True, text=True,
                                  check=True).stdout)["data"]["ready"]
def many(v):
    return v if isinstance(v, list) else [v] if v else []
order, touched = set(), collections.defaultdict(set)
for i, r in rows.items():
    for t in many(r["links"].get("dependsOn")):
        order.add((i, t)); touched[i].add(t); touched[t].add(i)
    if r["links"].get("parent"):
        order.add((r["links"]["parent"], i)); touched[i].add(r["links"]["parent"]); touched[r["links"]["parent"]].add(i)
    for k in ("discoveredFrom", "mergedInto"):
        for t in many(r["links"].get(k)):
            touched[i].add(t); touched[t].add(i)
nodes = set(rows)
no_edge = sorted(i for i in rows if not touched[i])
ready_neighbour = sorted(i for i in ready if any(n in nodes for n in touched[i]))
# transitive reduction's complement over ordering edges between known rows
succ = collections.defaultdict(set)
for a, b in order:
    if a in nodes and b in nodes:
        succ[a].add(b)
def reach(x, seen=None):
    seen = set() if seen is None else seen
    for y in list(succ.get(x, ())):
        if y not in seen:
            seen.add(y); reach(y, seen)
    return seen
redundant = sorted((a, b) for a in list(succ) for b in list(succ[a]) if any(b in reach(s) for s in list(succ[a]) if s != b))
print(json.dumps({
    "open rows": len(rows),
    "rows with no edge at all": len(no_edge),
    "share without an edge": round(len(no_edge) / len(rows), 3),
    "ordering edges (dependsOn + parent) between open rows": sum(len(v) for v in succ.values()),
    "dependsOn edges": sum(len(many(r["links"].get("dependsOn"))) for r in rows.values()),
    "ready rows": len(ready),
    "ready rows with an open neighbour": len(ready_neighbour),
    "proposed edges waiting": "0 (the state does not exist before phase 02)",
    "stale proposed edges": "0 (same)",
    "redundant ordering edges": len(redundant),
    "redundant list": redundant,
}, indent=1))
