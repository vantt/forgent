"""Count the fsync-family calls of one traced land, by place.

A ref directory counts as synced "with nothing new" when no process of the trace changed an entry of it since its
previous fsync in the same trace.

usage: count-fsyncs.py <output of strace -f -y -ttt -T>
"""
import collections
import os
import re
import sys

LINE = re.compile(r"^(\d+)\s+(\d+\.\d+)\s+(.+)$")
SYNCS = ("fsync", "fdatasync", "syncfs")
ENTRY = ("rename", "link", "unlink", "mkdir", "rmdir", "open", "creat")


def is_ref_dir(path):
    return path.endswith("/.git") or re.search(r"/refs(/|$)", path) is not None


def place(path):
    if re.search(r"/objects/([0-9a-f]{2}|pack|info)$", path):
        return "object directories (xx, pack, info)"
    if path.endswith("/objects"):
        return "objects/ itself"
    if "/objects/" in path:
        return "object files"
    if "/fgos/git/" in path or path.endswith("/.git/fgos"):
        return "journal records and directories"
    if is_ref_dir(path):
        return "ref directories and files"
    return "other"


def read_calls(trace):
    calls, started = [], {}
    for raw in open(trace, errors="replace"):
        m = LINE.match(raw.rstrip("\n"))
        if not m:
            continue
        pid, at, rest = int(m[1]), float(m[2]), m[3]
        if "<unfinished ...>" in rest:
            started[pid] = (at, rest.replace("<unfinished ...>", ""))
            continue
        resumed = re.match(r"^<\.\.\. \w+ resumed>(.+)$", rest)
        if resumed:
            if pid not in started:
                continue
            at, head = started.pop(pid)
            rest = head + resumed[1]
        call = re.match(r"^(\w+)\((.+)$", rest)
        if call:
            took = re.search(r"<(\d+\.\d+)>$", rest)
            calls.append((at, float(took[1]) if took else 0.0, call[1], call[2]))
    return sorted(calls)


def main():
    changed, last, count, idle, spans = {}, {}, collections.Counter(), 0, []
    for at, took, name, args in read_calls(sys.argv[1]):
        if name in SYNCS:
            fd = re.match(r"\d+<([^>]+)>", args)
            path = fd[1] if fd else "?"
            count[place(path)] += 1
            spans.append((at, at + took))
            if is_ref_dir(path) and path in last and changed.get(path, 0) <= last[path]:
                idle += 1
            last[path] = at
        elif name.startswith(ENTRY) and ") = -1" not in args:
            if name.startswith("open") and "O_CREAT" not in args:
                continue
            for quoted in re.findall(r'"([^"]+)"', args)[:2]:
                if quoted.startswith("/"):
                    changed[os.path.dirname(quoted)] = at
    elapsed, end = 0.0, 0.0
    for a, b in sorted(spans):
        elapsed += max(0.0, b - max(a, end))
        end = max(end, b)
    print(f"{sum(count.values())} fsync calls, {elapsed:.1f} s elapsed, {idle} of them on ref directories with nothing new")
    for where, n in count.most_common():
        print(f"    {n:4d}  {where}")


main()
