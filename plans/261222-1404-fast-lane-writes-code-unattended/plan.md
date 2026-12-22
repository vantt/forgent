---
contract: plan-v1
title: "A fast-lane plan that writes code runs to land without the owner: its frame is approved at admission, propose answers for any crate, and a faulty reviewer seat fails over"
status: draft
blockedBy: []
base: e3df4454675e58d43c9ee0a464ef07ab3737e47b
source:
  - p-7qit2fi37z
  - p-xwdn7jbma3
  - p-huxlfxjbmv
  - p-b2of3fofdk
  - p-kijsxfuiy5
  - p-3garyquwvj
  - p-blfp65bwfp
keepOpen:
  - p-blfp65bwfp
footprint:
  - plans/261222-1404-fast-lane-writes-code-unattended/**
  - packages/supervision/contracts/plan-vocabulary.v1.json
  - packages/supervision/rust/src/fast_lane.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/fast_lane.rs
  - test/scripts/fixtures/fast-lane-plan/phase-01-fast-lane.md
  - domains/coding/rust/tests/fixtures/plan/fast-lane-plan/phase-01-fast-lane.md
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/run-supervisor/rust/tests/head_relay.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - apps/fgos/src/wiring/head_relay.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - domains/coding/workflows/deliver.yaml
  - domains/coding/task-specs/validate-plan.md
  - domains/coding/compiled.json
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/fgos-lead/SKILL.md
  - plugins/fgOS/skills/fgos-lead/SKILL.md
  - docs/platform/supervision/spec.md
  - docs/platform/human-gate/spec.md
  - changelog.d/261222-1404-fast-lane-frame-approved-at-admission.md
  - packages/workflow/rust/src/propose/validate.rs
  - packages/workflow/rust/src/propose/mod.rs
  - packages/workflow/rust/tests/propose.rs
  - packages/workflow/contracts/propose/propose.v1.json
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - apps/fgos/tests/workflow_verbs.rs
  - core/skills/fgos-cook/references/propose.md
  - .agents/skills/fgos-cook/references/propose.md
  - plugins/fgOS/skills/fgos-cook/references/propose.md
  - docs/platform/workflow/spec.md
  - changelog.d/261222-1405-propose-answers-for-any-crate.md
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/src/unit_run/provider_limit.rs
  - packages/execution/engine/src/settlement/evidence.rs
  - packages/execution/engine/src/settlement/pipeline.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/engine/tests/settlement.rs
  - packages/execution/rust/src/run_result/writer.rs
  - packages/execution/rust/tests/run_result.rs
  - packages/execution/contracts/run-result/writer.json
  - packages/execution/contracts/settlement/settle.json
  - packages/workflow/rust/tests/admission.rs
  - docs/platform/runner/spec.md
  - changelog.d/261222-1406-faulty-reviewer-seat-fails-over.md
created: 2026-12-22
---

# A fast-lane plan that writes code runs to land without the owner

Mode: standard. Bound row `p-7qit2fi37z` (umbrella, owner's choice of 2026-12-22: fix the cause in one plan).

## Outcome

A small row sent through `fgos supervisor fast-lane` that needs a code-writing worker reaches main with no owner answer
and no `fgos gate grant` run by the owner. The lead reads its case frame from the plan, `fgos workflow propose` answers
it whatever crate the slice touches, and one bad reviewer seat costs a seat launch instead of the plan.

## Current state (read 2026-12-22 at `e3df445467`)

| Cause | What the code and records show | Row |
|---|---|---|
| The approval stop | Two stops, both text. (a) `core/skills/fgos-lead/SKILL.md` Per wave step 2 tells every lead to ask the owner for the frame. (b) `domains/coding/workflows/deliver.yaml` names the `validateApprove` grant as evidence of `plan-validated`. No code asks for that grant in a case: `proposed_achievements` (`packages/workflow/rust/src/admission/port.rs`) reaches `plan-validated` on the validate verdict, and the guide's one `human-consent` rule is on `approved`. `fgos gate check` always answers `ask` for a backlog row (human-gate spec, section 4), so a lead that follows the text always parks. | p-7qit2fi37z |
| Propose is unreadable | The test scan searches for the crate name as plain text. For crate `fgos` it matches 760 files. That list is written about seven times (writes, expansion, question, two commands with `line` and `argv`). The stored proposal `plans/261220-1745-fast-p-ttkcd62qbb/proposal.json` is 286,680 bytes. The relay cuts stdout at 262,144 bytes (`forward_exec`, `packages/run-supervisor/rust/src/head_request.rs`), so the JSON does not parse: `host-output-unreadable`. Uncut, it would still pass the 60,000-byte reply cap. | p-xwdn7jbma3, p-huxlfxjbmv (one fault) |
| Invalid reviewer claim | `read_worker_artifacts` drops the schema errors, the writer prints a constant line, and `invalid-agent-result-claim` is not an ending that walks to the next candidate (`ended_without_report`, `unit_run/run.rs`). | p-b2of3fofdk |
| Failed credential refresh | The launch goes on with the old login (`renew_leased_login`, `assignment_runner/lease.rs`). The walk happens only when the receipt names a login stop; any other non-zero exit is `nonzero-process-exit` and never walks. The run records of 2026-12-19 are not on this machine, so which wording was missed is **not confirmed**. | p-kijsxfuiy5 |
| Validate loop | Fixed on 2026-12-20 by `df9d7b71d1`, after the live proof that showed it: the task spec now shows the exact claim form, and a test proves the form passes. | p-3garyquwvj |
| Findings and `plan-validated` | `projection.rs` already accepts a `findings` outcome for this milestone. The refusal seen on 2026-12-20 fits the evidence-form fault above; no test covers the findings case. | p-b2of3fofdk |

Prior art: `261213-0816-fast-lane-and-unblocking` built the lane and `261219-2354-fast-lane-hardening` fixed its door,
lock and caps. Neither touched the approval text, so the park stayed. `b4ccce0567` removed the 30-test refusal and sent
every found test down the expansion path, which is how the 760-file list reached the output.

## Acceptance criteria

1. [core] A fast-lane plan states its case frame: at most 12 dispatches, 3 of them writing. The numbers are data
   (`fastLane.frame` in `packages/supervision/contracts/plan-vocabulary.v1.json`), printed by the renderer. Proof: the
   golden-fixture test in `packages/supervision/rust/tests/fast_lane.rs`.
2. [core] A lead of a `lane: fast` plan opens its case inside that frame with no owner question, and
   `workflow start` above it, or without both counts, is refused `frame-over-fast-lane`. Proof: vectors of
   `packages/run-supervisor/contracts/head-request-refusals.v1.json` run by `packages/run-supervisor/rust/tests/head_relay.rs`.
3. [core] No text sends a fast-lane lead to the owner for the frame or for `validateApprove`. Check:
   `rg -n "validateApprove" domains/coding/workflows/deliver.yaml domains/coding/task-specs/validate-plan.md` shows the
   fast-lane exception on each, and the Fast lane section of `core/skills/fgos-lead/SKILL.md` states it.
4. [core] `fgos workflow propose` for a slice under `apps/fgos` answers whole through the lead socket. Proof: a test in
   `packages/workflow/rust/tests/propose.rs` (a wide scan is a count and its trees, and joins no write scope) and one
   wiring test in `apps/fgos/tests/workflow_verbs.rs` (a crate with 800 matching tests, read back by the forwarder's `read_answer`).
5. [core] A host answer longer than the relay reads is refused `reply-too-large`, never `host-output-unreadable`.
   Proof: `packages/run-supervisor/rust/tests/head_request.rs`.
6. [core] A read-only seat whose claim fails its schema, or that ends without a claim after its account's credential
   refresh failed, is followed by the next candidate in the same dispatch, and the record shows the step. Proof:
   `packages/execution/engine/tests/unit_run.rs`.
7. [core] A rejected claim stays in the run directory and the run result names its schema errors. Proof:
   `packages/execution/engine/tests/settlement.rs`.
8. [core] A validate run that ends `findings` with the evidence form complete reaches `plan-validated`. Proof:
   `packages/workflow/rust/tests/admission.rs`.
9. [core] On the combined tree, `fgos coding verify --base main` passes and `fgos release check --worktree <path>`
   reports `noNewRed`.
10. [core][live-proof: supervisor] One real small row that needs a code-writing worker goes through
    `fgos supervisor fast-lane` on the activated release and is measured against 45 minutes, 2 sessions, 3 commits and no
    supervisor wake. The numbers go in `p-blfp65bwfp`; a missed limit gets its own row.

## Non-goals

- Normal plans keep the owner's frame approval. Moving it before `ready` is row `p-kkvgkh4roi`.
- The human gate's rules do not change: merge consent on the real diff, split children, `gateBypass` and `riskPaths` stay.
- `frame.rs` sizing is unchanged: its 8 dispatches for one high slice is what it is calibrated to give.
- Binding past an account whose login is known expired before any launch is row `p-73gjgsa63q`.
- No change to which events the keeper raises or wakes on (the wake measure runs to 2026-12-23 03:25Z).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `fastLane.frame`: the case frame a fast-lane plan may use | `supervision` | data beside `maxFiles`; at: packages/supervision/rust/src/fast_lane.rs |
| Refusal `frame-over-fast-lane` on a fast lead's `workflow start` | `run-supervisor` | extends `workflow_start`; at: packages/run-supervisor/rust/src/head_relay.rs |
| A wide test scan is reported as a count and its trees | `workflow` | replaces the full list past the limit; at: packages/workflow/rust/src/propose/validate.rs |
| Two more endings that walk to the next candidate | `execution-core` | extends the existing seat walk; no new failover mechanism |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The fast lane carries its own frame approval](phase-01-frame-approved-at-admission.md) | - | packages/supervision/contracts/plan-vocabulary.v1.json, packages/supervision/rust/src/fast_lane.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/tests/fast_lane.rs, test/scripts/fixtures/fast-lane-plan/phase-01-fast-lane.md, domains/coding/rust/tests/fixtures/plan/fast-lane-plan/phase-01-fast-lane.md, packages/run-supervisor/rust/src/head_relay.rs, packages/run-supervisor/rust/tests/head_relay.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/contracts/head-request-refusals.v1.json, apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, domains/coding/workflows/deliver.yaml, domains/coding/task-specs/validate-plan.md, domains/coding/compiled.json, core/skills/fgos-lead/SKILL.md, .agents/skills/fgos-lead/SKILL.md, plugins/fgOS/skills/fgos-lead/SKILL.md, docs/platform/supervision/spec.md, docs/platform/human-gate/spec.md, changelog.d/261222-1404-fast-lane-frame-approved-at-admission.md | 1 | draft |
| 2 | [Propose answers for any crate](phase-02-propose-answers-for-any-crate.md) | - | packages/workflow/rust/src/propose/validate.rs, packages/workflow/rust/src/propose/mod.rs, packages/workflow/rust/tests/propose.rs, packages/workflow/contracts/propose/propose.v1.json, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, apps/fgos/tests/workflow_verbs.rs, core/skills/fgos-cook/references/propose.md, .agents/skills/fgos-cook/references/propose.md, plugins/fgOS/skills/fgos-cook/references/propose.md, docs/platform/workflow/spec.md, changelog.d/261222-1405-propose-answers-for-any-crate.md | 1 | draft |
| 3 | [A faulty reviewer seat fails over](phase-03-faulty-seat-fails-over.md) | - | packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/src/unit_run/provider_limit.rs, packages/execution/engine/src/settlement/evidence.rs, packages/execution/engine/src/settlement/pipeline.rs, packages/execution/engine/tests/unit_run.rs, packages/execution/engine/tests/settlement.rs, packages/execution/rust/src/run_result/writer.rs, packages/execution/rust/tests/run_result.rs, packages/execution/contracts/run-result/writer.json, packages/execution/contracts/settlement/settle.json, packages/workflow/rust/tests/admission.rs, docs/platform/runner/spec.md, changelog.d/261222-1406-faulty-reviewer-seat-fails-over.md | 1 | draft |
| 4 | [Integration and close](phase-04-integration-and-close.md) | 1, 2, 3 | plans/261222-1404-fast-lane-writes-code-unattended/reports/** | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| verify the combined tree | fgos coding verify --base main | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land fast-lane-writes-code-unattended/plan | lead |
| live proof after the release (criterion 10) | fgos supervisor fast-lane <row> | supervisor |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Who approves a fast-lane plan's case frame, and the `validateApprove` grant (trust boundary) | q-wwwuhluzns |

### Split
Three independent causes in three crates run in parallel, then one integration phase; each is one revert, so there is
no staged release.

## Owner questions

- q-wwwuhluzns: "Cho việc nhỏ gửi qua làn nhanh tự chạy tới land, không cần anh duyệt khung và cấp grant từng lần?"
  Answered by the owner on 2026-12-22: option A, admission to the fast lane approves the case frame (12 dispatches, 3
  writing) and removes the `validateApprove` grant, for `lane: fast` plans only.

- q-rjytyiwqyj: the case frames of this plan. Answered by the owner on 2026-12-22: option A, 12 dispatches and 4 writing per
  phase case, 10 dispatches and 6 writing for the integration case.

## Outstanding questions

None.

## Risks and rollback

| Risk | Level | Guard |
|---|---|---|
| A fast-lane plan runs work the owner did not look at first | medium | At most 6 named files, no guarded path, 12 runs; an independent review; merge consent still asks on a deletion or a high-risk path outside the plan's footprint |
| A wide scan hides a test the slice should update | medium | The affected tests run in the pre-land verification whatever propose lists |
| Failover hides a reviewer that always fails | low | Each attempt keeps its outcome and schema errors in the unit record |
| The credential wording is not the real cause | medium | Phase 3 keys on the recorded refresh failure, not on the wording; the live proof is the check |

Rollback: revert the plan's merge commit. No event-store, config or activation state is written by the change.
