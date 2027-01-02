---
id: p-j3glrh65zr
title: "fleet-coordination: ask another of the owner's machines to take a release, with instructions"
status: proposed
area: fleet-coordination
workType: task
created: 2027-01-02
createdBy: agent:claude-nq7s@fg-server2
---

# Why

While building fleet-coordination the owner saw the need to ask another machine to upgrade and to hand over how to do it. Today this is done by hand. The approved design excludes activating a release over the command door and excludes free text there.

# Done when

A request naming the target release and where its instructions are reaches the other machine, is visible to whoever may act there, and its outcome can be read back; nothing is activated by the request itself.

# Notes

Needs a discussion first: request versus remote execution, how instructions travel (a reference to a committed document rather than free text), and who accepts on the receiving machine.
