# Re-plan 2026-12-16: workflow chaining against the post-HNR tree

Planner re-plan of `261205-1429-workflow-chaining-by-declared-artifacts`. The old plan was written on `ae5e7dea6e`
(2026-12-05) and targeted the Node payload. The new plan is written on `a28dd8a668`, the tip of `plan/hnr-lp2`. That
commit contains HNR land point 1 (already on `origin/main`, ancestor checked) and land point 2 (5f-rest, 5l-5r).
`git log a28dd8a668..plan/hnr-lp2` was empty when I finished, so no later LP2 commit changes this classification.
Recheck it when the plan goes for `ready`. DB1-DB8 are not reopened.

"LP1" means the commit is on `origin/main`. "LP2" means it is only on `plan/hnr-lp2`.

## 1. Classification of the old outcome and acceptance criteria

| Old element | Verdict | Evidence |
|---|---|---|
| AC1 / phase 3: six short coding workflows, `feature.yaml`/`bugfix.yaml` gone | **Still needed**, Rust/data paths | Both files still exist, and so does `defaultWorkflow: feature`. The Rust kernel `packages/workflow/rust/src/definition/` validates them (HNR 3c; close report `harden-next-round/reports/phase-03k-close.md`). The live reader is `propose` (`DEFAULT_GUIDE = "coding/feature"` in `packages/workflow/rust/src/propose/mod.rs:27`, `apps/fgos/src/wiring/workflow.rs:588-614`) together with the `fgos-cook` skill. The old "keep feature.yaml until cut 2" constraint is gone: nothing walks the lifecycle part any more (`definition/steps.rs` header; Work step machine deleted in `c59e306753`, 5m, LP2). |
| Phase 1: definition head keys `input`/`output`/`runner`, `workType` variant | **Still needed**, now Rust | The Node `definition.mjs`/`guide-schema.mjs` were deleted in `bebe5a70f5` (5n, LP2). The new target is `definition/validate.rs` and `guide.rs`, with the proof in `packages/workflow/rust/tests/definition.rs`. No `input`/`output`/`runner` key exists today (rg). |
| AC2 / phase 5: `workflowFor` route table | **Still needed**, but its reader-move step is **obsolete** | `workflowFor: {}` still exists. Its old readers were deleted: `resolveWorkflow` with `src/state/domain-registry.mjs` (`bebe5a70f5`, 5n, LP2), `work-dispatch.mjs` l.516 (`c59e306753`, 5m, LP2), and `test/state/workflow-multiplicity.test.mjs` with them. No Rust code reads the table, so the new reader is the workflow kernel. |
| Phase 6 / AC4: seam in the projection and the ceiling | **Still needed**, Rust; **no longer parked** | The projection is `packages/workflow/rust/src/records.rs` (`0c485b93e0`, 3e, LP1). The keeper reads it in process (`apps/fgos/src/wiring/supervision.rs:4101`). Set A is `done`: `Item` has `work_type`, artifacts with statuses, and `ceiling`; the stage clamps at the ceiling (`work-item/rust/src/model/stage.rs` `Derived.clamped`). Layering: `workflow` is T6 and `work-item` is T8, so the selector takes plain item facts that the host wiring passes in. `Record` and `WorkflowCases` are `deny_unknown_fields`, so "stopped at ceiling" is shown on the item display and not on a record. |
| AC3 / phase 7: cut 1 hand-offs | **Still needed**, but the target moved | The keeper `discussions` source is now `sources::Discussions` in `packages/supervision/rust/src/sources.rs:115-163` (since `7ad8424d5a`, 2026-11-30). `discussion_source.rs` is now the `fgos.discussion.status` observe source and the `settled()` reader used by standing-orders, so it **stays**. The old AC3 grep for `discussion_source` would now fail on correct code, so it is rewritten. `admit_ready`'s lead start is at `wake.rs:669`. `src/session-host/head-start.mjs` is gone (HNR). |
| AC5 / phase 8: delete `loop.mjs` + `bin/fgos-runner.mjs` | **Done by HNR** | `6943966d04` (5d, LP1; `phase-05d-runner-engine-and-take-pick.md`) |
| AC5: delete `fanout-batch.mjs` (old phase 4) and the `fgos-fanout` skill | **Done by HNR**, so phase 4 is **obsolete** | `6943966d04` (5d, LP1) deleted both |
| AC5: delete `operation-choice.mjs` and the Work branches of `fgos step` / `fgos discover` (`src/verbs/state/step.mjs`, `src/intake/discovery.mjs`) | **Done by HNR** | `471aa547aa` (5g, LP1) |
| AC5: delete the four pools | **Done by HNR** | retro/cleanup in `0cc9002e66` (5h, LP1); discover/plan in `0ba83e898c` (the sweep after 5g/5h, LP1) |
| AC5: delete `work-dispatch.mjs` (and `anti-loop.mjs`) | **Done by HNR** | `c59e306753` (5m, LP2) |
| AC5: delete the `work-driver` row | **Mostly done** before this plan existed | `a6b3605d22` (2026-12-01, LP1) merged the row into `runner` as an alias. What remains: the alias, plus `runner.owns` lines that still name the deleted engine. This is now phase 7. |
| AC5: harvest report before deleting (DB8) | **Still needed, as a report from history** | D-ADR0093 (`docs/platform/work-state/spec.md:1315`, owner default (a), 2026-12-15) deleted Work with "port none" and absorbed this plan's deletions. HNR's inventory (`reports/phase-00-inventory-t7-work-state.md` Q2) says the harvest "can read git history after deletion". It was never written. See owner question 1. |
| AC6: `npm test` + `cargo test --workspace` green | **Reworded** | Replaced by the D-ADR0086 closing gate (`fgos release check --worktree`, no new red against the branch point). |
| AC7 / phase 9: `step-fsm.mjs` with the frozen store (cut 3) | **Done by HNR**, so phase 9 is **obsolete** | `c59e306753` (5m, LP2) deleted `step-fsm.mjs`, `store.mjs`, `work.mjs` and `handoff.mjs`. `src/evolve/iron-law.mjs` was deleted in `29b49ae11f` (LP1). |
| Footprint `src/**`, `bin/**`, `test/state/**`, `test/runner/**` | **Obsolete** | `src/` keeps only `native/`, `util/` and `identity/`. `bin/` is gone (`84d165f7ae`, 5p, LP2). |
| Phase 10 docs | **Still needed** | Retargeted: §10.2 of the workflow spec, the supervision spec, DB8 and the D-ADR0093 citation, plus the runner row. |

