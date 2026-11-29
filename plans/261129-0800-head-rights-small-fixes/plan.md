---
contract: plan-v1
title: "Head rights small fixes: the supervisor and the secretary cancel moot owner questions, the confined supervisor mails refused work to lead:SUPERVISOR, and the cause of Miu's low activity is proven"
status: running
priority: P1
blockedBy: []
base: bc3b12d2f6d8dfa8dbd7f8dd9ea9617370d08ec9
footprint:
  - plans/261129-0800-head-rights-small-fixes/**
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/tests/store_usecases.rs
  - packages/questions/contracts/refusals.v1.json
  - packages/run-supervisor/contracts/head-request.v1.json
  - docs/platform/questions/spec.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
  - core/agents/secretary.yaml
  - changelog.d/261129-0800-head-rights-small-fixes.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
source:
  - plans/discussions/ds-5uimz4g5yu-head-rights-small-fixes/DISCUSSION.md
  - p-kihregmfxm
  - p-ti6npmvown
  - p-7yffe3obap
created: 2026-11-29
lead: head:lead-forgent-261129-0800-head-r-6864a
host: fg-server2-jdp2bv
---

# Head rights: small fixes

Written from the settled discussion `ds-5uimz4g5yu-head-rights-small-fixes` (HR-D1 to HR-D4, §6 design). No locked
decision is reopened.

## Outcome

Fewer owner questions come from a head that cannot finish a job it owns.

- A session holding the `supervisor` or `secretary` head role cancels an open or answered owner question it did not
  ask, including one whose asker has ended, through the existing `fgos questions cancel <id> --reason <r>` (HR-D1). The
  cancel record names that caller and the reason, and no owner answer is written. `ack` keeps today's rule.
- The supervisor's wake drain cancels each open question whose `ref` plan is `done`, with a reason naming the plan
  (HR-D2). Nothing closes by itself.
- The supervisor skill sends work its cage refuses to `lead:SUPERVISOR` with `fgos mailbox send`, proven by one live
  send; the owner question stays the fallback (HR-D3).
- A read-only evidence note names why Miu acts far less than the supervisor. A charter or skill cause is fixed here; a
  tick or wake cause is handed to the stop/wake work (HR-D4).

## Acceptance criteria

Marks proposed by the shaper in the discussion's hand-off; unchanged.

1. [core] `fgos questions cancel <id> --reason <r>` succeeds for a session holding the `supervisor` or `secretary`
   head role on a question it did not ask, including one whose asker session has ended. The cancelled record names that
   caller and the reason, and no `questions.answered` event is written. One owning test in the questions crate:
   `cargo test -p fgos-questions --test store_usecases` (phase 1).
2. [core] `fgos questions ack` keeps today's rule: a supervisor or secretary that did not ask is still refused
   `not-asker`. Covered by extending the same owning test, not by a new one (phase 1).
3. [debt-ok] The supervisor skill's wake drain lists open questions whose `ref` plan is `done` and cancels each with
   a reason naming the plan: the step is in `core/skills/fgos-supervisor/SKILL.md` (phase 2).
4. [core] `core/skills/fgos-supervisor/SKILL.md` names `fgos mailbox send --to lead:SUPERVISOR` as the route for
   refused work, in place of SendMessage, with the owner question as the fallback when the session is not live. Proven
   by one live send from a confined supervisor head that `lead:SUPERVISOR` receives, recorded in
   `reports/live-mail-check.md` (phase 2). If the mail does not reach `lead:SUPERVISOR`, the criterion falls back to the
   discussion's settled alternative: the skill names the owner question as the only route and stops trying the others.
5. [core] A read-only evidence note compares the secretary's and the supervisor's wakes, ticks and acts over one
   window and names the cause of Miu's low activity: `reports/miu-activity-evidence.md` (phase 3). A tick or wake cause
   is handed off; a charter or skill cause is fixed in phase 3.
6. [core] `npm test` and `cargo test --workspace` green on the integrated tree, through
   `fgos release check --worktree <path>` (phase 4).

## Non-goals

- A question that closes itself, or any automatic sweep in code (HR-D2).
- Changing who may ack, or who may close through `ask --supersedes` (see Decided here).
- Retiring `lead:SUPERVISOR` (`docs/platform/supervision/spec.md`'s own retirement condition).
- Fixing the secretary tick itself (`p-dgs2lsfudr`, owned by `ds-aozqmqwk5h` and plan `261129-0719-stop-wake-never-fire`).
- Any new verb, flag, event kind or permission row (RUL104, L10).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `cancel` admits a caller holding a `head:supervisor*` or `head:secretary*` role on a question it did not ask | `questions` | The rule lives in the questions crate (`may_close` in `packages/questions/rust/src/usecase.rs`); `fgos authority locate` returns only weak matches (`run-supervisor/cancel-requested.v1`, `session-host/head-permissions.v1`), neither of which owns it; `fgos authority locate "the questions a session sends to the owner: ask, answer, ack and cancel"` returns `questions` (score 3001). survivor: `may_close` (ack, supersede); the cancel rule is a widening of it in the same function family, no second door. No new component or decision kind (DISCUSSION §3 R6). |

The supervisor's drain step and mail route are skill prose only (`core/skills/fgos-supervisor/SKILL.md`) over verbs
the supervisor persona already holds (`questions cancel`, `mailbox send` in
`packages/session-host/contracts/head-permissions.v1.json`), so they add no authority row.

## Decided here

| Point | Decision | Why |
|---|---|---|
| Which roles count as "supervisor or secretary" | A `head:` role that starts with `head:supervisor` or `head:secretary` (live roles are `head:supervisor-forgent`, `head:secretary-miu`). | The crate already matches the secretary by the prefix `head:secretary` (`SECRETARY_ROLE` in `usecase.rs`); the same form keeps one convention. |
| `ask --supersedes` | Keeps the ack rule. | HR-D1 names `cancel` only; supersede is the asker replacing its own question, not closing a moot one. |
| Where the tick/wake hand-off goes | One mail from the lead to the secretary naming the evidence note and plan `261129-0719` phase 7 (its secretary-tick diagnosis), no edit of that plan. | `ds-aozqmqwk5h` already has a plan whose phase 7 owns the secretary-tick cause; the lead's `mailbox send` row allows `head:secretary-*`; the secretary owns the backlog link. |
| Contract and spec text | `refusals.v1.json` `not-asker` `when`, `head-request.v1.json` `questions cancel` `does`, and `docs/platform/questions/spec.md` §5 change in phase 1 with the code. | One source of truth per rule (design principle 7); the text would be wrong the moment the code lands. |

## Prior art (reused, and what was missing)

- Reused: `may_close` and its owning test `the_asker_the_same_head_role_and_for_unroled_or_migrated_questions_any_head_may_ack`
  (`packages/questions/rust/tests/store_usecases.rs`); the `questions.cancelled` record with `by` and `reason`; the
  head-socket `questions cancel` route (`apps/fgos/src/wiring/head_questions.rs`); the mailbox request-socket route
  from plan `261125-2313-head-communication-agent-to-agent` (done).
- Missing: the wider cancel rule, the drain step, and the mail route in the supervisor skill (which still says
  SendMessage).

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The supervisor and the secretary may cancel a question they did not ask](phase-01-cancel-moot-question.md) | - | packages/questions/rust/src/usecase.rs, packages/questions/rust/tests/store_usecases.rs, packages/questions/contracts/refusals.v1.json, packages/run-supervisor/contracts/head-request.v1.json, docs/platform/questions/spec.md | 1 | ready |
| 2 | [Supervisor skill: drain moot questions, mail refused work to lead:SUPERVISOR](phase-02-supervisor-skill.md) | - | core/skills/fgos-supervisor/SKILL.md, plans/261129-0800-head-rights-small-fixes/reports/live-mail-check.md | 1 | ready |
| 3 | [Prove why Miu acts less, and fix a charter or skill cause](phase-03-miu-activity.md) | - | plans/261129-0800-head-rights-small-fixes/reports/miu-activity-evidence.md, core/skills/fgos-secretary/SKILL.md, core/agents/secretary.yaml | 1 | ready |
| 4 | [Integration](phase-04-integration.md) | 1, 2, 3 | changelog.d/261129-0800-head-rights-small-fixes.md, .agents/skills/, plugins/fgOS/skills/, .claude/skills/, plans/261129-0800-head-rights-small-fixes/plan.md | 2 | ready |

The three wave-1 phases have disjoint footprints. Generated skill surfaces are rebuilt once, by `npm run build:skills`
in phase 4 (and again by the land door's `land.regenerate`). Cross-plan overlap: plan `261129-0719-stop-wake-never-fire`
also writes `core/skills/fgos-supervisor/SKILL.md` and `docs/platform/questions/spec.md`; that is a warning met at
land, not an ordering (plan contract §5), since the edits are in different sections.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| live mail from the confined supervisor to lead:SUPERVISOR (phase 2) | fgos mailbox send --to lead:SUPERVISOR "<check text naming this plan>" | supervisor |
| hand off a tick or wake cause to the secretary, only if phase 3 finds one | fgos mailbox send --to head:secretary-miu "<note path and plan 261129-0719 phase 7>" | lead |
| full gate on the integrated tree (phase 4) | fgos release check --worktree <path> | lead |

The supervisor persona's `mailbox send` row is `allow` with no `--to` limit; the lead's row allows `--to
head:secretary-*` (`packages/session-host/contracts/head-permissions.v1.json`). The lead asks the supervisor for the
live send with `fgos supervisor raise --kind coordination-help --ref plan:261129-0800-head-rights-small-fixes --reason
"<argv>"`; the supervisor records the delivery answer when it marks the event handled, and the lead copies it into
`reports/live-mail-check.md`.

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Parallel by file boundary: three independent wave-1 phases (crate rule, supervisor skill, secretary evidence) and one
integration phase. Each phase lands as its own commit and the reverse path is reverting those commits; no staged
release is needed for changes this small.

## Owner questions

None.

## Risks and rollback

- A wider cancel lets a supervisor or secretary close a question the owner still wanted to see. Bounded: only those
  two head roles, every cancel needs `--reason` and records `by`; the drain step cancels only questions whose `ref`
  plan is `done`. Proof point: phase 1's owning test asserts the record names the caller and the reason.
- The live send reaches no one because `lead:SUPERVISOR` is not live (liveness `unknown` on 2026-11-28). The settled
  fallback in criterion 4 applies; the report records which branch was taken.
- The evidence window shows no single cause. Phase 3 names the strongest-supported cause with its counts and marks the
  rest as unproven; the note is still the deliverable.
- Rollback: revert the phase commits in reverse order; nothing migrates data. Cancel records written under the wider
  rule stay valid events.

## Outstanding questions

None.
