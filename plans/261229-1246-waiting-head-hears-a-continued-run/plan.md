---
contract: plan-v1
title: "A head waiting for a unit run hears when somebody else continued it, and the question that asked for it closes"
status: draft
blockedBy: []
footprint:
  - plans/261229-1246-waiting-head-hears-a-continued-run/**
  - packages/execution/rust/src/record_facts.rs
  - packages/execution/rust/tests/record_facts.rs
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/tests/store_usecases.rs
  - packages/supervision/rust/src/continued.rs
  - packages/supervision/rust/src/lib.rs
  - packages/supervision/rust/tests/continued.rs
  - packages/supervision/rust/tests/all.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-supervisor/references/plans-and-releases.md
  - core/skills/fgos-workflow/references/leading-a-plan.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/supervision/spec.md
  - docs/platform/questions/spec.md
  - changelog.d/261229-1246-waiting-head-hears-a-continued-run.md
source:
  - p-izxxegvpuq
created: 2026-12-29
base: 18055343346e94a8a4c90f23a9b22cec3b3aabb4
---

# A waiting head hears that its run was continued

Mode: standard. Flags: existing covered behavior (who may close an owner question, when a parked wait is over), more than one component.
`small` is not honest because an owner question gets a new closer. `impact-analysis: full` by the gate, not used: callers were found with `rg`.

## Outcome

When somebody runs `fgos run --resume <id>` in a terminal and that run ends, the head that waits for it is told within about two minutes, idle
or not: which run, how it ended, and the refusal code. The owner question that asked for the command closes by itself with that outcome.

## Cause, measured

Incident of 2026-12-29 on fg-server2, read from the question store, the two run directories and the lead's notes:

| time | what happened |
|---|---|
| 08:43 | the supervisor asks `q-mfozv2bxtu`; its first option holds two `fgos run --resume` commands |
| 08:44 to 08:58 | the first run is continued and settles `policy-refusal`, `seat-continuity-unavailable` |
| 08:58 to 09:06 | the same for the second |
| 09:42 | the lead writes "neither resume had started"; it had looked for a new round directory |
| 09:55 | a person's session tells it by mail |
| 11:28 | the supervisor cancels the question by hand as moot |

- A head hears of its own runs through its request tickets: a settled ticket mails it with a wake (`wake_ticket_owner`). A run continued from a terminal has no ticket of that head, so nothing speaks.
- The keeper's `lead-turn-ended` mail does not cover it: that rule skips a lead with a running ticket (this one had a check running) and one
  with an open question of its own.
- `questions` closes a question only by an answer, a default or a cancel from a head. No code compares a question with what was run.
- The facts are on disk already. Each controller of a run takes a numbered generation in `unit-control/control/generations` and marks its
  release. Generation 2 or later means that somebody continued the run; both incident runs have it, and the release follows the settlement.

## Approach

**Chosen: one more keeper rule, built like `park-lifted`** (`packages/supervision/rust/src/park.rs`, commit `2e6dc1a5bc`): raise one event per fact
and actor, mail the live head with `mailbox send --wake`, close the event; without a live head leave it for the supervisor.

1. *The fact.* `execution` answers, for a unit run directory: the newest generation, when it was acquired, and whether it is over (released, or
   its holder is dead). A run is *continued and over* when that generation is 2 or later and over. If `settledAt` is not older than the
   acquisition, the outcome and refusal reasons come from `unit-summary.json`; else the drive ended without a new result, and the text says so.
2. *Which runs.* The runs whose newest generation was acquired in the last 24 hours. Of the 5526 run directories here 5 were
   ever continued, so this is a cheap look for `0000000002.json` in each (60 ms from a shell) and almost no mail.
3. *The question first.* An option names a run when its text holds `--resume` followed by a well-formed unit run id. A question is
   done when every run some one option names was continued after the question was asked and is over, and no run the
   question names is being driven now. It is closed as `cancelled`, `by: keeper`, with run, outcome and refusal code as the reason. No answer is
   written, because the owner recorded none.
4. *Then the heads.* For each run, the lead of its running plan; also each live head whose question named the run. One event `run-continued` per
   run, generation and actor. A plan whose lead is not live, or a failed mail, leaves the event to the supervisor. A run with no running plan and no
   question naming it raises nothing.
5. *A parked phase.* A phase parked on a question the keeper closed this way counts as lifted. Without this, closing the
   question would leave the phase parked for good.

Closing comes before raising: if the process dies between them, the next keeper run still finds the run and raises. If it dies after the raise and
before the mail, the event is open and the supervisor gets it.

**Prior art.** `git log -S` finds no earlier rule of this kind. Reused: `park::wake_lifted`, `queue.raise` dedupe, `mailbox send --wake` and the
idle-mail nudge behind it, `apply_due_defaults` (how the keeper writes to the question store), `list_generations` and `inspect_run_control`.

**Rejected.**

- *Send the mail from `fgos run` when it settles.* Quicker, but Execution would have to know plans, leads and questions, and a killed process says nothing.
- *Record the owner's answer as the option whose command ran.* It would be a decision the owner did not record.
- *A new field in the question that names the run.* Askers already write the command; an older release would skip a question with an unknown field.
- *Plan `p-uakc3mczcz` here too* (a head may send `--resume` itself). It needs a new permission. See Owner questions.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A question that still needs the owner is closed | high | unit cases: one of two commands run, a run still being driven, a run continued before the ask, a consent question, malformed ids |
| A parked phase never lifts, or lifts on any cancelled question | medium | a case each: closed by the keeper, cancelled by a head |
| The same run wakes a head again and again | medium | two keeper runs, one mail; a third generation, one more |
| An idle head is not woken | medium | the real-host test with an idle pane |
| Every keeper run gets slower | low | the lap `runs-continued` in `keeper run --json`, reported by the lead |

## Acceptance criteria

1. [core] A run of a running plan that was continued by anyone and is over wakes the plan's live lead once, with the run id, the outcome and the refusal code; with no live lead the event stays for the supervisor. `cargo test -p fgos-supervision continued`.
2. [core] An open or defaulted question that asked for `fgos run --resume <id>` is closed with the outcome once the runs of one option were continued after the ask and are over; its live asker is told. `cargo test -p fgos-supervision continued` and `cargo test -p fgos-questions`.
3. [core] An idle head gets the wake: with an idle pane and a running ticket, one keeper run types the wake line; the next one types nothing. `cargo test -p fgos --test supervision_verbs continued`.
4. [core] A phase parked on a question closed this way is lifted; one parked on a question a head cancelled is not. `cargo test -p fgos --test supervision_verbs continued`.
5. [core] Both specs and the supervisor's and lead's skills say so: `docs/platform/supervision/spec.md`, `docs/platform/questions/spec.md`, `core/skills/fgos-supervisor/`, `core/skills/fgos-workflow/references/leading-a-plan.md`.

## Non-goals

- Letting a head send `fgos run --resume` itself (`p-uakc3mczcz`).
- Answered questions whose asker is on another machine (`p-e5vp5rab62`). A mail goes only to a head that is live here.
- Keeping the seats of a continued run (`p-ucomzh3ugx`, plan `261229-1157-resume-keeps-seat-across-drivers`). This plan reads the run record in the shape
  both releases write, so neither waits for the other.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Rule: a continued run wakes who waits, and which question is done | supervision | at: packages/supervision/rust/src/continued.rs |
| Read of a run's newest drive | execution-core | beside `unit_controller_held` in `record_facts.rs` |
| Close a question whose command was run | questions | beside `apply_due_defaults`; the event is the existing `questions.cancelled` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Tell the waiting head and close the question](phase-01-tell-the-waiting-head.md) | - | `packages/execution/rust/src/record_facts.rs`, `packages/execution/rust/tests/record_facts.rs`, `packages/questions/rust/src/usecase.rs`, `packages/questions/rust/tests/store_usecases.rs`, `packages/supervision/rust/src/continued.rs`, `packages/supervision/rust/src/lib.rs`, `packages/supervision/rust/tests/continued.rs`, `packages/supervision/rust/tests/all.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/skills/fgos-supervisor/SKILL.md`, `core/skills/fgos-supervisor/references/plans-and-releases.md`, `core/skills/fgos-workflow/references/leading-a-plan.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `docs/platform/supervision/spec.md`, `docs/platform/questions/spec.md`, `changelog.d/261229-1246-waiting-head-hears-a-continued-run.md` | 1 | draft |

Estimate: about 250 lines of source and 300 of tests, about one day.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| The row says "resumed or settled". The head is told when the continued run is over, not when it starts. | pending |
| The row says "the question that asked for that command is closed". A question that asks for consent (a `boundary`, a gate, an `approve-end-state`) stays open even when its command was run; its asker is still told. | pending |
| The row's title says "a command". Only `fgos run --resume <id>` is recognised; another command leaves no record that names it. | pending |

### Split

One release, one phase: the parts are small and none is useful alone. Nothing outside the worktree changes before the land.

## Owner questions

- The approval question of this plan. It also offers to plan `p-uakc3mczcz` together with this row: a mail from another agent says the owner wants
  that, but `q-2xzfcmlqhx`, answered the same day, gives the two rows their own plans.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

- An owner answer given on another machine and not yet synced can meet the keeper's close; the question then reads `cancelled` with the answer kept in its record.
- An agent that writes a run id into its own question can only get its own question closed.

Revert the merge commit. Questions already closed stay closed; the events are of kinds and shapes an older release reads.
