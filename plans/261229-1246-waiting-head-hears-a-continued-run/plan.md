---
contract: plan-v1
title: "A head can declare that it waits for a unit run, and is woken with the result when somebody continued it"
status: draft
blockedBy: []
footprint:
  - plans/261229-1246-waiting-head-hears-a-continued-run/**
  - packages/work-item/rust/src/model/lifts.rs
  - packages/work-item/rust/tests/model/artifact.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/work-item/contracts/work-item-refusals.v1.json
  - packages/execution/rust/src/record_facts.rs
  - packages/execution/rust/tests/record_facts.rs
  - packages/supervision/rust/src/park.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/park.rs
  - packages/supervision/rust/tests/portfolio.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/skills/_shared/plan-contract.md
  - core/skills/fgos-workflow/references/leading-a-plan.md
  - core/skills/fgos-supervisor/references/plans-and-releases.md
  - core/skills/fgos-supervisor/references/answers-and-help.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/work-state/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261229-1246-waiting-head-hears-a-continued-run.md
source:
  - p-izxxegvpuq
created: 2026-12-29
base: 18055343346e94a8a4c90f23a9b22cec3b3aabb4
---

# A head declares the run it waits for

Mode: standard. Flags: existing covered behavior (when a parked wait is over), more than one component. `small` is not honest because three
components share one change. `impact-analysis: full` by the gate, not used: callers were found with `rg`.

## Outcome

A head that needs somebody else to continue a unit run says so with the tool it already uses to wait: it parks the phase and names the run in
`--lifts`. When that run ends with a new result, the head is woken, idle or not, with the run, its outcome and the refusal code. What to do next, closing the
owner question included, is the head's decision, guided by its skill.

## Cause, measured

Incident of 2026-12-29 on fg-server2, from the question store, the run directories and the lead's notes: the owner question `q-mfozv2bxtu`
(08:43) asked for two `fgos run --resume` commands. Both runs ended by 09:06, `policy-refusal` with `seat-continuity-unavailable`. At 09:42 the lead still
wrote that neither had started. A person's session told it at about 09:55, and the supervisor closed the question by hand at 11:28.

- A head is told of its own runs by its request tickets. A run continued from a terminal has no ticket of that head.
- `--lifts` is the shared way to declare a wait. It takes questions, plans and backlog rows, not runs, so the lead had nothing to declare and only
  noted that it would park at 12:45.
- The skill says to park "on an outside run" but gives no form for it.
- The facts are on disk: each controller of a run takes a numbered generation, and `unit-summary.json` carries the outcome and `settledAt`.

## Approach

**Chosen (owner, in chat on 2026-12-29, option A):** the agent declares the wait; code only detects the fact and delivers it.

| Step | Where | Why |
|---|---|---|
| Is the named run over with a new result; what was the result | code | a fact |
| Deliver it to the head and wake it | code | a tool, the existing `park-lifted` |
| Declare the wait, and when | skill | the agent knows what it waits for |
| Close the question, set the phase ready, ask again | skill | depends on the situation |

1. *One more form in `--lifts`.* `unit-run-<digits>-<hex>` joins `q-`, plan and row ids in `lift_conditions`, the one grammar the door and the keeper share.
2. *When it is over.* The run is not being driven, and its `settledAt` is later than the park. A resume that did nothing (refused, cancelled, died) leaves
   the old `settledAt`, so the wait goes on, which is right: the command is still needed. The instant of the park is read from the version
   of the phase's record, which `fgos backlog show` already prints. A later fact on the same phase moves it, but the keeper looks every minute, before that matters.
3. *What the message says.* `park-lifted` keeps its text and adds, per run: id, outcome, refusal codes, the summary file. Only ids and
   lowercase slugs are copied, since a worker can author the summary. The event id gets the park instant when a run is named, so parking again on the same run wakes again.
4. *Woken, not only mailed.* `mailbox send` succeeds even when it dropped the wake. The event is closed only when the answer's `path` says pushed or
   typed, or the pane's raw state is `working`, where mail is read at the next tool call. Otherwise it stays open for the supervisor. This helps every parked wait.
5. *Guidance.* `leading-a-plan.md`: when you need somebody to continue a run, first park the phase with `--lifts <unitRunId>`, then ask, with the exact
   command (`--reason` included) in the option. Name the run, not the question. When woken, read the result, then close your question with `fgos questions cancel <id> --reason "<outcome>"`, or, when another
   head asked it, name it in a `coordination-help`. The supervisor's page says the same for a question it asked itself.

Parking is per phase, so the other phases of the plan go on.

**Prior art.** `lifts` was made checkable on 2026-12-25 (`2e6dc1a5bc`), with the note that no new lifter form (a time, a count) was added. A run id is, like the
others, an id whose end the machine can judge. Reused: `lift_conditions`, `wake_lifted`, `list_generations`, `inspect_run_control`.

**Rejected.**

- *A keeper rule that finds continued runs by itself, picks who to tell and closes the question* (the first draft of this plan). It put the process into code; the owner chose
  against it. It also needed a new fold rule so that an owner's answer could not be lost.
- *The same with a fallback that tells the plan's lead when nobody declared a wait.* Offered to the owner as option B, not chosen.
- *A new `wait` verb.* A second way to say what `--lifts` says.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A wait ends though nothing was done | high | cases: refused resume, cancelled, died, still driven, settled before the park |
| A wait never ends | medium | the incident's two runs replayed; the run directory gone |
| The wake is dropped and nobody knows | medium | a case per `path` answer, and for a pane `blocked` on a dialog |
| An agent forgets to declare | accepted | guidance only, chosen by the owner |

## Acceptance criteria

1. [core] `fgos backlog set plan:<dir>#phase-<id> --status parked --lifts <unitRunId>` is recorded, alone or joined with other ids; a malformed run id is refused `lifts-not-checkable`. `cargo test -p fgos-work-item`.
2. [core] The wait is over once the run has a result later than the park and nobody drives it, whoever continued it; after a resume that did nothing it is not. `cargo test -p fgos-execution record_facts` and `cargo test -p fgos-supervision park`.
3. [core] The plan's live lead is woken once with the run, its outcome and the refusal code, also when idle with a running ticket; a wake that did not reach it leaves the event for the supervisor. `cargo test -p fgos --test supervision_verbs parked_on_a_run`.
4. [core] The skills say when to declare the wait and that the head closes the question with the outcome, and both specs name the new form: `leading-a-plan.md`, `plan-contract.md`, the two supervisor pages, `docs/platform/work-state/spec.md`, `docs/platform/supervision/spec.md`.

## Non-goals

- Closing or answering an owner question by code.
- Letting a head send `fgos run --resume` itself (`p-uakc3mczcz`), and answers to an asker on another machine (`p-e5vp5rab62`).
- Keeping the seats of a continued run (`261229-1157-resume-keeps-seat-across-drivers`). Neither plan waits for the other.
- Making planners apply the rule "Process stays out of code" (`p-njevxu5rur`).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A run id as a `lifts` condition | work-item | the existing grammar in `lifts.rs` |
| Read whether a run has a result later than an instant | execution-core | beside `unit_controller_held` in `record_facts.rs` |
| The run's facts in the wake, and when a wake counts | supervision | the existing `park.rs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Wait for a run with `--lifts`](phase-01-wait-for-a-run.md) | - | `packages/work-item/rust/src/model/lifts.rs`, `packages/work-item/rust/tests/model/artifact.rs`, `packages/work-item/contracts/backlog-door.v1.json`, `packages/work-item/contracts/work-item-refusals.v1.json`, `packages/execution/rust/src/record_facts.rs`, `packages/execution/rust/tests/record_facts.rs`, `packages/supervision/rust/src/park.rs`, `packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/park.rs`, `packages/supervision/rust/tests/portfolio.rs`, `apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/skills/_shared/plan-contract.md`, `core/skills/fgos-workflow/references/leading-a-plan.md`, `core/skills/fgos-supervisor/references/plans-and-releases.md`, `core/skills/fgos-supervisor/references/answers-and-help.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `docs/platform/work-state/spec.md`, `docs/platform/supervision/spec.md`, `changelog.d/261229-1246-waiting-head-hears-a-continued-run.md` | 1 | draft |

Estimate: about 150 lines of source and 200 of tests, under one day.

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
| The row wants the head woken whenever a run it waits on is continued. Only a head that declared the wait is woken. | pending |
| The row wants the question closed with the outcome. The head does it, guided by its skill; no code does. | pending |
| The row says "resumed or settled". The wake comes when the run has a new result: not when it starts, and not after a resume that did nothing. | pending |
| The wait belongs to a phase of a running plan. A head with no plan (a shaper, the supervisor) cannot declare one. | pending |

### Split

One release, one phase: the parts are small and none is useful alone. Nothing outside the worktree changes before the land.

## Owner questions

- The approval question of this plan. The first one, `q-kzqfvbmcm6`, was withdrawn when the owner chose option A.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

- `supervision.rs`, its tests, the supervision spec and the supervisor pages are also in `261229-1159` and `261229-1144` (ready), and the wiring in `261228-2356` (running). None must come first; merge main before the verify.
- An older release does not read a run id in `lifts`: such a phase stays parked there until somebody sets it ready.

Revert the merge commit, then set ready, or park again, the phases parked on a run.
