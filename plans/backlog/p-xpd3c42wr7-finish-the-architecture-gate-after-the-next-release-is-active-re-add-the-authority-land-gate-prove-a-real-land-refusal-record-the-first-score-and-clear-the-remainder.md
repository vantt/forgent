---
id: p-xpd3c42wr7
title: "Finish the architecture gate after the next release is active: re-add the authority land gate, prove a real land refusal, record the first score, and clear the remainder"
status: proposed
priority: P1
area: component-authority
created: 2026-12-07
createdBy: secretary:fgos-tmsv@fg-server2
---

# Why

Plan 261205-2102-component-authority-active-gate landed on main at fec1020de7 and is closed, but the land gate entry was held out of .fgos/config.yaml at 9598a87517: the land door runs from the old active release, which does not substitute {base}, so a land probe got the literal word and refused with '{base}' does not name a commit. Closing the plan must not hide what is not finished.

# Done when

After a release that carries the plan is activated: (1) the authority land gate entry is back in .fgos/config.yaml (its saved text is in the supervisor job tmp, authority-gate-config-block.txt; ask the supervisor); (2) a probe branch that adds import './seal-coalescing.mjs'; at the top of src/event-store/native.mjs is landed and refused land-gate-failed naming hexagon/order-downward, then the probe branch and worktree are removed; (3) fgos release check --worktree on the landed tip runs and the first authority.score-measured event is read. The remainder of reports/closing-report.md is either fixed or filed as its own rows.

# Notes

Remainder from plans/261205-2102-component-authority-active-gate/reports/closing-report.md: the real edge packages/run-supervisor/rust/src/lib.rs -> packages/write-scope/src/lib.rs breaks hexagon order-downward and port-wiring (already on main, reported not refused); two exceptions lines change nothing (src/state/decision-question.mjs, src/runner/work-dispatch.mjs); the session_rotation_hook test reads the checkout's real .fgos and fails in any linked worktree; fgos worktree create --detach --base <commit id> refuses a bare object id (worktree-base-not-direct); a scratch clone with m.wt and m.wt-fgos-aside is left on fg-server and the delete guard refuses removing it from an agent. fgos doctor OOM is already p-724nd5ouro. Requested by lead:SUPERVISOR mail 593f2c867b2c4c34, confirmed by the owner.
