"""Step 1 of phase 03: every open row's declared edges and facts, read through the door (`fgos backlog show`).
Usage: python3 dump_edges.py <scratch>   (writes <scratch>/rows.json)"""
import json, subprocess, sys
S = sys.argv[1]
def fg(*a):
    return json.loads(subprocess.run(["fgos", *a, "--json"], capture_output=True, text=True, check=True).stdout)["data"]
order = fg("backlog", "query", "order")
ids = [i for layer in order["layers"] for i in layer]
rows = {}
for i in ids:
    d = fg("backlog", "show", i)
    rows[i] = {"title": d["title"], "status": d["status"], "priority": d["priority"], "area": d["area"],
               "created": d["created"], "links": d["links"], "goal": d["goal"]}
json.dump(rows, open(f"{S}/rows.json", "w"), indent=0)
print(len(rows))
