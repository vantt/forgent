---
id: p-k5cjv2axt5
title: Doctor warns when the installed fgos shim is older than the active release
status: proposed
priority: P3
area: packaging-distribution
workType: task
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-oc4v@fg-server2
---

# Why

The host at ~/.local/bin/fgos can be an old release (0.2.0 was seen) while another release is active. A hook or script that is pointed at it answers rule-owner-unknown for rule units the old host does not know, and agents learn of the mismatch only when a commit is refused. fgos doctor's active-release check does not flag it.

# Done when

fgos doctor reports a read-only warning that names both the installed shim's release and the active release when they differ, and the hook's refusal names the release to activate.

# Notes

Split from p-kjljfqhh3h, whose worktree-commit half was fixed by plan 261220-1334-fast-p-guggj5ur4z. A doctor row needs an entry in packages/distribution/contracts/doctor-registry.v1.json.
