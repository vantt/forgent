---
id: p-7qnyzwo3wa
title: A pending footprint widen cannot be withdrawn, so a wrong widen blocks every land of its plan
status: done
statusC: done
priority: P1
area: supervision
created: 2026-12-09
createdBy: supervisor:fgos-jayv@fg-server2
---

# Why

On 2026-12-09 plan 261125-2137 widened phases 1, 2 and 3 for the same file (mutation-census.v1.json). Every land writes all pending widens into plan.md, and plan-contract-check refuses the result (exclusion-in-one-layer), so no phase of wave 1 can land. No verb removes a pending widen under .fgos/runtime/pending-widens/; the only fix is a hand delete, which needed an owner question (q-6z5u5hxwcn).

# Done when

A lead (for its own plan) or the supervisor can withdraw one pending widen through a door, and a test pins that a withdrawn widen no longer enters the effective footprint or the next land.

# Notes

Found at supervisor wake 2026-12-09 12:35 on fg-server2. Related: p-emk3d4batf (the regenerate overflow that led to the widens). A widen could also be refused up front when it would put one path into two phases of the same wave.

2026-12-16, wider effect: a pending widen of a plan that is already `done` now refuses every `fgos backlog checkpoint`, not only the lands of its own plan. The fast plan 261215-1738-fast-p-ul4fzg7m7f queued `.fgos/config.yaml` on 2026-12-15. The path is guarded for `lane: fast`, so plan-contract-check refuses the rendered plan (reproduced in a scratch copy: `fast-lane: code path ".fgos/config.yaml" matches a guarded path`), and the checkpoint answers `commit-rejected` without that line. It names both plans with a queued widen, though only this one fails the check. Worth covering in the fix: refuse such a widen when it is asked for, drop the queued widens of a plan that closes, and show the ERROR lines in the refusal. Owner question about moving this one aside: ref plan:261215-1738-fast-p-ul4fzg7m7f.
