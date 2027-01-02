---
id: p-xpd3c42wr7
title: "Clear the remainder of the architecture gate: the run-supervisor to write-scope edge and two exceptions that change nothing"
status: done
statusC: done
priority: P1
area: component-authority
parent: p-imqzfvepfo
created: 2026-12-07
createdBy: secretary:fgos-tmsv@fg-server2
---

# Why

Plan 261205-2102-component-authority-active-gate landed on main at fec1020de7 and is closed, but the land gate entry was held out of .fgos/config.yaml at 9598a87517: the land door runs from the old active release, which does not substitute {base}, so a land probe got the literal word and refused with '{base}' does not name a commit. Closing the plan must not hide what is not finished.

## Status 2026-12-14

Already done, not part of this row any more: the land gate entry `fgos authority check --diff {base}` is back in .fgos/config.yaml (plan 261209-1124-land-gate-runs-layering-check, landed at 22ca87bb24), the activated host refuses a violating diff in a scratch worktree (that plan's reports/phase-01-report.md), and the release check records the authority score with the activated host since 2026-12-11 (.fgos/config.yaml, release check `authority`).

# Done when

(1) The edge packages/run-supervisor/rust/src/lib.rs -> packages/write-scope/src/lib.rs no longer breaks hexagon order-downward and port-wiring (still reported by `fgos authority check --all` on 2026-12-14), or it is a named exception with its reason; (2) the two exception lines that change nothing (src/state/decision-question.mjs, src/runner/work-dispatch.mjs, both `changesNothing: true`) are removed; Dropped by the owner on 2026-12-14 (answer A): the live probe land. The refusal is proven by apps/fgos/tests/authority_check.rs (cases near :194 and :339) and the scratch-worktree run of plan 261209-1124, and the gate is in .fgos/config.yaml. Done 2026-12-14: the score is read. First authority.score-measured event 2026-12-07T08:11:40Z (seq 17370): 592 violations (157 order-downward, 424 port-wiring, 11 ring), 2138 files, 19 unchecked, 159 exceptions, 2 changing nothing; 65 events since; latest 2026-12-14T06:02:34Z (seq 21680): 588. The other remainder items below are either fixed or filed as their own rows.

## Notes 2026-12-14 (read-only triage)

- Item (1): the code is right. packages/run-supervisor/rust/src/head_request.rs (~1225, ~1241) reuses the pure matcher fgos_write_scope::canonicalize and matches_including_store, the same one the land door uses. The edge breaks the rule only because hexagon order puts kernel above infra, so no adapter may import a pure shared primitive. It is one of 126 infra-to-kernel edges (252 of the 588 violations). Whether infra may import kernel is an open owner question; a yes closes item (1) with a change in packages/component-authority/rust/src/check/rules.rs and the hexagon rules in the component-authority spec.
- Item (2): delete packages/component-authority/model/components.yaml exceptions for src/state/decision-question.mjs (~:722) and src/runner/work-dispatch.mjs (~:1106) and the matching sentence in the spec (~:138).
- Two remainder lines below should become their own rows: the session_rotation_hook test (apps/fgos/src/wiring/session_rotation_hook.rs ~:1453 reads the real .fgos; fix with a fixture through the fgos(tag) helper ~:858), and worktree create --base <short id> answering the wrong code worktree-base-not-direct (packages/git/rust/src/worktree.rs ~:290). The scratch clone on fg-server is a manual cleanup by the owner.

## Original done-when (2026-12-07, kept for history)


After a release that carries the plan is activated: (1) the authority land gate entry is back in .fgos/config.yaml (its saved text is in the supervisor job tmp, authority-gate-config-block.txt; ask the supervisor); (2) a probe branch that adds import './seal-coalescing.mjs'; at the top of src/event-store/native.mjs is landed and refused land-gate-failed naming hexagon/order-downward, then the probe branch and worktree are removed; (3) fgos release check --worktree on the landed tip runs and the first authority.score-measured event is read. The remainder of reports/closing-report.md is either fixed or filed as its own rows.

# Notes

Remainder from plans/261205-2102-component-authority-active-gate/reports/closing-report.md: the real edge packages/run-supervisor/rust/src/lib.rs -> packages/write-scope/src/lib.rs breaks hexagon order-downward and port-wiring (already on main, reported not refused); two exceptions lines change nothing (src/state/decision-question.mjs, src/runner/work-dispatch.mjs); the session_rotation_hook test reads the checkout's real .fgos and fails in any linked worktree; fgos worktree create --detach --base <commit id> refuses a bare object id (worktree-base-not-direct); a scratch clone with m.wt and m.wt-fgos-aside is left on fg-server and the delete guard refuses removing it from an agent. fgos doctor OOM is already p-724nd5ouro. Requested by lead:SUPERVISOR mail 593f2c867b2c4c34, confirmed by the owner.
