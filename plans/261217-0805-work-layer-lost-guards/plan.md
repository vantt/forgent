---
contract: plan-v1
title: "Bring back three Work-layer guards the Node runner had: discovered work, receipt evidence shape, plan digest pin"
status: done
priority: P2
blockedBy: []
footprint:
  - plans/261217-0805-work-layer-lost-guards/**
  - packages/execution/rust/src/run_result/**
  - packages/execution/rust/src/declared_stamp.rs
  - packages/execution/rust/src/record_facts.rs
  - packages/execution/rust/tests/run_result.rs
  - packages/execution/engine/src/settlement/**
  - packages/execution/engine/src/steps/**
  - packages/execution/engine/src/assignment/brief.rs
  - packages/execution/contracts/assignment/brief.json
  - packages/execution/contracts/assignment/prompt.json
  - packages/execution/engine/tests/**
  - packages/workflow/rust/src/admission/port.rs
  - packages/workflow/rust/src/digests.rs
  - packages/workflow/rust/src/projection.rs
  - packages/workflow/rust/src/inherit.rs
  - packages/workflow/rust/tests/admission.rs
  - apps/fgos/src/wiring/discovered_work.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/attempt_step.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/main.rs
  - packages/supervision/rust/src/plan_guard.rs
  - apps/fgos/tests/backlog_add.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_door_schema.rs
  - test/cli/fgos-workflow-propose.test.mjs
  - packages/component-authority/model/contracts.yaml
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/architecture-map.md
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
  - docs/platform/workflow/spec.md
  - changelog.d/261217-0913-work-layer-lost-guards.md
source:
  - plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/harvest-work-layer.md
  - p-xz3rns7o52
  - p-4wdkqwlaxu
keepOpen:
  - p-xz3rns7o52
created: 2026-12-17
---

# Bring back three Work-layer guards the Node runner had

The owner approved building the three ideas of the workflow-chaining harvest on 2026-12-17
(`plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/harvest-work-layer.md`, "Ideas for the owner",
rows 12, 20, 21, 22). Each one is a behaviour the deleted Node code had and that has no Rust successor:

- Prior art, discovered work: `src/runner/loop.mjs` `parseDiscoveredBlocks`, `captureDiscoveredWork`,
  `DISCOVERY_CAP = 20`, `sanitizeTitleForLog` (deleted in `6943966d04`); decision ADR0013; spec rule RUL45.
- Prior art, evidence shape: `src/runner/operation-choice.mjs` `hasValidReviewEvidenceRefs`,
  `hasSubstantiveRealityGate`, `hasSubstantiveFeasibilityMatrix`, `extractMediumPlusRisks`, `isConcreteCitation`
  (deleted in `471aa547aa`, pinned by `test/runner/operation-choice.test.mjs`).
- Prior art, plan pin: `operation-choice.mjs` lines 103-127 pinned a validate-plan verdict to the `plan.md` digest.

What exists today and is reused: the settle step's side channel for worker frictions
(`packages/execution/engine/src/steps/settle_attempt.rs` `record_claim_frictions`, a port beside the outcome); the
backlog add use case (`apps/fgos/src/wiring/portfolio.rs` `add_backlog_row`, the work-item door `Door::add`); the
operation to result-kind mapping (`packages/execution/rust/src/declared_stamp.rs`); the case settle and its receipts
(`packages/workflow/rust/src/admission/port.rs` `proposed_achievements`); milestone staleness from subject digests
(`packages/workflow/rust/src/digests.rs`, RUL-WF-13). Nothing new is added beside them.

## Outcome

1. A worker that prints a fenced `fgos-discovered` block (JSON with a `title`) has that work recorded as a backlog
   row with `discoveredFrom` set to the item its run served, once, at the settle of its run. At most 20 blocks per
   run are acted on; a block whose lowercased title was already captured from the same source item is skipped; a
   malformed block is skipped; the title is collapsed and clamped before it reaches a log line; nothing about the
   run's outcome changes. The row is created through the work-item door, with the caller's identity, never a
   shell-out. CTR003 and RUL45 say so.
2. A review-item or validate-plan run whose worker claim lacks the required evidence shape does not count: its
   verdict receipts are marked not passed with the gaps named, and the milestone the activity produces is refused
   (`receipt-evidence-missing`), so admission refuses what needs it. Review: the claim's `evidenceRefs` hold a diff
   ref and a verify ref. Validate: a reality gate over the six dimensions, each PASS or FAIL with a concrete
   citation, and a cited feasibility row for every medium+ risk the plan names.
3. A validate-plan verdict is pinned to the digest of the `plan.md` it judged. A plan edited after validation makes
   the milestone stale, and the activities that need it are refused until it is validated again.

## Acceptance criteria

1. [core] Parsing, capping and title sanitising of `fgos-discovered` blocks: `cargo test -p fgos-execution --test all discovered`.
2. [core] The settle step hands each block to the discovered-work port once, after the outcome is written, with the
   run's source (work id or plan): `cargo test -p fgos-execution-engine --test settlement discovered`.
3. [core] The host's port records a row with `discoveredFrom` through the backlog door, skips a repeated title from
   the same source, and skips a run with no single source item: `cargo test -p fgos --test backlog_add discovered`.
4. [core] Evidence shape rules for review and validate claims: `cargo test -p fgos-execution --test all evidence`.
5. [core] A case settle of a thin review or validate run marks its verdict receipts not passed and refuses the
   produced milestone: `cargo test -p fgos-workflow --test admission evidence`.
6. [core] A validate-plan milestone carries the plan file as its subject; editing `plan.md` makes it stale and the
   downstream admission is refused `entry-milestone-stale`: `cargo test -p fgos-workflow --test admission plan_md`.
7. [core] CTR003 (`packages/component-authority/model/contracts.yaml`), RUL45
   (`docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`) and the workflow spec (RUL-WF-43, RUL-WF-44 and the
   decision history in `docs/platform/workflow/spec.md`) name the code that does it.
8. [core] Whole gate green but known load flakes: `cargo fmt --all -- --check`, `cargo clippy --locked --workspace
   --all-targets -- -D warnings`, `cargo test --workspace`, `npm test`, `npm run fgos:dev -- coding authority check
   --diff origin/main`.
9. [debt-ok] The `unenforced` row `review-cites-diff-and-verify` of `domains/coding/workflows/deliver.yaml` is
   rewritten to name the enforcement (the coding pack owns that file; a parallel plan edits `domains/coding`).

## Non-goals

- No resolvability check of a review's diff or verify ref against the item's branch (the old `isResolvableDiffRef`):
  the shape check names the refs; resolving them needs an item-to-branch link the work-item record does not keep.
- No human review gate before a discovered row is picked up (RUL45 S11 named it and left it unbuilt; unchanged).
- No re-delivery of a block lost between parse and write (RUL45 keeps at-most-once).
- No new verb, no new component, no new contract file, no config key.
- No edit to `domains/coding/**` or `packages/coding-pack/**` (a parallel plan, 261215-1327, works there).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `fgos-discovered` block parser, cap and log-title sanitiser | `run-result` | at: packages/execution/rust/src/run_result/discovered.rs |
| Discovered-work port and its call in the settle step | `execution-core` | Beside the friction port (`settlement/ports.rs`, `steps/settle_attempt.rs`); survivor of `src/runner/loop.mjs` `captureDiscoveredWork` (retired `6943966d04`). |
| Host adapter of the port: source item, dedupe, row through the backlog door with `discoveredFrom` | `work-item` | at: apps/fgos/src/wiring/discovered_work.rs; extends `add_backlog_row` and `Door::add` with one optional link, no second add path. |
| Evidence shape rules of review and validate claims | `run-result` | at: packages/execution/rust/src/run_result/evidence.rs; survivor of `operation-choice.mjs` checks (retired `471aa547aa`). |
| Operation to result kind lookup | `execution-core` | `declared_stamp.rs` gains `result_kind_of`, the stamp uses it (one mapping). |
| Evidence check at case settle; plan file subject of a validate milestone | `workflow` | Extends `admission/port.rs` `proposed_achievements`, `digests.rs`, `projection.rs`; no parallel staleness mechanism. |
| CTR003 meaning and evidence path | `CTR003` | Text and evidence path move to the settle step. |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Capture worker-discovered work at settle](phase-01-discovered-work.md) | - | packages/execution/rust/src/run_result/discovered.rs, packages/execution/rust/src/run_result/mod.rs, packages/execution/rust/tests/run_result.rs, packages/execution/engine/src/settlement/**, packages/execution/engine/src/steps/**, packages/execution/engine/src/assignment/brief.rs, packages/execution/contracts/assignment/brief.json, packages/execution/contracts/assignment/prompt.json, packages/execution/engine/tests/**, apps/fgos/src/wiring/discovered_work.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/attempt_step.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/main.rs, packages/supervision/rust/src/plan_guard.rs, apps/fgos/tests/backlog_add.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_checkpoint.rs, packages/component-authority/model/contracts.yaml, docs/platform/architecture-map.md, packages/git/contracts/mutation-census.v1.json, docs/platform/runner/subcomponents/h-6979005beaf7/spec.md | 1 | draft |
| 2 | [Evidence shape of review and validate receipts](phase-02-receipt-evidence-shape.md) | 1 | packages/execution/rust/src/run_result/evidence.rs, packages/execution/rust/src/run_result/mod.rs, packages/execution/rust/tests/run_result.rs, packages/execution/rust/src/declared_stamp.rs, packages/execution/rust/src/record_facts.rs, packages/workflow/rust/src/admission/port.rs, packages/workflow/rust/tests/admission.rs, docs/platform/workflow/spec.md | 2 | draft |
| 3 | [Pin a validate verdict to the plan.md digest](phase-03-plan-digest-pin.md) | 2 | packages/workflow/rust/src/admission/port.rs, packages/workflow/rust/src/digests.rs, packages/workflow/rust/src/projection.rs, packages/workflow/rust/src/inherit.rs, packages/workflow/rust/tests/admission.rs, docs/platform/workflow/spec.md | 3 | draft |
| 4 | [Integration](phase-04-integration.md) | 3 | changelog.d/261217-0913-work-layer-lost-guards.md, apps/fgos/tests/backlog_door_schema.rs, test/cli/fgos-workflow-propose.test.mjs, docs/platform/workflow/spec.md, packages/git/contracts/mutation-census.v1.json, plans/261217-0805-work-layer-lost-guards/reports/** | 4 | draft |

Phases run one after another in one worktree: phase 2 shares `run_result/mod.rs` and `tests/run_result.rs` with
phase 1, and phase 3 shares `admission/port.rs`, `tests/admission.rs` and the workflow spec with phase 2. Generated
files (`packages/git/contracts/mutation-census.v1.json`, authority views) are regenerated, never hand-merged.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| overlap check before ready | fgos resource-check --plan plans/261217-0805-work-layer-lost-guards | planner |
| closing gate on the plan branch | fgos release check --worktree <plan-worktree> | lead |
| land the plan branch | fgos land plan/work-layer-lost-guards | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. The owner approved building the three ideas on 2026-12-17 (relayed by the main session). No new grant, trust
boundary, component, door or locked law: discovered rows enter through the existing backlog door under the caller's
identity, with the trust RUL45 already states.

### Split
One branch, phases in sequence, one commit each: the phases share hot files, each is small, and each commit reverts
alone.

## Owner questions

None open. The plan is written against the owner's approval of 2026-12-17. No backlog row carries these ideas yet;
`source` cites `p-xz3rns7o52`, the row the harvest's plan answered, and `keepOpen` keeps that row out of this plan's
close. The secretary may open a dedicated row (`fgos backlog add`) and replace the citation; no head here writes the
backlog.

## Risks and rollback

| Risk | Level | Proof point / mitigation |
|---|---|---|
| A worker floods the backlog with discovered rows | medium | Cap of 20 per run, dedupe by source and lowercased title, the door's near-duplicate refusal; AC 1 and 3. |
| Discovered text reaches a log or prompt as instructions | medium | Titles are collapsed and clamped before logging; rows carry the RUL45 untrusted note; nothing is interpreted; AC 1. |
| The settle step slows or fails because of the capture | medium | The capture runs after the outcome is written, every failure is a warning, and it never changes the result; AC 2. |
| A good validate or review run is refused because its report is shaped differently | medium | Rules accept the structured claim keys and the report text the task specs ask for; refusal names each gap; AC 4 and 5. |
| Re-validation is demanded for a plan whose bytes did not change | low | The digest is the plan file's bytes only; AC 6. |

Rollback: `git revert` of a phase commit, newest first. No phase writes state outside the worktree before land.
