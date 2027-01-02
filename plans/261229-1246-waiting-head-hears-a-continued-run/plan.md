---
contract: plan-v1
title: "A head can declare that it waits for a unit run, and is woken with the result when somebody continued it"
status: ready
blockedBy: []
footprint:
  - plans/261229-1246-waiting-head-hears-a-continued-run/**
  - packages/work-item/rust/src/model/lifts.rs
  - packages/work-item/rust/tests/model/artifact.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/work-item/contracts/work-item-refusals.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/execution/rust/src/record_facts.rs
  - packages/execution/rust/tests/record_facts.rs
  - packages/supervision/rust/src/park.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/park.rs
  - packages/supervision/rust/tests/portfolio.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/skills/_shared/plan-contract.md
  - core/skills/fgos-workflow/references/leading-a-plan.md
  - core/skills/fgos-supervisor/references/plans-and-releases.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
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
`--lifts`. When somebody continued that run and it stopped, the head is woken, idle or not, with the run, its outcome and the refusal code. What to do next, closing the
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
| Was the named run continued since the park and has it stopped; what does its record say | code | a fact |
| Deliver it to the plan's lead and wake it; leave it for the supervisor when no lead was reached | code | delivery, the existing `park-lifted` |
| Declare the wait, and when | skill | the agent knows what it waits for |
| Close the question, set the phase ready, ask again | skill | depends on the situation |

1. *One more form in `--lifts`.* `unit-run-<digits>-<hex>` joins `q-`, plan and row ids in `lift_conditions`, the one grammar the door and the keeper share.
2. *When it is over.* Nobody drives the run, and it was settled, taken up again or released (its newest generation) after the park. That covers a result, and a resume that was
   refused after it took control, was cancelled or died: code reports what the record says and does not judge whether it was enough. A run whose directory is not on
   this machine (mistyped, pruned, run elsewhere) ends the wait with the fact "no record here"; an unreadable one does not. The instant of the park is the `at` of the
   event that parked the phase, read from the record as `reopened_at` in `backlog_host.rs` does, only when a `lifts` names a run. A record's version is a free-text key, so it is not used. With no readable instant the wait goes on.
3. *What the message says.* Only facts: the address, what `lifts` named, and per run the id, outcome or "continued, no result", refusal codes and the summary file. The advice in
   today's text ("then set the phase ready or park it again") moves to the skill. Only ids and lowercase slugs are copied, since a worker can author the summary.
   The event id gets the park instant when a run is named, so parking again on the same run wakes again.
4. *Woken, not only mailed.* `mailbox send` succeeds even when it dropped the wake. The event is closed when the answer's `path` says pushed or
   typed, when the pane's raw state is `working`, or when the same head was already reached in this keeper run. Otherwise it stays open for the supervisor, whose page then says: a live lead only
   has to be woken, do not set its phase yourself. This holds for every parked wait.
5. *Guidance.* When you need somebody to continue a run:
   - park the phase with `--lifts <unitRunId>`, then ask, with the exact command (`--reason` included) in the option. The other phases go on;
   - after parking, read the run's `unit-summary.json` once: a result newer than the one you acted on is what you wait for, so do not wait. No such file means that
     somebody took the run up: see whether it is still driven;
   - name the run, not the question. Give the question a `default` and a `deadline`: a resume refused before it takes control leaves no record;
   - when woken, read the result and decide; if you still wait for the run, park the phase again, or the next resume is silent. Otherwise close the question: `ack` it if it was answered, else `fgos questions cancel <id> --reason "<outcome>"`.
     A question another head asked is refused `not-asker`; name it in a `coordination-help`.
   The supervisor closes such a question, its own included, in the drain step it already runs on every wake.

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
| A wait ends too early | high | cases: still driven, settled before the park, one of two joined runs, a later fact on the phase |
| A wait never ends | high | cases: a resume cancelled or killed, which leaves no `settledAt`; no run directory; the incident's two runs with their real times |
| A head parks after the result | medium | guidance; the replay with a park at 09:42 shows that code does not end this wait |
| The wake is dropped and nobody knows | medium | a case per `path` answer, and for a pane `blocked` on a dialog |
| An agent forgets to declare | accepted | guidance only, chosen by the owner |

## Acceptance criteria

1. [core] `fgos backlog set plan:<dir>#phase-<id> --status parked --lifts <unitRunId>` is recorded, alone or joined with other ids; a malformed run id is refused `lifts-not-checkable`. `cargo test -p fgos-work-item` and `cargo test -p fgos --test all backlog_door_schema`.
2. [core] The wait is over once nobody drives the run and it was settled, taken up again or released after the park, whoever did it, also when the resume was cancelled or died; a run with no record here ends it with that fact. `cargo test -p fgos-execution record_facts` and `cargo test -p fgos-supervision park`.
3. [core] The plan's live lead is woken once with the run, its outcome and the refusal code, also when idle with a running ticket; a wake that did not reach it leaves the event for the supervisor. `cargo test -p fgos --test supervision_verbs parked_on_a_run`.
4. [core] The skills say when to declare the wait and that the head closes the question with the outcome (the supervisor when it asked it), no text about `lifts` contradicts the new form, and both specs name the new form: `leading-a-plan.md`, `plan-contract.md`, the supervisor's skill and pages, the secretary's skill, `docs/platform/work-state/spec.md`, `docs/platform/supervision/spec.md`.

## Non-goals

- Closing or answering an owner question by code.
- Letting a head send `fgos run --resume` itself (`p-uakc3mczcz`), and answers to an asker on another machine (`p-e5vp5rab62`).
- Keeping the seats of a continued run (`261229-1157-resume-keeps-seat-across-drivers`). Neither plan waits for the other.
- Making planners apply the rule "Process stays out of code" (`p-njevxu5rur`).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A run id as a `lifts` condition | work-item | the existing grammar in `lifts.rs` |
| Read whether a run was settled, taken up or released after an instant | execution-core | beside `unit_controller_held` in `record_facts.rs` |
| The run's facts in the wake, and when a wake counts | supervision | the existing `park.rs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Wait for a run with `--lifts`](phase-01-wait-for-a-run.md) | - | `packages/work-item/rust/src/model/lifts.rs`, `packages/work-item/rust/tests/model/artifact.rs`, `packages/work-item/contracts/backlog-door.v1.json`, `packages/work-item/contracts/work-item-refusals.v1.json`, `packages/host-runtime/contracts/command-manifest.json`, `packages/execution/rust/src/record_facts.rs`, `packages/execution/rust/tests/record_facts.rs`, `packages/supervision/rust/src/park.rs`, `packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/park.rs`, `packages/supervision/rust/tests/portfolio.rs`, `apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/skills/_shared/plan-contract.md`, `core/skills/fgos-workflow/references/leading-a-plan.md`, `core/skills/fgos-supervisor/SKILL.md`, `core/skills/fgos-secretary/SKILL.md`, `core/skills/fgos-supervisor/references/plans-and-releases.md`, `core/skills/fgos-supervisor/references/answers-and-help.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `docs/platform/work-state/spec.md`, `docs/platform/supervision/spec.md`, `changelog.d/261229-1246-waiting-head-hears-a-continued-run.md` | 1 | draft |

Estimate: about 220 lines of source and 300 of tests, about one day.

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
| The row wants the head woken whenever a run it waits on is continued. Only a head that declared the wait is woken. | q-llh5vvzct2 |
| The row wants the question closed with the outcome. The head does it, guided by its skill; no code does. | q-llh5vvzct2 |
| The row says "resumed or settled". The wake comes when the continued run has stopped, not when it starts. A resume refused before it takes control leaves no record, so nobody is told. | q-llh5vvzct2 |
| A head that parks after the run already stopped is not woken; its skill tells it to read the run. Nor is one whose run was taken up before the park and whose process was then killed. | q-llh5vvzct2 |
| A question that another head asked stays open until the supervisor's next wake closes it. | q-llh5vvzct2 |
| The wait belongs to a phase of a running plan. A head with no plan (a shaper, the supervisor) cannot declare one. | q-llh5vvzct2 |

### Split

One release, one phase: the parts are small and none is useful alone. Nothing outside the worktree changes before the land.

## Owner questions

- `q-llh5vvzct2`: "Duyệt: cho agent tự khai \"tôi đang chờ lượt chạy này\" để được báo khi có người chạy tiếp xong?" Answered 2026-12-29: Approve. It covers
  the items under Beyond the rule. The first one, `q-kzqfvbmcm6`, was withdrawn when the owner chose option A.

## Reality check

Reader: two fresh agents that did not write the plan, a reader and a red team, on the first draft of this design; the reader also read the corrected plan and found nothing that blocks approval. Its last six remarks were taken in and not read again. (The red team had also broken the design the owner dropped.)
Worst case: the head forgets to declare the wait, or parks after the run stopped without reading it, or a resume taken up before the park is killed. Nothing wakes it, as in the incident, until its question defaults or a person notices.
Not checked: no test was run and nothing was reproduced; a typed wake on a live idle head; how often a lead holds unread wakes; that `fgos coding verify` is allowed to a real lead session (`domains/coding/pack.yaml` says so).

| finding | disposition |
|---|---|
| A cancelled or dead resume leaves no `settledAt`, so the wait would never end | accepted: Approach 2 |
| The park instant cannot come from the record's version | accepted: the event's `at`, Approach 2. Not kept on the artifact, which would change stored rows |
| A park after the result waits for good | accepted: Approach 5 and Beyond the rule |
| A run with no directory here had no defined end | accepted: Approach 2 |
| A resume refused for good leaves no record | accepted: a default and a deadline on the question, Approach 5 |
| The manifest repeats the `--lifts` text; the secretary's and the supervisor's skill also name it | accepted: footprint |
| The lead may not close a question the supervisor asked, and the supervisor's text forbade it too | accepted: Approach 5, phase step 6 |
| Closing an answered question would override the answer | accepted: `ack` it |
| The message told the head what to do next, and code judged which resume counts | accepted: Approach 2 and 3 |
| The close rule leaves needless open events, and two heads may act on one phase | accepted: Approach 4 |
| The parking text contradicts the new guidance in several places | accepted: phase step 6 names them |
| Narrowings of the row were not all listed | accepted: Beyond the rule |
| `261228-2356` holds more shared files than named | accepted: Risks |
| A run taken up before the park and cancelled after it never ends the wait | accepted: a release counts too; a killed one is under Beyond the rule |
| A head that keeps waiting is not woken again; the read after the park misses a missing summary; no rule for an unreadable instant | accepted: Approach 2 and 5 |
| Who is told is a decision in code | rejected: it is delivery along the plan's recorded lead, it exists today, and the plan's table names it |

## Risks and rollback

- `supervision.rs`, its tests, the supervision spec and the supervisor pages are also in `261229-1159` and `261229-1144` (ready), and `261228-2356` (running) holds the work-item crate and contracts, the command manifest, `portfolio.rs`, the supervision tests and the wiring. None must come first; merge main before the verify.
- An older release does not read a run id in `lifts`: such a phase stays parked there until somebody sets it ready.

Revert the merge commit, then set ready, or park again, the phases parked on a run.
