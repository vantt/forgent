---
contract: plan-v1
title: "Heads, records and doctor: a release run yields the gate seat to a waiting lead check, attempt records say why they failed and what they re-ran, the rotation cost is measured, doctor gets faster, and every plan is readable by the supervisor"
status: running
lead: head:lead-forgent-261209-0854-heads-ece48
base: 8f918fca3baa90cbfd55ed9ff0f86765e52f9a9d
priority: P2
blockedBy: []
keepOpen:
  - p-eiwz6yypdg
  - p-u4gmg3dqfx
footprint:
  - plans/261209-0854-heads-records-and-doctor/**
  - packages/execution/rust/src/unit_record/mod.rs
  - packages/execution/rust/tests/core_loops.rs
  - packages/run-result/contracts/unit-summary.read.v3.json
  - packages/run-result/rust/src/projection/mod.rs
  - packages/run-result/rust/observe-kinds.json
  - packages/run-result/rust/tests/projection_records.rs
  - core/observe/definitions/council-attempts-by-outcome.query.json
  - core/observe/definitions/council-retry-share.query.json
  - docs/platform/observe/spec.md
  - docs/platform/session-host/spec.md
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - docs/platform/run-supervisor/spec.md
  - apps/fgos/src/wiring/doctor/**
  - src/setup/registrations.mjs
  - plans/260925-documentation-authority-unification/plan.md
  - plans/261008-1017-approve-on-every-answer-door/plan.md
  - plans/261008-1353-decision-question-template-and-cleanup/plan.md
  - plans/261014-1033-dispatch-operator-improvements/plan.md
  - plans/261014-1045-dispatch-write-boundary/plan.md
  - plans/261014-1051-dispatch-usage-limit/plan.md
  - plans/261015-2102-identity-resolver-rust-crate/plan.md
  - plans/261018-0914-git-component-fgos-git/plan.md
  - plans/261018-2240-cook-path-cleanup-and-run-fixes/plan.md
  - plans/261123-0815-head-status-line-ak-land/plan.md
  - plans/261028-2324-pattern-catalog-config-fixes/plan.md
  - plans/261029-0150-pattern-catalog-config-fixes-2/plan.md
  - plans/261029-1025-pattern-catalog-config-fixes-3/plan.md
  - plans/261029-1250-pattern-catalog-config-fixes-4/plan.md
  - plans/261029-1650-pattern-catalog-config-fixes-5/plan.md
  - plans/261030-0323-mailbox-v9-wake-on-mail/plan.md
  - plans/261101-2138-cook-front-door-propose/plan.md
  - plans/261104-1325-retire-documentation-cutover-lease/plan.md
  - plans/261106-1216-doctor-readiness-only/plan.md
  - plans/261113-0124-docos-retrospective-claim-units/plan.md
  - plans/261114-2051-rust-verb-migration-program/plan.md
  - plans/261122-1238-docos-decision-role-fields/plan.md
  - plans/backlog/p-lyyymkebsf-*.md
  - plans/backlog/p-i3wtdpfeyk-*.md
  - plans/backlog/p-eyasteoo6w-*.md
  - plans/backlog/p-dy7wrhz5vr-*.md
  - plans/backlog/p-pjg5arkr7q-*.md
  - plans/backlog/p-24dxhwq7zr-*.md
  - plans/backlog/p-lkbkcthzmi-*.md
  - plans/backlog/p-eiwz6yypdg-*.md
  - plans/backlog/p-u4gmg3dqfx-*.md
  - changelog.d/261209-0854-heads-records-doctor-records.md
  - changelog.d/261209-0854-heads-records-doctor-gate-seat.md
  - changelog.d/261209-0854-heads-records-doctor-doctor.md
  - changelog.d/261209-0854-heads-records-doctor-plans.md
  - plans/261020-1151-cook-p4-ak-cook-in-worker/plan.md
  - plans/261020-1250-debate-pattern-and-judge-role/plan.md
  - plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/plan.md
  - plans/261020-2014-cook-p5-fgos-cook-coordination-loop/plan.md
  - plans/261021-1513-rule-management-group-1a/plan.md
  - plans/261022-1100-identity-i1-i4-project-machine-session-directory/plan.md
  - plans/261023-1018-yaml-config-slice-b-config-crate/plan.md
  - plans/261023-1619-collaboration-degree-spec/plan.md
  - plans/261023-1649-yaml-config-slice-c-node-door-cutover/plan.md
  - plans/261023-1658-identity-i5-machine-signing-key-and-pins/plan.md
  - plans/261024-2124-mailbox-land-to-main/plan.md
  - plans/261027-1205-mailbox-v8-cross-machine-delivery/plan.md
  - packages/run-result/rust/src/unit_summary.rs
  - packages/run-result/rust/tests/unit_summary.rs
  - packages/execution/contracts/core-loops/records.v1.json
  - packages/execution/contracts/corpus/v3-solo-settled/unit-summary.json
  - packages/observe/rust/src/metrics_cli/discussions.rs
  - test/fixtures/observe/driving/units/unit-run-other.json
  - test/fixtures/observe/driving/units/unit-run-p1.json
  - test/fixtures/observe/driving/units/unit-run-p2-retry.json
  - test/fixtures/observe/driving/units/unit-run-p2.json
  - test/fixtures/observe/driving/units/unit-run-p3.json
  - packages/execution/rust/src/unit_history.rs
  - apps/fgos/src/wiring/unit_run_host/records.rs
  - apps/fgos/src/wiring/unit_run_host/tests/mod.rs
  - test/setup/checks.test.mjs
  - packages/event-store/rust/src/diagnostics.rs
  - packages/event-store/rust/src/walk.rs
  - packages/event-store/rust/tests/reader_review_regressions.rs
  - src/state/drift-status.mjs
source:
  - p-lyyymkebsf
  - p-i3wtdpfeyk
  - p-eyasteoo6w
  - p-dy7wrhz5vr
  - p-pjg5arkr7q
  - p-lkbkcthzmi
  - p-eiwz6yypdg
  - p-u4gmg3dqfx
created: 2026-12-09
---

# Heads, records and doctor

Eight backlog rows, each checked against main at `19e8d18477` before it was planned. The checks are in "Prior art":
one row is already fixed and shrinks to evidence, two are mostly fixed and shrink to a remainder; the rest keep a real
gap. Phases are independent where the files allow it; the two that share a hot file with another active plan run in
wave 2 and say so.

## Outcome

- Attempt records name why an attempt did not pass, mark an attempt that re-runs earlier work and name the attempt it
  re-runs, and carry the workflow and pattern of the unit they belong to; the two council measures filter to
  workflow-run attempts and answer with real counts. The unit record's `fgos.workflow` is no longer empty on every
  record (the projection reads keys the writer never writes).
- A release run waits behind a lead release check that is queued for the gate seat, so a lead check does not lose its
  30 minutes to a release run that arrived later; a caller refused still hears who holds the seat (already built).
- The token cost of one head rotation is measured once on real rotations and written in the session-host spec; the
  threshold is not touched.
- `fgos doctor --json` is re-timed on a release that holds every earlier doctor fix, and the largest remaining causes
  by seconds are fixed inside their existing rows, aiming at the 12 s goal; the measured figure goes to the owner if
  the goal is not reached.
- `fgos supervisor plans` lists no plan as unreadable except named, owner-owned leftovers.

## Acceptance criteria

1. [core] A test in `packages/execution/rust/tests/core_loops.rs` proves a unit summary built from a unit whose second
   attempt failed carries, on that attempt, the failure category and reason copied from the run result's
   classification, and that a passing attempt carries category `ok` and no failure reason (phase 1).
2. [core] The same test file proves an attempt that re-runs a predecessor carries the mark naming the predecessor run
   (`resume`, `reopen` or `retry`, only the ones the phase finds a real path for) and an attempt that does not carries
   neither field (phase 1).
3. [core] A test in `packages/run-result/rust/tests/projection_records.rs` proves a summary written with the
   writer's own workflow keys (`caseId`, `activity`) projects `fgos.workflow` on the unit record and on every
   attempt record, and proves `fgos.pattern`, the failure category and reason and the re-run mark reach the attempt
   record (phase 1).
4. [core] The same projection test file proves the two council definitions, run over a fixture store that holds
   workflow-run and plain attempts, return counts for the workflow-run attempts only (phase 1).
5. [debt-ok] `reports/rotation-cost.md` records the input tokens the successor spent on its first turns for at least
   two real rotations (or names what could not be read), and `docs/platform/session-host/spec.md` states the figure
   and the unchanged threshold in one settled-fact line (phase 2).
6. [debt-ok] A test in `packages/run-supervisor/rust/tests/head_request.rs` proves a release run that finds a lead
   release check waiting for the seat does not take the seat ahead of it, a marker left by a dead waiter older than
   the gate wait is ignored, and a rollback and a release check ignore the rule (phase 3).
7. [core] `reports/doctor-measure.md` holds three timed `fgos doctor --json` runs on a release that contains the
   group-3 journal-count and identity fixes, with per-row times and spawn counts, naming the top three remaining
   causes by seconds (phase 4).
8. [debt-ok] Each cause fixed in phase 4 has one owning test in its own row's test file and an after-time in
   `reports/doctor-final.md`; `fgos doctor --json` reaches 12 s, or the report states the measured figure for the
   owner to accept or defer (phase 4).
9. [core] `fgos supervisor plans` lists no plan as unreadable for a missing priority, malformed front matter or a
   non-list `source`; `node scripts/plan-contract-check.mjs --all` no longer reports an error on the plan whose phase
   status cell holds a sentence (phase 5).
10. [debt-ok] The plans that remain unreadable or failing because their bodies, not their front matter, break the
    contract (the platform program board and `261018-0914-git-component-fgos-git` if its status cannot be proven
    `done`; two drafts that miss sections or name unknown authority rows) are named in the closing report with a
    proposed disposition, and `p-u4gmg3dqfx` stays open (phases 5, 6).
11. [core] `npm test` and `cargo test --workspace` are green and `fgos release check --worktree <path>` passes on the
    integrated tree (phase 6).

## Non-goals

- Changing a rotation threshold (`sessionRotation.soft`, `.hard`, the per-persona values): the owner decides after
  phase 2's figure.
- A queue or priority system for the gate seat beyond one waiting marker and one per-caller rule (RUL104).
- Moving a Node doctor row to Rust in phase 4 unless the fix itself needs new logic; new logic is Rust, a spawn
  reduction in the existing row is not.
- Editing the body of an old plan to satisfy the check: phase 5 changes front matter and status values only.
- The two draft plans `261118-1117-external-ui-integration-multica` and `261124-1026-harden-next-round`: their gaps
  are body gaps; whether to finish or withdraw them is the owner's.
- Changing the 12 s doctor goal itself.
- Anything in `packages/supervision/rust/src/*` (owned by `261208-1813-no-waiting-on-people`).

## Prior art

Checked on main at `19e8d18477` and with `git log -S`.

- **p-i3wtdpfeyk: already fixed, no work.** `apps/fgos/src/routing.rs` now lists `wake-at`, `plan` and `phase` for
  `session stop` (line 735), maps them to `wakeAt`, `plan`, `phase` (line 1007), and the unit test
  `the_other_contract_verbs_map_their_words_and_flags` asserts the three flags reach the frame; the host side accepts
  them (`src/session-host/head-request.mjs:671`; tests `a session stop frame carries wakeAt, plan and phase to the
  stop door ...` and `a session stop with reason sleep carries wakeAt, plan and phase through to a stopped head` in
  `test/session-host/head-request.test.mjs`). Commits `d06b613b3a` and `ee455dd153`, both ancestors of main. The row
  closes with this evidence in phase 6.
- **p-oltzcvhioi: half built; the remainder is row p-lyyymkebsf.** `0b27413b57` made `gate-lane-busy` name the holder (`GateSeat`,
  `read_gate_holders`, `gate_busy_message` in `packages/run-supervisor/rust/src/head_request.rs`). The group-1
  closing report (`plans/261208-1153-land-gate-blockers-group1/reports/closing.md`) names the rest as debt:
  "a release run yielding to a waiting lead check is not built: needs a waiting marker and a per-caller rule in the
  shared seat code". Plan `261208-1033-full-gate-green-under-load` (now `done`, `2c9a355890`) listed the row in its source, recorded a
  queue in its phase 4 step 3 as "listed for the owner, not added", and its closing report marked the row `done` for
  the holder half only; the row's own "Done when" still asks that a release run not take the seat ahead of a queued
  lead check. This plan builds only the marker and the rule, The plan's source is the remainder row p-lyyymkebsf, opened on
  2026-12-09 by this planner, not the closed row. Reused: `take_gate`, the holder file, `lanes::take`. Missing: the waiting marker and the per-caller rule.
- **p-eyasteoo6w, p-dy7wrhz5vr, p-pjg5arkr7q: open, and one cause is a bug.** One writer builds each attempt object
  of the unit summary: the `project` closure in `build_unit_summary`
  (`packages/execution/rust/src/unit_record/mod.rs`); one reader projects it
  (`packages/run-result/rust/src/projection/mod.rs`, declaration `observe-kinds.json`, read contract
  `packages/run-result/contracts/unit-summary.read.v3.json`). The reader reads `summary.workflow.runId`, the writer
  writes `workflow.caseId` and `workflow.activity` through `workflow_link_of` (a real summary on this machine holds
  `{caseId, activity, reservationId}`), and the read contract says `runId, stepId, unitId`: the three disagree, so
  `fgos.workflow` is empty on every record. Reused, not invented: `fgos.run.category` and `fgos.run.reason` already
  exist on `fgos.run.settled` and come from `derive_outcome` (`packages/run-result/rust/src/lib.rs`, the one
  derivation writers and readers share; `fgos-execution` already depends on `fgos-run-result`); a resume already
  names its predecessor as `supersedesRunId` in the attempt envelope
  (`packages/execution/engine/src/assignment_runner/execute.rs:655`, from `predecessorRunId`), and `fallbackFrom`
  already marks a re-dispatch to another executor. Missing: those facts on the summary's attempt object and on the
  attempt record.
- **p-lkbkcthzmi: two of three parts already done.** The threshold is named in the session-host spec (section 8.3,
  `sessionRotation.soft` / `.hard`) and set in `core/config-standard/sessionRotation.yaml` (soft 0.4, secretary and
  supervisor 0.15, owner decision 2026-11-21). Every stop appends its measured `fraction`, `decision`, `reason` and
  `outcome` to `<lineage>/stop-trace.jsonl` (commit `2c10a76a48`, spec section 8 "Stop, any head"), so the log
  already records the reason and the context level. What remains is the one measurement of the token cost.
- **p-eiwz6yypdg: partly fixed, remainder re-planned.** Umbrella phase 1 (`afffec011d`) fixed the doctor memory
  blow-up (p-724nd5ouro) and its phase 14 measured and fixed nothing further. Group 3 landed the count-only journal
  read and the per-key `ssh-keygen` reuse but never re-timed
  (`plans/261208-1153-p2-small-faults-group3/reports/doctor-final.md`: "not re-measured"). Its baseline names the
  causes still open: `event-store-machine-id` (8.5 to 10.7 s), `delivered-not-on-trunk` (7.8 to 12.8 s, about 2 600
  `git` runs through `bwrap`, on a checkout that holds no `fgw/*` branch) and 962 real `ssh-keygen -Y verify` runs.
  Reused: `journal_counts`, the doctor rows' own `elapsedMs`.
- **p-u4gmg3dqfx: 79 of 89 already fixed.** Commit `186371db02` ("hold every plan status to the plan-v1
  vocabulary") migrated the odd statuses (`complete`, `completed`, `pending`). Today `fgos supervisor plans` lists 10
  unreadable plans: five with an empty `priority`, two with front matter that is not valid YAML, one whose `source`
  is not a list, and two `running` plans with no phase table (`261017-1313-fgos-platform-program-board`,
  `261018-0914-git-component-fgos-git`). `plan-contract-check --all` fails three plans, one of which
  (`261123-0815-head-status-line-ak-land`) is a phase status cell holding a sentence. Re-read at 14:40 the same
  day, `fgos resource-check --portfolio` (the same `read_plan`, served by the activated release) listed 12 other plans
  as unreadable (ten `plan-priority-unknown` on `done` or `withdrawn` plans, two `phase-table-missing` on `running`
  plans `261106-1216-doctor-readiness-only` and `261114-2051-rust-verb-migration-program`) and read the first ten.
  The source reader refuses an empty priority on any status (`packages/supervision/contracts/plan-vocabulary.v1.json`),
  so the activated release and the source disagree; phase 5 repairs the union, judged by the source reader.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| failure category and reason, re-run mark, workflow and pattern on the attempt object of the unit summary | run-result/unit-summary.read.v3 | additive optional fields, no version change (the contract already allows additive fields); survivor: run-result/unit-summary.read.v3; retired: none |
| the same facts as attrs of `fgos.run.attempt` | observe | `at: packages/run-result/rust/observe-kinds.json`; reuses `fgos.run.category`, `fgos.run.reason`, `fgos.workflow`, `fgos.pattern` already declared; one new attr pair for the re-run mark |
| the unit summary writer copies the new facts | run-result | `at: packages/execution/rust/src/unit_record/mod.rs`; the writer already lives there, nothing moves |
| the waiting marker and the per-caller rule of the gate seat | run-supervisor | `at: packages/run-supervisor/rust/src/head_request.rs`; extends `take_gate` and the holder file, no new module |
| the rotation cost figure | session-host | a settled-fact line in the component spec; no code |
| doctor row fixes | packaging-distribution | `at: apps/fgos/src/wiring/doctor/event_store.rs`; each fix stays inside its existing row |
| plan front matter repairs | supervision | data only; the portfolio reader stays as it is |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Attempt records: failure reason, re-run mark, workflow and pattern](phase-01-attempt-records.md) | - | packages/execution/rust/src/unit_record/mod.rs, packages/execution/rust/tests/core_loops.rs, packages/run-result/contracts/unit-summary.read.v3.json, packages/run-result/rust/src/projection/mod.rs, packages/run-result/rust/observe-kinds.json, packages/run-result/rust/tests/projection_records.rs, core/observe/definitions/council-attempts-by-outcome.query.json, core/observe/definitions/council-retry-share.query.json, docs/platform/observe/spec.md, changelog.d/261209-0854-heads-records-doctor-records.md, `packages/run-result/rust/src/unit_summary.rs`, `packages/run-result/rust/tests/unit_summary.rs`, `packages/execution/contracts/core-loops/records.v1.json`, `packages/execution/contracts/corpus/v3-solo-settled/unit-summary.json`, `packages/observe/rust/src/metrics_cli/discussions.rs`, `test/fixtures/observe/driving/units/unit-run-other.json`, `test/fixtures/observe/driving/units/unit-run-p1.json`, `test/fixtures/observe/driving/units/unit-run-p2-retry.json`, `test/fixtures/observe/driving/units/unit-run-p2.json`, `test/fixtures/observe/driving/units/unit-run-p3.json`, `packages/execution/rust/src/unit_history.rs`, `apps/fgos/src/wiring/unit_run_host/records.rs`, `apps/fgos/src/wiring/unit_run_host/tests/mod.rs` | 1 | done |
| 2 | [Measure the token cost of one rotation](phase-02-rotation-cost.md) | - | plans/261209-0854-heads-records-and-doctor/reports/rotation-cost.md, docs/platform/session-host/spec.md | 1 | done |
| 3 | [A release run yields the gate seat to a waiting lead check](phase-03-gate-seat-yields.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, docs/platform/run-supervisor/spec.md, changelog.d/261209-0854-heads-records-doctor-gate-seat.md | 2 | done |
| 4 | [Doctor: re-time, then fix the largest remaining causes](phase-04-doctor-time.md) | - | apps/fgos/src/wiring/doctor/**, src/setup/registrations.mjs, plans/261209-0854-heads-records-and-doctor/reports/doctor-measure.md, plans/261209-0854-heads-records-and-doctor/reports/doctor-final.md, changelog.d/261209-0854-heads-records-doctor-doctor.md, `test/setup/checks.test.mjs`, `packages/event-store/rust/src/diagnostics.rs`, `packages/event-store/rust/src/walk.rs`, `packages/event-store/rust/tests/reader_review_regressions.rs`, `src/state/drift-status.mjs` | 2 | running |
| 5 | [Every plan is readable by the supervisor](phase-05-plans-readable.md) | - | plans/260925-documentation-authority-unification/plan.md, plans/261008-1017-approve-on-every-answer-door/plan.md, plans/261008-1353-decision-question-template-and-cleanup/plan.md, plans/261014-1033-dispatch-operator-improvements/plan.md, plans/261014-1045-dispatch-write-boundary/plan.md, plans/261014-1051-dispatch-usage-limit/plan.md, plans/261015-2102-identity-resolver-rust-crate/plan.md, plans/261018-0914-git-component-fgos-git/plan.md, plans/261018-2240-cook-path-cleanup-and-run-fixes/plan.md, plans/261123-0815-head-status-line-ak-land/plan.md, plans/261028-2324-pattern-catalog-config-fixes/plan.md, plans/261029-0150-pattern-catalog-config-fixes-2/plan.md, plans/261029-1025-pattern-catalog-config-fixes-3/plan.md, plans/261029-1250-pattern-catalog-config-fixes-4/plan.md, plans/261029-1650-pattern-catalog-config-fixes-5/plan.md, plans/261030-0323-mailbox-v9-wake-on-mail/plan.md, plans/261101-2138-cook-front-door-propose/plan.md, plans/261104-1325-retire-documentation-cutover-lease/plan.md, plans/261106-1216-doctor-readiness-only/plan.md, plans/261113-0124-docos-retrospective-claim-units/plan.md, plans/261114-2051-rust-verb-migration-program/plan.md, plans/261122-1238-docos-decision-role-fields/plan.md, changelog.d/261209-0854-heads-records-doctor-plans.md, `plans/261020-1151-cook-p4-ak-cook-in-worker/plan.md`, `plans/261020-1250-debate-pattern-and-judge-role/plan.md`, `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/plan.md`, `plans/261020-2014-cook-p5-fgos-cook-coordination-loop/plan.md`, `plans/261021-1513-rule-management-group-1a/plan.md`, `plans/261022-1100-identity-i1-i4-project-machine-session-directory/plan.md`, `plans/261023-1018-yaml-config-slice-b-config-crate/plan.md`, `plans/261023-1619-collaboration-degree-spec/plan.md`, `plans/261023-1649-yaml-config-slice-c-node-door-cutover/plan.md`, `plans/261023-1658-identity-i5-machine-signing-key-and-pins/plan.md`, `plans/261024-2124-mailbox-land-to-main/plan.md`, `plans/261027-1205-mailbox-v8-cross-machine-delivery/plan.md` | 1 | done |
| 6 | [Integrate, full gate, close the rows](phase-06-integrate-and-close.md) | 1, 2, 3, 4, 5 | plans/261209-0854-heads-records-and-doctor/reports/closing.md, plans/backlog/p-lyyymkebsf-*.md, plans/backlog/p-i3wtdpfeyk-*.md, plans/backlog/p-eyasteoo6w-*.md, plans/backlog/p-dy7wrhz5vr-*.md, plans/backlog/p-pjg5arkr7q-*.md, plans/backlog/p-24dxhwq7zr-*.md, plans/backlog/p-lkbkcthzmi-*.md, plans/backlog/p-eiwz6yypdg-*.md, plans/backlog/p-u4gmg3dqfx-*.md | 3 | draft |

Order against the other active plans (front matter read on 2026-12-09):

- Phases 1, 2 and 5 touch no file another active plan owns, except one section of
  `docs/platform/session-host/spec.md` (phase 2), which `261208-1813-no-waiting-on-people` also listed; that plan is
  `done`, so nothing is left to meet.
- Phase 3 shares `packages/run-supervisor/rust/src/head_request.rs` and its test with the ready
  `261207-1719-speed-stability-umbrella` (its remaining phases are rc, gate and close; no code left).
  `261208-1033-full-gate-green-under-load` and `261208-1813-no-waiting-on-people` are `done` and on main, so phase 3
  starts from main. It stays in wave 2 so it rebases on anything another plan lands in that file first. `blockedBy` is not used: it would hold phases 1, 2 and 5 for a shared file, and the contract says
  `blockedBy` is for a real ordering, never a workaround for a shared file.
- Phase 4 shares `apps/fgos/src/wiring/doctor/**` with the umbrella. The umbrella's doctor phases 1 and 14 are
  `done` and landed in `afffec011d`, so the M0 memory fix (p-724nd5ouro) is in main and the dependency is met in
  code; the umbrella itself stays `ready` only for its rc, gate and close phases, so naming it in `blockedBy` would
  wait on a release step this plan does not need. Phase 4 is in wave 2 because it must time `fgos doctor` on a release
  that already contains the earlier fixes; its first step checks that the activated release is newer than group 3's
  landing and stops with a named wait if it is not.
- Phase 6's row file p-eiwz6yypdg is cited by `261207-1719-speed-stability-umbrella`. Phase 6 asks the supervisor to
  settle it (Host steps) and does not edit that plan.
- Phase 3 also shares `head_request.rs` and its test with the running `261209-0854-land-and-disk-reliability`, whose
  phase 4 (checkout sweep) edits that file only if its reproduction puts the cause in the reaper. Different functions
  (the sweep, not the seat); met at land by rebase.
- `261208-1813-release-land-no-false-fail` and `261208-1813-confinement-live-after-rc` share no path with this plan.

Reading check for this planner's machine (no fgOS referee was used): wave 1 holds phases 1, 2, 5 with disjoint
footprints; wave 2 holds 3 and 4 with disjoint footprints; wave 3 holds 6 after all of them. Run
`fgos resource-check --portfolio --plan plans/261209-0854-heads-records-and-doctor` before `ready`.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| ask for an idle machine for the full gate | fgos supervisor raise --kind coordination-help --ref plan:261209-0854-heads-records-and-doctor --reason "idle machine needed for one full gate, no other release check or run" | lead |
| full gate on the integrated tree, on an idle machine | fgos release check --worktree <integration worktree> | lead |
| ask for three timed doctor runs on the activated release from the main checkout, under `MemoryMax=4G` with one `strace` count (phase 4; the method of group 3's baseline) | fgos supervisor raise --kind coordination-help --ref plan:261209-0854-heads-records-and-doctor --reason "three timed runs of fgos doctor --json on the activated release, main checkout, MemoryMax=4G, one strace -f -c run; output to reports/doctor-measure.md inputs" | lead |
| ask for the settled-run usage of real rotations (phase 2) | fgos supervisor raise --kind coordination-help --ref plan:261209-0854-heads-records-and-doctor --reason "fgos metrics query --kind fgos.run.settled --json for the head attempts of the last two rotations" | lead |
| ask the supervisor to settle the claim of plan 261207-1719 on p-eiwz6yypdg | fgos supervisor raise --kind coordination-help --ref plan:261209-0854-heads-records-and-doctor --reason "plan 261207-1719 cites p-eiwz6yypdg, which this plan keeps open or closes; settle its closing land" | lead |
| land the integrated branch once, at the close checkpoint | fgos land | lead |

Checked on 2026-12-09 against `packages/session-host/contracts/head-permissions.v1.json` (`fgos can-i` answers only
for the asking head's own persona): the lead row allows `supervisor raise --kind coordination-help`, `release check`
and `land`. No persona holds `doctor` or `metrics query`, so a lead asking for them directly would answer `ask` and file
an owner question; both go through a coordination-help raise instead, as plan 261208-1153 group 3 did for its doctor
baseline.

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Five independent phases in two waves with an integration phase last: the rows share no door (record contract, gate
seat, doctor, plan data, one measurement), so splitting by file gives the most parallel work; no staged release is
needed because each change is additive or reversible by `git revert` of its commit.

## Owner questions

None asked. Decisions taken and recorded here: the plan reader stays strict and the data is repaired (phase 5, one
path, L10); the failure reason reuses the existing run outcome vocabulary (phase 1). Open for the owner, not blocking:
whether the gate-seat rule (phase 3, a mechanism the running plan deliberately did not add) is wanted (RUL104); what
to do with the program board and the two drafts that stay unreadable or failing.

## Risks and rollback

- Phase 1 changes a stored read contract: fields are additive and optional, a reader that does not know them ignores
  them, and a summary written before the change projects as before. Rollback: revert the phase commit; summaries
  already written keep the extra fields, which the old projection ignores.
- Phase 3 can make a release run wait longer than today. Bounded by the existing `release.gate.waitSec`; a marker
  older than that wait is ignored. Rollback: revert; the holder file stays as it is.
- Phase 4 changes doctor rows; a wrong cache or batch could hide a real failure. Each fix keeps its row's failing
  case in the row's own test. Rollback: revert the phase commit.
- Phase 5 edits old plan files: only front matter and status cells, taken from each plan's own text or git history,
  never guessed. Revert restores them.
- One revert path for the whole plan: `git revert` of the integration branch's commits in reverse order. No step
  writes state outside the worktree; the doctor and rotation measurements only read.
