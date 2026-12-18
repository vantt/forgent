---
contract: plan-v1
title: "A review answers with a finding table where only P0 and P1 block, and each red check of the closing gate says where it came from"
status: draft
priority: P2
blockedBy: []
footprint:
  - plans/261218-1502-review-findings-and-red-origin/**
  - packages/execution/rust/src/run_result/evidence.rs
  - packages/execution/rust/tests/run_result.rs
  - packages/workflow/rust/tests/admission.rs
  - packages/execution/engine/src/assignment/builder.rs
  - packages/execution/contracts/assignment/builder.json
  - packages/execution/contracts/assignment/prompt.json
  - domains/coding/task-specs/review-item.md
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/release.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - docs/platform/workflow/spec.md
  - docs/platform/run-supervisor/spec.md
  - core/instructions/ready-plan-runs-unattended.md
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - docs/decisions/index.md
  - changelog.d/261218-1502-review-findings-and-red-origin.md
  - packages/git/contracts/mutation-census.v1.json
source:
  - p-fitrhijwu5
created: 2026-12-18
---

# A review answers with a finding table, and a red check says where it came from

Mode: standard (two independent changes to existing doors, no new verb, persona or flag; two parallel phases and one
integration phase).

## Outcome

A reviewer of `review-item` hands back a finding table. Each row has an id, a severity from P0 to P3, a route (patch,
decision-needed, defer), one line of evidence and a disposition. Only an open P0 or P1 row makes the verdict
`findings`, which blocks the merge. A P2 or P3 row rides a `pass`, so a nit no longer blocks a merge. A review that ends
`blocked`, or that names no candidate diff and verify result, never yields a passing verdict receipt. The existing
evidence-shape check (RUL-WF-43) enforces all of this; no new checker is added.

`fgos release check --worktree` labels each red check with its origin: `introduced` (the branch caused it), `inherited`
(the branch point already had it), `environment` (the check could not run) or `incomplete` (no comparison could be
made). The report carries one `noNewRed` answer: true only when every check is green or inherited. A lead closes a plan
on `noNewRed`, so red that trunk already had no longer holds the plan. How the branch point is measured is owner
question q-qmfoj45uwe (phase 2 only).

## Facts this plan rests on

Read at `05de3075b9` (main = origin/main) on 2026-12-18. Refreshed on `f6e4ea1831` the same day: no footprint file
changed in between, and every line reference below still holds (`builder.rs:461`, `evidence.rs:77` `review_gaps`,
`run_result.rs:644`, `admission.rs:486`, `release.rs:951-1018`, `land.rs:1708`). The refresh changed only the phase
order, so the review half no longer waits on q-qmfoj45uwe (below).

| Fact | Evidence |
|---|---|
| `review-item` promises `verdict: APPROVED \| REJECT` in `result-1.json`, but no code reads that key. The verdict the runner acts on is the claim's `assessment.verdict` (`pass \| findings \| blocked \| inconclusive \| not-applicable`). | `domains/coding/task-specs/review-item.md` Output; `packages/execution/rust/src/run_result/reader.rs:39-70` (`project_legacy_status`); `packages/execution/rust/src/unit_history.rs:37-46` |
| Any `findings` verdict counts as failed, whatever the finding is, so a nit blocks the same way a defect does. | `reader.rs:53` (`Some("findings") => "failed"`); `packages/workflow/rust/src/admission/port.rs:201-233` (a verdict receipt's `passed` comes from the evaluation) |
| The prompt that assigns a review repeats the APPROVED/REJECT line; two contract fixtures record that prompt. | `packages/execution/engine/src/assignment/builder.rs:461`; `packages/execution/contracts/assignment/builder.json:476,566`; `packages/execution/contracts/assignment/prompt.json:145,199,1266` |
| RUL-WF-43 already refuses a review receipt that cites no candidate diff and verify result. One function holds the rule (`review_gaps`), with one owning test and one wiring test. | `packages/execution/rust/src/run_result/evidence.rs:68-100`; `packages/execution/rust/tests/run_result.rs:644` `a_review_claim_needs_a_diff_ref_and_a_verify_ref`; `packages/workflow/rust/tests/admission.rs:486` `a_review_or_validate_verdict_without_its_evidence_shape_is_no_receipt`; `docs/platform/workflow/spec.md:373` |
| A `blocked` review never produces a receipt: only an outcome that `outcome::is_verdict` accepts (pass or findings) produces any. No test owns that case yet. | `port.rs:380-397`; `packages/execution/rust/src/outcome/mod.rs` (`Outcome::class`) |
| The driver's disposition set `accepted / rejected / deferred` already exists. | `core/skills/_shared/coordination-driver.md:61` (driver-discipline rule) |
| `review-cites-diff-and-verify` is a MUST row of `coding/deliver` on guard `verify-receipt`, proven by the definition test. | `domains/coding/workflows/deliver.yaml:101`; `packages/workflow/rust/tests/definition.rs:1150` |
| **D-ADR0086 computes no baseline.** `release check --worktree` runs `release.checks` on the worktree's committed tip only. Its report per check is `{argv, exit, error?, log?, failing?}` plus `green`. `--base` of `fgos coding test` only selects files, and `release check` does not even set `FGOS_RELEASE_BASE`. D-ADR0086's own rollback line says it is "text plus a checker". Today the lead proves "trunk red" by hand. | `packages/session-host/rust/src/release.rs:949-1131` (`CheckResult`, `CheckReport`, `run_checks_in`); `docs/platform/run-supervisor/spec.md:411-412`; `domains/coding/pack.yaml:209-211` |
| `core/instructions/ready-plan-runs-unattended.md` says the closing gate "measures against the base it is given", which the code does not do. | that file, "Done means others can rely on it" (2) |
| `fgos-execution`, `fgos-execution-engine` and `fgos-session-host` set `autotests = false` and load test files as modules of one `all` target; `fgos-workflow` keeps one target per file. | each crate's `Cargo.toml`, `tests/all.rs` |
| The real `CheckPorts` adapter is in the run supervisor; the session-host test fixture implements it too. | `packages/run-supervisor/rust/src/head_request.rs`; `packages/session-host/rust/tests/release.rs:804-833` |

## Decisions this plan takes

- **D1. One verdict vocabulary.** The `APPROVED / REJECT` prose goes away; `review-item` states the real claim keys:
  `assessment.verdict` `pass` or `findings`, plus a `findings` array. No mapping layer is added.
- **D2. The finding table is a claim key that the existing shape check reads.** `findings: [{id, severity, route,
  evidence, disposition}]`, where `severity` is P0 to P3, `route` is `patch`, `decision-needed` or `defer`, and
  `disposition` is `open` (as the reviewer writes it) or one of the driver's `accepted / rejected / deferred`.
  `review_gaps` adds three gaps: a malformed row, `findings` with no open P0 or P1 row, and `pass` with an open P0 or P1
  row. An empty table on `pass` is complete. The rule extends RUL-WF-43; it adds no new checker, guard or receipt field.
- **D3. Blocking is the reviewer's verdict, kept consistent by the check.** The receipt's `passed` still comes from
  the outcome; nothing derives a second verdict from the table.
- **D4. Origin lives in the release check report, the one place red checks are named.** Each red check gains
  `origin`, and the report gains `noNewRed`. `green` keeps its meaning (every check exited 0), so `release run` and
  the reuse record are unchanged. `environment` means the check could not run on the tip (`exit` absent).
  `incomplete` means the branch point could not be measured. Telling `inherited` from `introduced` needs the same
  check's result at the branch point; how that result is obtained is q-qmfoj45uwe.
- **D5. A decision record**, minted in phase 3 with `fgos identity mint d-adr`, extends RUL-WF-43 (workflow spec);
  phase 2 states D4 under the same id in the run-supervisor spec's decision history. The sentence in
  `ready-plan-runs-unattended` is corrected to the mechanism by phase 2, not edited in meaning (D-ADR0086 stands).

## Acceptance criteria

1. [core] A review claim with a finding table passes the shape check when its verdict agrees with the table, and is
   named a gap when a row is malformed, when `findings` holds no open P0 or P1 row, or when `pass` holds one. Proof:
   `cargo test -p fgos-execution --test all run_result::a_review_claim`, more than 0 passed.
2. [core] At the case settle, a review whose table holds only P2 and P3 rows and whose verdict is `pass` yields a
   passing verdict receipt. A `blocked` review yields no receipt, and a review missing `evidenceRefs` yields a failed
   one. Proof: `cargo test -p fgos-workflow --test admission a_review_or_validate_verdict`, more than 0 passed. The
   `review-cites-diff-and-verify` guard still holds: `cargo test -p fgos-workflow --test definition`, more than 0
   passed.
3. [core] `review-item.md` and the assignment prompt name `assessment.verdict` and the finding table, and nothing in
   the coding pack or the execution contracts says `APPROVED | REJECT`. Proof: `rg -n "APPROVED \| REJECT"
   domains/coding packages/execution` prints nothing, and `cargo test -p fgos-execution-engine --test all assignment::` passes
   with more than 0 tests.
4. [core] Each red check of `release check --worktree` carries an `origin` from `introduced`, `inherited`,
   `environment` and `incomplete`, and the report carries `noNewRed`, true only when every check is green or
   inherited. Proof: `cargo test -p fgos-session-host --test all release::`, more than 0 passed, with one case per
   origin. The run-supervisor spec and `ready-plan-runs-unattended` (2) state D4 under the decision id phase 3
   minted, and the changelog fragment names it. Parked on q-qmfoj45uwe; under option C of that question this
   criterion (and the sentence correction) leaves the plan as named debt on row p-fitrhijwu5.
5. [core] The workflow spec (RUL-WF-43) states D1 to D3 and D5 under one minted decision id, and one `changelog.d/`
   fragment names the user-visible change. Proof: `fgos decision-index` leaves no diff; `fgos doc locate "review
   finding severity blocks merge"` returns the workflow spec.
6. [debt-ok] Over the next 10 closed plans, the closing reports are read for an inherited red that held a plan.
   Expected: none. The result is recorded beside this plan's closing report.

## Non-goals

- No new persona, verb, flag, guard, receipt field or verify run beyond what q-qmfoj45uwe allows (row notes, RUL104).
- No change to merge consent, to `release run`, or to the green-reuse record.
- No change to the validate-plan evidence shape (`gate-verdict`).
- No rewrite of history: `docs/platform/agent-coordination/verification/**`, runner architecture and decision files
  that quote APPROVED keep it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The finding table and its consistency with the verdict, checked in the review evidence shape | run-result | survivor: evidence_gaps (`review_gaps`); retired: the `APPROVED \| REJECT` vocabulary in domains/coding/task-specs/review-item.md and packages/execution/engine/src/assignment/builder.rs |
| The origin of a red check and the `noNewRed` answer of a checks-only run | run-supervisor | survivor: run_checks_in / CheckReport in packages/session-host/rust/src/release.rs; no new port beyond what q-qmfoj45uwe decides |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Review finding table](phase-01-review-finding-table.md) | - | packages/execution/rust/src/run_result/evidence.rs, packages/execution/rust/tests/run_result.rs, packages/workflow/rust/tests/admission.rs, packages/execution/engine/src/assignment/builder.rs, packages/execution/contracts/assignment/builder.json, packages/execution/contracts/assignment/prompt.json, domains/coding/task-specs/review-item.md | 1 | draft |
| 3 | [Integration of the review half, specs and decision](phase-03-integration.md) | 1 | docs/platform/workflow/spec.md, docs/decisions/index.md, changelog.d/261218-1502-review-findings-and-red-origin.md | 2 | draft |
| 2 | [Red check origin, its specs, and integration](phase-02-red-check-origin.md) | 3 | packages/session-host/rust/src/release.rs, packages/session-host/rust/tests/release.rs, packages/run-supervisor/rust/src/head_request.rs, docs/platform/run-supervisor/spec.md, core/instructions/ready-plan-runs-unattended.md, docs/decisions/index.md, changelog.d/261218-1502-review-findings-and-red-origin.md | 3 | draft |

Phase 1 and phase 3 do not wait on q-qmfoj45uwe: phase 3 integrates the review half only, mints the decision id and
is the first land point. Phase 2 waits on the answer (parked) and on phase 3 (it writes its D4 entry under the id
phase 3 minted, and appends to the same changelog fragment); it carries its own specs and runs the closing gate again
as the second land point. Under option C, phase 2 is withdrawn and the plan ends at the first land point. The generated files (`AGENTS.md`, `.fgos/instructions/effective/rules.json`,
`packages/git/contracts/mutation-census.v1.json`, the generated block of `docs/platform/workflow/spec.md`) are
rebuilt by `verify.regenerate` at land, never by hand.

### Overlap with other plans (refreshed on `f6e4ea1831`)

No file this plan writes by hand is written by `261218-1525`, `261218-1529`, `261218-1500` or the in-flight
`261218-1217-iron-law-refusal-from-facts` and `261218-1049-merge-consent-plan-footprint`. `261218-1525` covers
`packages/*/rust/**` and `packages/execution/engine/**` by glob, but none of its write-then-run sites is a file here.
`docs/decisions/index.md`, `packages/git/contracts/mutation-census.v1.json` and (phase 2) `AGENTS.md` and
`.fgos/instructions/effective/rules.json` are regenerated by every land's pre-land verification. This plan can run
and land at any time.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| mint the decision id | fgos identity mint d-adr | lead |
| closing gate on the plan's own change (each land point) | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch (after phase 3, and again after phase 2) | fgos land <plan slug>/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Phase 2 needs the branch point measured, beyond the row's "no new verify run" | q-qmfoj45uwe |

### Split
Two land points by owner wait: the review half (phase 1, then phase 3, which integrates it and writes its docs) runs
and lands now; the red-check half (phase 2, with its own docs) runs after q-qmfoj45uwe and lands at the second point.
The halves share no code file, so the split costs only the second closing gate.

## Owner questions

- q-qmfoj45uwe: Red-check origin needs the branch point measured: allow one rerun of only the red checks there? Blocks
  phase 2 only. Default at 2026-12-19 08:00 UTC: option A.

## Risks and rollback

| Risk | Level | Mitigation / proof point |
|---|---|---|
| Live reviewers (`/code-review`, a human at consent) keep writing `findings` for a nit, so their receipts now fail the shape check instead of blocking as a defect | medium | Same outcome as today (blocked) but with a gap that names the fix; the prompt and task spec change in the same phase. Validating checks the prompt fixture diff. |
| A rerun at the branch point doubles a red gate's time | medium | Only red checks rerun, and only under option A; the gate slot and `gate.waitSec` are unchanged. Validating reads `run_checks_in` for the slot scope. |
| A flaky check reads `inherited` by chance | low | Inherited requires the same failing test names at the base when names are read; otherwise `introduced`. |

Rollback: revert the plan branch's merge commit on main. No state outside the tree changes: no config key, event kind
or record format is added.