## 2. What shrank

- Phases went from 11 to 8. Old phases 4 (fan-out), 8 (cut 2) and 9 (cut 3) were dropped. The leftover pieces of
  old phase 8 that HNR did not do moved elsewhere: deleting `feature.yaml`/`bugfix.yaml` and changing
  `defaultWorkflow` went to phase 3; the `work-driver` alias went to phase 7.
- No phase is parked: set A is done.
- Footprint went from about 45 globs, many in Node, to 37 real paths, all Rust, YAML, skills or docs. There is no Node
  code left to touch. The only Node scripts used are `scripts/build-domain-registry.mjs` and `scripts/plan-contract-check.mjs`.
- About 9.5k lines of deletions and test retirements in old cut 2 and cut 3 are now someone else's finished work.

## 3. Remaining real scope and size

| Phase | Work | Size (agent sessions) |
|---|---|---|
| 1 | Three optional head keys and a decision/purpose variant in the Rust kernel; vectors replay unchanged | 0.5 |
| 2 | Harvest report from git history (read-only) | 0.5 |
| 3 | Six YAML workflows; delete feature/bugfix; move `propose`'s default guide, the manifest text and skill citations; update the Rust catalog tests | 1 |
| 4 | Fill `workflowFor`; add a route-table reader and validator beside the catalog | 0.5 |
| 5 | Pure selector with the ceiling check in `records.rs`; wire `fgos workflow records` with item facts; "stopped at ceiling" on the item display | 1 |
| 6 | Cut 1: keeper reads seam records; delete `sources::Discussions`, its config name and the `admit_ready` lead start; move the proofs | 1 |
| 7 | Specs, decision history, runner row, reading map | 0.5 |
| 8 | Integration gate and closing report | 0.25 |
| **Total** | | **about 5 sessions** (critical path 1 → 3 → 4 → 5 → 6 → 7 → 8; phase 2 runs beside phase 1) |

## 4. Decided by the planner (reported, not asked)

- **Layering of the seam.** The selector stays in the workflow crate, as a pure function over plain item facts. The host
  wiring reads those facts through the work-item door. Reason: T6 must not import T8 (design principle 2), and DB3
  still holds because the engine decides.
- **The fast-lane lead start stays.** `fgos supervisor fast-lane` admits and starts in one owner-invoked call. That
  door was added after DB6 by `261213-0816` (done). DB6 names only the keeper's hand-off and `admit_ready`. Moving the
  fast lane onto the seam would turn its synchronous answer into a start on the next tick.
