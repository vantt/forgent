---
phase: 09
title: "Hand-offs to the Rust conversion: workflow-case-bindings to S6b (T6), the five Work rows and the work-incidents pointer to S7 (T7)"
status: pending
depends_on: []
parallel: "with P11"
owning_lane: "HARDEN (plan record only)"
effort: "0.1d"
net_size: "0 / 0 / 0 (docs)"
---

# Phase 09 — Hand-offs to S6b and S7 (re-scoped 2026-12-12)

## Context

The 11-06 version handed the Work rows to a WORK lane, which would open read verbs and delete the rows. That lane no longer receives work. The rows are now `bridge:S7` in `packages/distribution/contracts/doctor-registry.v1.json`, and program step S7 ports every bridged row into Rust. S7 runs as phase 5 (T7 Work) of `plans/261124-1026-harden-next-round/`, which is a draft gated by the decision 78 council (keep, shrink or delete Work).

The Workflow half is done on main:
- `fixWorkflowCaseBindings` writes only the sentinel (`src/setup/workflow-case-checks.mjs`).
- `fgos workflow status` returns `bindingsJudgment` (`src/workflow/case-verbs.mjs:175`).
- One thing is left: the `workflow-case-bindings` row still fails on a problem instead of warning as a pointer. Its body is Node (`checkWorkflowCaseBindings`, `bridge:S6b`, about 25 ms). Program step S6b ports and deletes that body, so the pointer form goes to S6b as an input instead of being edited here (owner, 2026-12-12, option A; L10).

Work rows on `f0d7f5bb91` (Node bodies in `src/setup/registrations.mjs`). All five pass on fg-server today.

| Row | Line | Cost 12-12 (ms) | Judgment to keep |
|---|---|---|---|
| `work-classification-vocabulary` | `:806` | 1247–1448 | an open item's risk/kind is outside its domain's vocabulary |
| `work-step-vocabulary` | `:851` | 1–2 | an open item sits on a step its domain no longer registers |
| `work-recorded-conflicts` | `:873` | 1 | recorded cross-machine conflicts (warns only) |
| `root-drift` | `:879` | 697–1876 | an `fgw/<root>` branch is ahead of its target |
| `delivered-not-on-trunk` | `:945` | 6–26 | a handed-over item's content is not on trunk (two causes, two remedies) |

`leaf-notify-drift` was retired in `1abeaaf77a` and needs nothing.

## Requirements

1. Add one bullet to "Inputs" of `plans/261124-1026-harden-next-round/phase-03-layer-t6-workflow.md`. It names this phase file and says: when S6b ports `workflow-case-bindings` into Rust, the row becomes `pointer: true` in `doctor-registry.v1.json`. It warns "N binding problem(s); run `fgos workflow status <case>`" instead of failing, costs ≤ 250 ms, and keeps only the sentinel fix under its id. Its owning test asserts the warning. The pointer table in `setup-doctor-registry.md` section 3 gains the row.
2. Add one bullet to "Inputs" of `plans/261124-1026-harden-next-round/phase-05-layer-t7-work.md`. It names this phase file and says: when S7 ports or removes the five rows, each judgment above is answered by a Work read verb (preferably an existing one, such as `fgos stale`, `fgos conflicts` or `fgos show`; RUL104). Doctor keeps one `work-incidents` pointer row (`pointer: true`, warns, cost ≤ 250 ms, names the verb). If decision 78 deletes Work, the rows and the pointer go with it.
3. Nothing in code.

## Validation

`grep -n "doctor-readiness-only/phase-09" plans/261124-1026-harden-next-round/phase-03-layer-t6-workflow.md plans/261124-1026-harden-next-round/phase-05-layer-t7-work.md` prints one line per file.

## Done when

Both input lines are landed on main.
