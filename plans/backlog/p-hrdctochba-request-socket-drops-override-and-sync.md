---
id: p-hrdctochba
title: "A head's `fgos run` through the request socket drops `--override` and `--sync`, so an owner-approved override binds the default pool instead (run-supervisor, P1; source: lead of plan 261117-0833, 2026-11-30)"
status: proposed
priority: P1
area: run-supervisor
created: 2026-11-30
---

# Why

The owner approved one phase 9 run of plan 261117-0833 pinned with `--override claude` (q-p7nb2ez35z, answer A). The lead ran it from its confined seat; `fgos can-i run … --override claude` answered `allow`. The request socket forwarded only `--provider`, `--capability`, `--worktree` and `--writes`, dropped `--override claude` and `--sync main`, and the unit (`unit-run-1796005693663-943b291c`, ticket `c-1886-1796005693137`) bound `thehive`/deepseek again, the route that already failed four times. The permission table allows the argv but the forwarder silently narrows it, so the approved run cannot happen from any head.

# Done when

The head request frame for `run` carries every flag the host verb accepts that the permission table allows (at least `--override` and `--sync`), or refuses the call by name instead of dropping a flag. One owning test sends `run --override <id> --sync main` through the socket and shows the host run receives both.

# Notes

Evidence: `plans/261117-0833-standardize-invocation-and-account-config/reports/phase-09-owner-override.md`. Related: p-2gucjbaqev (live fallback walks to an unusable pool).
