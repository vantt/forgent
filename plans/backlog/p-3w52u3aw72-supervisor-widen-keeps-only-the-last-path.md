---
id: p-3w52u3aw72
title: "`fgos supervisor widen` keeps only the last of several `--path` flags, so widening N paths costs N commits and N merge-slot turns (supervision, priority P2; source: head:lead-forgent-261129-0800-confin-c6b5f via coordination-help 512f36a77b0c0903, 2026-11-29)"
status: proposed
priority: P2
area: supervision
created: 2026-11-29
---

# Why

The verb's help says `--path` is repeatable, but its schema in `src/cli/command-registry.mjs` (`supervisor.widen.parameters.properties.path`) is `type: 'string'`, so a repeated flag keeps only the last value. The lead of plan 261129-0800-confined-heads-locks needed 8 skill paths for phase 7 criterion 7 and had to run 8 widens (commits e2e8a61548 .. caf01bb3bc), each one a commit on main and a merge-slot turn, which other lands wait behind (writes-to-main rule).

# Done when

One `fgos supervisor widen ... --path a --path b` call adds every named path in one commit, and its owning test widens with two paths and finds both in the footprint. The help text and the schema agree.

# Notes

Related: p-fazk3xuzie (widen has no head-socket route from a confined lead). The same lead reports that from a cage the verb takes the merge slot in place instead of routing through the request socket; that is p-fazk3xuzie's scope, not this row's.
