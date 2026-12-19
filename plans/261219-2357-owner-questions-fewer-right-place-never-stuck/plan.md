---
contract: plan-v1
title: "Owner questions: fewer, in the right place, and never stuck (checkpoint false and misfiled questions, moot drain, acked read)"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261219-2357-owner-questions-fewer-right-place-never-stuck/**
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - docs/platform/work-state/spec.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/fgos-supervisor/SKILL.md
  - .agents/skills/fgos-lead/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-lead/SKILL.md
  - changelog.d/261219-2357-checkpoint-asks-only-real-conflicts.md
  - changelog.d/261219-2357-moot-drain-spares-close-acceptance.md
source:
  - p-u6geosaqa2
  - p-nbgjswut6j
  - p-3inolwgcni
  - p-tdsq6msanu
  - p-pklgqkqglz
  - p-hzs2roh4y3
  - p-3lnt76trsr
  - p-siwamt2owf
keepOpen:
  - p-nbgjswut6j
  - p-3lnt76trsr
  - p-siwamt2owf
created: 2026-12-19
---

# Owner questions: fewer, in the right place, and never stuck

Mode: standard. One plan over the umbrella row p-u6geosaqa2 (owner via Miu, 2026-12-19) and the child rows it groups.
The row says to keep this plan `draft`: the planner lands it as draft and never sets it ready.

## Outcome

- A plan that lands as `draft` and is then set `ready` through the door is checkpointed with no owner question.
  A real hand edit that conflicts with a store write still files one (p-3inolwgcni; seen again today as q-qxlnqvop5v).
- When a land carries several plans, a both-sides question is filed under the plan whose field conflicts, and the
  proof covers a land of two plans where the conflicting one is not first (p-tdsq6msanu).
- The supervisor's moot-question drain leaves open a question that asks the owner to accept a done close
  (p-pklgqkqglz).
- p-hzs2roh4y3 closes on evidence already on main: the Node check it names is gone, and the Rust plan check reads
  each question with `fgos questions show`, counts an acked question that carries an answer as answered, and reports
  a failed read instead of swallowing it.
- Two rows that need the owner's design decision are split out and stay open: p-3lnt76trsr and p-siwamt2owf
  (see Non-goals). The umbrella p-nbgjswut6j stays open because most of its children are outside this plan.

### Evidence per row (read at planning time, 2026-12-19)

| Row | State of the code | What this plan does |
|---|---|---|
| p-3inolwgcni | Live. `apps/fgos/src/wiring/backlog_checkpoint.rs` reverse load, branch with no ledger entry: `last_text` is the store's render over the tip and `since` is every event after the target's last `Imported`. A never-checkpointed plan has no `Imported` event (`imported_blob: null`), so the door's `set ready` is in `since` while the tip still says `draft`. No earlier store snapshot holds `draft`, so `unrendered_tip_fields` does not absorb it, and a both-sides question is filed. | Phase 1 fixes it. |
| p-tdsq6msanu | Fixed in code by 17f43a2d59 (2026-12-16): `question_ref` tries the conflicting file's own path before `request.committing`. The test `reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value` in `apps/fgos/tests/backlog_checkpoint.rs` covers one plan only. | Phase 1 adds the two-plan case to that test. |
| p-pklgqkqglz | Live. The drain exists only as step 2 of `core/skills/fgos-supervisor/SKILL.md`: cancel every open question whose ref is a plan that is `done`. | Phase 2 changes the skill text. |
| p-hzs2roh4y3 | Fixed. 9b9bd75fe5 removed `scripts/plan-contract-check.mjs`. `domains/coding/rust/src/host.rs` `state_of` maps `acked` with an answer to `Answered`, owned by its unit test `an_acked_question_with_an_answer_is_answered_and_an_open_defaulted_or_unanswered_ack_is_not`. Fail-closed reads are owned by `a_beyond_the_rule_row_names_an_answered_question_and_fails_closed_when_the_store_cannot_be_read` in `domains/coding/rust/tests/plan_check.rs`. | Phase 3 runs both proofs and cites them. The row's named test file is retired, and `host.rs` now owns the proof. |
| p-3lnt76trsr | Needs a design decision. | Split out (Non-goals). |
| p-siwamt2owf | Needs a design decision. | Split out (Non-goals). |

## Acceptance criteria

1. [core] `apps/fgos/tests/backlog_checkpoint.rs` has a test where a plan lands as `draft`, the door sets it `ready`,
   and the next checkpoint files no owner question and renders `status: ready`. In the same test, a hand edit of a
   field after a store write on a plan that has already been checkpointed still files exactly one question. Command:
   `cargo test -p fgos --test backlog_checkpoint`.
2. [core] `reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value` (same file) also lands two plan files,
   with the conflicting one second in `committing`, and asserts the question's ref names the second plan. Command as
   in 1.
3. [core] `docs/platform/work-state/spec.md` ("Render and reverse load") states that a never-checkpointed artifact's
   field values, unchanged since the commit that created its file, are the base that the store's later writes
   replace without a question, and that a both-sides question is filed under the conflicting file's own plan or
   discussion.
4. [core] `core/skills/fgos-supervisor/SKILL.md` step 2 names the exception: a question whose `stage` is `close` is
   never cancelled by the drain. The supervisor skill and `core/skills/fgos-lead/SKILL.md` both tell whoever asks the
   owner to accept a done close (a `[core]` criterion unmet at close) to ask it with `stage: close`. The generated
   renders under `.agents/skills/` and `plugins/fgOS/skills/` match after `npm run build:skills`. Check:
   `rg -n "stage: close|stage \`close\`" core/skills/fgos-supervisor/SKILL.md core/skills/fgos-lead/SKILL.md`.
5. [core] For p-hzs2roh4y3, `cargo test -p fgos-coding host::tests` and
   `cargo test -p fgos-coding --test plan_check a_beyond_the_rule_row` pass on the plan branch, and the closing
   report cites both as the row's owning proof.
6. [core] `fgos coding test run --base <branch point>` is green on the plan branch, and
   `fgos release check --worktree <plan worktree>` reports `noNewRed`.
7. [debt-ok] One changelog fragment per user-visible fix (`changelog.d/261219-2357-*.md`).

## Non-goals

- **p-3lnt76trsr is split out (design decision).** Letting a named class of unconfined shell repairs go to
  `lead:SUPERVISOR` with no owner question widens a trust boundary: unconfined execution without the owner. It also
  meets the owner's 2026-11-21 decision to retire the manual `lead:SUPERVISOR` session
  (`docs/platform/supervision/spec.md`, decision history). The route already exists in skill text
  (`core/skills/fgos-supervisor/SKILL.md`, the confinement paragraph). What stalls is that no `lead:SUPERVISOR` is
  live, which is exactly what open question q-lvlk3hxjk4 asks the owner today. Which class, and whether an unconfined
  session may start without the owner, is the owner's to set. Reported to the secretary; the row stays open.
- **p-siwamt2owf is split out (design decision).** Phase 10 of 261204-2320 found no record that maps an old head
  role to a new one. Options A (alias record) and B (re-asker event) are each a new mechanism, which RUL104 reserves
  for the owner. The recorded default is C (no mechanism; the secretary or supervisor cancels under the old name and
  re-asks). The row stays open until the owner chooses, or the secretary closes it under C.
- The other children of p-nbgjswut6j (merge-consent volume, the Iron Law repeat refusal, `gate grant` versus
  `questions answer`, the questions-versus-gate spec boundary and the rest) are outside this plan. The umbrella stays
  open.
- No new verb, field, event kind or question state. `stage: close` uses the existing free-text `stage` field
  (`packages/questions/contracts/questions-input.v1.json`).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Reverse load treats a never-checkpointed artifact's creation values as the base, so the store's later writes win with no question | work-item | Changes the existing reverse-load classification in the checkpoint; no new module. survivor: work-item; retired: none |
| The moot-question drain spares a question with `stage: close`, and the close-acceptance ask uses that stage | supervision | Skill-text rule over the existing `questions` record; no code. survivor: supervision; retired: none |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Checkpoint asks only about real conflicts, under the right plan](phase-01-checkpoint-asks-only-real-conflicts.md) | - | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, docs/platform/work-state/spec.md, changelog.d/261219-2357-checkpoint-asks-only-real-conflicts.md | 1 | draft |
| 2 | [Moot drain spares a close-acceptance question](phase-02-moot-drain-spares-close-acceptance.md) | - | core/skills/fgos-supervisor/SKILL.md, core/skills/fgos-lead/SKILL.md, .agents/skills/fgos-supervisor/SKILL.md, .agents/skills/fgos-lead/SKILL.md, plugins/fgOS/skills/fgos-supervisor/SKILL.md, plugins/fgOS/skills/fgos-lead/SKILL.md, changelog.d/261219-2357-moot-drain-spares-close-acceptance.md | 1 | draft |
| 3 | [Integration, acked-read evidence and close](phase-03-integration-and-close.md) | 1, 2 | plans/261219-2357-owner-questions-fewer-right-place-never-stuck/reports/ | 2 | draft |

Phase 1 runs as capability `code:implement`. Phase 2 is skill text and also runs as `code:implement`. Phase 3 is
`code:test` plus the close.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| affected tests on the plan branch | fgos coding test run --base <branch point> | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land <plan slug>/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Two independent wave-1 phases (checkpoint code, supervisor skill text) with disjoint footprints, then one
integration phase. Each fix is small and reversible by one revert, so there is no staged release. The two
design-decision rows are split out of the plan, not into phases.

## Owner questions

None. The two design decisions (p-3lnt76trsr, p-siwamt2owf) are split out and reported to the secretary, who batches
owner questions. This plan does not wait on them.

## Outstanding questions

None

## Risks and rollback

- Phase 1 risk (medium): treating creation values as the base could hide a real hand edit made before the first
  checkpoint. Guard: the base applies only while the tip's field equals the value in the commit that created the
  file (`git log --diff-filter=A` on the path). Any later edit to that field on the tip still counts as a hand edit
  and files a question. Acceptance criterion 1 proves both sides. Proof point for validating: the test must fail on
  the base commit before the fix.
- Phase 2 risk (low): a close-acceptance question asked without `stage: close` would still be cancelled. Both skills
  that ask it name the stage, and the drain rule names it.
- Rollback: revert the plan branch's merge commit on main. No store, config or release state is touched outside the
  worktree before land.
