"""Print the times of one land from the land probe's output file.

usage: read-land.py <file>
"""
import re
import sys

text = open(sys.argv[1]).read()


def number(pattern):
    found = re.search(pattern, text)
    return found[1] if found else "-"


print(
    f"wall {number(r'wall_ms=([0-9]+)')} ms, "
    f"before the slot {number(r'name: .sync., ms: ([0-9]+)')} ms, "
    f"slot held {number(r'slot_held_ms: ([0-9]+)')} ms, "
    f"candidate removal {number(r'name: .release-candidate., ms: ([0-9]+)')} ms"
)