- **No transitional hold.** Phase 5 gives the keeper no items, so the keeper's behaviour does not change. Phase 6
  switches the keeper and deletes the old hand-offs in one commit (DB6: no shim).
- **`discussion_source.rs` stays.** It is not the keeper source any more.

## 5. Collisions with other open plans

| Plan | Status | Shared paths | Advice |
|---|---|---|---|
| `261205-2218-work-pull-one-order-for-preparation-and-admission` (set C) | `ready`, `blockedBy` this plan | `packages/supervision/rust/src/wake.rs`, `sources.rs` (its `**`), `apps/fgos/src/wiring/supervision.rs`, `core/skills/fgos-supervisor/**`, `docs/platform/supervision/spec.md`, `changelog.d/*` | Its phase 6 (preparation pull) uses this plan's phase 6 (keeper starts heads from `workflow-cases` item records), so set C phase 6 runs after this plan's phase 6. Set C's phase 7 (retire the Node order modules) targets files HNR already deleted (D-ADR0093), so set C needs the same re-plan; its footprint still lists `src/state/*.mjs` and `src/intake/*.mjs`. Some of its admission work seems to have already landed (`73430a3daa`, `3ad8597c6f`). The secretary should order a set C re-plan. |
| `261215-1236-coding-pack-and-authority` | `draft`, blocked by HNR and `261215-1220` | `apps/fgos/src/wiring/supervision.rs` (fast-lane model load, its phase 7), `apps/fgos/tests/supervision_verbs.rs`, `domains/coding/skills/**` (phase 9 doctrine rewrite), `components.yaml` (other rows: `component-authority`, `coding-pack`, `test-tooling`), `docs/platform/supervision/spec.md`, `docs/reading-map.md` | The functions and rows differ. My phase 3 changes only the `coding/feature` id in the skills. If coding-pack lands first, `fgos authority check` becomes `fgos coding authority check`, and phase 7's verify argv must follow. It also adds `domains/coding/pack.yaml` and `domains/coding/rust/`, which do not overlap with `workflows/` or `registry.yaml`. Whichever plan lands second rebases. |
| `261215-1220-land-trunk-transaction-only` | `draft` | `wake.rs` (mechanical rebase only, per its plan) and supervision `lib.rs` (moves `land.rs` out) | Rebase only. |
| `261124-1026-harden-next-round` (LP2) | landing | The whole tree | This plan is `blockedBy` HNR. The final base is main after LP2 lands. |

## 6. Owner question (five-part form)

**Answered: the owner chose A, 2026-12-16 (in chat).** There is no `q-` id: the installed host refuses
`fgos questions answer` when an agent CLI is in the caller's process tree, and an asked-but-unanswered question would
stay open in the store. The harvest is written: `reports/harvest-work-layer.md`, with 51 rows (29 present, 7 carry,
3 carry + idea, 1 idea, 11 dropped).

**Q1. How should the DB8 harvest work now that Work is already deleted?**

- **What is happening:** DB8 (your ask in round 3: "extract logic và chuyển qua hệ mới những gì hay và tinh túy")
  required a harvest before cut 2. D-ADR0093 (answered by its default on 2026-12-15) deleted the whole Work engine
  with "port none", and no harvest was written.
- **Cause:** HNR took over the deletion so it would not wait on this plan's design work. The harvest now has to be
  read from git history.
- **Options:**
  - **A (recommended).** Write the harvest from history. Every behaviour gets a disposition. Behaviours that fit as
    data in the six new workflows (a `must` row naming an existing check, an activity, a decision) are added there in
    phase 3. Anything that would need new code becomes an owner idea in the closing report. Cost: half a session;
    adds no code.
  - **B.** Treat DB8 as satisfied by D-ADR0093, write no harvest, and drop AC5. Cost: nothing now, but the review
    evidence checks, the RUL45 discovered-work channel and the cleanup TTL gate are never looked at again.
  - **C.** Harvest and also port the worthwhile behaviours as code into the Rust engine. Cost: 2-4 more sessions,
    and it goes against D-ADR0093 and RUL104.
- **Recommendation:** A.
- **Scope of the answer:** phase 2, AC5 and phase 3's "carried" rows only. **Default if there is no answer:** A,
  applied when phase 2 starts. Nothing else waits on this question.

## 7. Notes

- `node scripts/plan-contract-check.mjs --plan …` answers `ok`. Running it staged the addon, which ran one dev
  cargo build in this worktree (about 1 minute; 38 GB free afterwards). I ran no other builds or test suites.
- `fgos resource-check --plan` must be re-run on the final base before `ready` (it is a host step).
