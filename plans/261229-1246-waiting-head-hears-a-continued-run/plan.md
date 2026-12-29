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
  - packages/questions/rust/src/store.rs
  - packages/questions/contracts/question-event-streams.v1.json
  - packages/questions/rust/tests/store_usecases.rs
  - packages/questions/rust/tests/ledger_log.rs
  - packages/supervision/rust/src/continued.rs
  - packages/supervision/rust/src/lib.rs
  - packages/supervision/rust/tests/continued.rs
  - packages/supervision/rust/tests/all.rs
  - packages/supervision/rust/tests/definitions.rs
  - core/questions/definitions/question-answered.query.json
  - apps/fgos/src/wiring/kept_rules.rs
  - apps/fgos/src/wiring/metrics_sources.rs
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

Mode: high-risk. Flags: existing covered behavior (who may close an owner question, when a wait is over), the fold rule of a stored record, more than one component.
A smaller lane is not honest: an owner question gets a new closer. `impact-analysis: full` by the gate, not used: callers were found with `rg`.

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
   its holder is dead). A run is *continued with a result* when that generation is 2 or later, is over, and `settledAt` is not older than its
   acquisition. The outcome and the refusal codes come from `unit-summary.json`. A drive that is over with no newer settlement did nothing: the
   resume was refused after it took control (for example without the `--reason` a wrong brief needs), was cancelled, or died.
2. *When it looks.* A run whose newest generation was acquired in the last 24 hours starts the rule. Every other run a question
   names is read by its id, whatever its age. Of 1481 unit runs here 5 were ever continued, so this costs little and mails almost nothing.
3. *The question first.* An option asks for a run when its `does` text holds `--resume` and a well-formed unit run id; the other fields only
   describe. A question is done when every run some one option asks for was continued with a result after the question was asked, and no run it names is
   being driven now. It is closed as `cancelled`, `by: keeper`, with run, outcome and refusal code as the reason. No answer is written, because the
   owner recorded none. **After a drive that did nothing the question stays open**, since the command is still needed.
4. *Then the heads.* Who waits is the lead of the run's running plan, and the head of each question that names the run and is open, defaulted or
   closed by the keeper since this generation began, when it was asked on this machine. One event `run-continued`, with the run id as its subject, per run, generation and *intended* role. The
   supervisor is only the fallback of that same event, so a lead that ends later raises no second one. A plan placed on another machine is skipped.
   A drive that did nothing is told only when a question names the run; otherwise a head would be told of its own `--abort-sync`.
5. *Woken, not only mailed.* `mailbox send` succeeds even when it dropped the wake (quota, refused typing). The event is closed only when the
   answer's `path` says pushed or typed, or when the pane's raw state is `working`, where the mail is read at the next tool call; a pane
   `blocked` on a dialog does not count. Once a head was reached in a keeper run, its later mails of that run count as reached too. Else the event stays open for the supervisor.
6. *One meaning of "over".* A question the keeper closed this way counts as over in both places that read it: a parked phase's `lifts`
   (`HostLiftFacts`) and a record's wait on a person (`answered`). A question a head cancelled still does not.
7. *An answer wins.* In the question fold a close by the keeper never beats the owner's answer, whichever comes first. Today a cancel that sorts
   first drops the answer, and one that sorts later overrides it. A head's own cancel keeps today's rule.
   The `question-answered` detection skips every question with a cancel record, so it must stop counting the keeper's, or the asker never hears that answer. On one machine the
   doors still refuse an answer to a question already closed, visibly to the person who gives it.

If the process dies between the close and the raise, the next run finds the run and, through the closed question, its asker. If it dies after the
raise and before the mail, the event is open and the supervisor gets it. If the close fails, nothing is raised for that run and the next run tries again.

**Prior art.** `git log -S` finds no earlier rule of this kind. Reused: `park::wake_lifted`, `queue.raise` dedupe, `mailbox send --wake` and the
idle-mail nudge behind it, `apply_due_defaults` (how the keeper writes to the question store; its log opener is tied to `watcher.questionDefaultAfterMinutes`, which this rule must not be), `list_generations` and `inspect_run_control`.

**Rejected.**

- *Send the mail from `fgos run` when it settles.* Quicker, but Execution would have to know plans, leads and questions, and a killed process says nothing.
- *Record the owner's answer as the option whose command ran.* It would be a decision the owner did not record.
- *A new field in the question that names the run.* Askers already write the command; an older release would skip a question with an unknown field.
- *Plan `p-uakc3mczcz` here too* (a head may send `--resume` itself). It needs a new permission. See Owner questions.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A question that still needs the owner is closed | high | unit cases: a resume refused for a missing `--reason`, one cancelled, one that died; one of two commands run; a run still driven; one continued before the ask; the command only in `harm`; a consent question; malformed ids |
| The owner's answer is lost to the close | high | fold cases in both orders; kept state rebuilt after the rule version changes |
| A parked phase never lifts, or lifts on any cancelled question | medium | a case each: closed by the keeper, cancelled by a head |
| The same run wakes twice | medium | two keeper runs, the lead live and then gone: one event; a third generation, one more |
| The wake is dropped and nobody knows | high | the real-host test with an idle pane; a case per `path` answer |
| Every keeper run gets slower | low | the lap `runs-continued` in `keeper run --json`, reported by the lead |

## Acceptance criteria

1. [core] A run of a running plan that was continued by anyone and is over wakes the plan's live lead once, with the run id, the outcome and the refusal code; with no live lead the event stays for the supervisor. `cargo test -p fgos-supervision continued`.
2. [core] An open or defaulted question that asked for `fgos run --resume <id>` is closed with the outcome once the runs one option asks for were continued with a result after the ask, and stays open after a resume that did nothing; its live asker is told in both cases; an owner's answer is never lost to the close. `cargo test -p fgos-supervision continued` and `cargo test -p fgos-questions`.
3. [core] An idle head gets the wake: with an idle pane and a running ticket, one keeper run types the wake line and the next types nothing; a wake that did not reach it leaves the event open. `cargo test -p fgos --test supervision_verbs continued`.
4. [core] A phase parked on a question closed this way is lifted, and the wait of a record on it is over; neither happens when a head cancelled it. `cargo test -p fgos --test supervision_verbs continued` for the phase, `cargo test -p fgos-questions` for the shared rule.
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
| 1 | [Tell the waiting head and close the question](phase-01-tell-the-waiting-head.md) | - | `packages/execution/rust/src/record_facts.rs`, `packages/execution/rust/tests/record_facts.rs`, `packages/questions/rust/src/usecase.rs`, `packages/questions/rust/src/store.rs`, `packages/questions/contracts/question-event-streams.v1.json`, `packages/questions/rust/tests/store_usecases.rs`, `packages/questions/rust/tests/ledger_log.rs`, `packages/supervision/rust/src/continued.rs`, `packages/supervision/rust/src/lib.rs`, `packages/supervision/rust/tests/continued.rs`, `packages/supervision/rust/tests/all.rs`, `packages/supervision/rust/tests/definitions.rs`, `core/questions/definitions/question-answered.query.json`, `apps/fgos/src/wiring/kept_rules.rs`, `apps/fgos/src/wiring/metrics_sources.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/skills/fgos-supervisor/SKILL.md`, `core/skills/fgos-supervisor/references/plans-and-releases.md`, `core/skills/fgos-workflow/references/leading-a-plan.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `docs/platform/supervision/spec.md`, `docs/platform/questions/spec.md`, `changelog.d/261229-1246-waiting-head-hears-a-continued-run.md` | 1 | draft |

Estimate: about 350 lines of source and 450 of tests, about one and a half days.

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
| The row says "resumed or settled by anyone". The head is told when the continued run ends, not when it starts. A run that somebody else started new and that ends in its first drive tells nobody, and a resume refused before it takes control (another terminal drives it) leaves no record to tell. Nor is a run told that ended while the keeper was stopped for more than a day. | pending |
| The row wants the outcome and the refusal code. A resume that did nothing leaves neither on disk: the message says so, and only a head whose question named the run gets it. | pending |
| The row says "the question that asked for that command is closed". It stays open after a resume that did nothing, and when it asks for consent (a `boundary`, a gate, an `approve-end-state`). | pending |
| A question is closed because its command was run, even when the same option also held another decision. The message tells the asker to ask again if so. | pending |
| With no live lead, or a wake that did not reach it, the supervisor is told instead. An asker on another machine is not mailed. | pending |
| Only `fgos run --resume <id>` is recognised; another command leaves no record that names it. | pending |

### Split

One release, one phase: the parts are small and none is useful alone. Nothing outside the worktree changes before the land.

## Owner questions

- The approval question of this plan. It also offers to plan `p-uakc3mczcz` together with this row: a mail from another agent says the owner wants
  that, but `q-2xzfcmlqhx`, answered the same day, gives the two rows their own plans.

## Reality check

Reader: two fresh agents that did not write the plan: a reader on the first draft, a red team on the first and the second. The last eight rows follow the red team's proposals and were not read again.
Worst case: one option asks for a command and for another decision; somebody runs the command, the question closes, and the asker, told to ask again, does not. In the first draft it was a refused resume that closed the question with nothing done.
Not checked: no test was run and nothing was reproduced. How often the shared wake quota of senders without a head is used up, a typed wake on a live idle head with a running ticket, and how an older release on the other machine reads the new fold rule.

| finding | disposition |
|---|---|
| A resume that was refused or did nothing closes the question; 2 of the 5 continued runs on disk have no newer settlement | accepted: Approach 1 and 3, criterion 2 |
| An option that only mentions the command closes the question | accepted: only `does` is read; the remaining case is under Beyond the rule |
| The owner's answer can be lost, and the risk text was wrong | accepted: Approach 7, `store.rs` in the footprint |
| A recorded mail is not a wake, and the nudge skips a head with a running ticket | accepted: Approach 5 |
| The event id changes when the lead goes away | accepted: keyed by the intended role |
| A question or a plan of another machine | accepted: Approach 4. The question is still closed here, because only this machine has the run |
| After a crash the asker is lost | accepted: askers are read from questions the keeper closed too |
| A head is told of its own act | accepted: only a question is told of a drive that did nothing. A lead whose own workflow continues a run may get one extra mail |
| The close depends on the switch for question defaults | accepted: phase step 4 |
| A second reader of "question over" was missed | accepted: Approach 6 |
| The 24-hour window hides the other run of a two-command option | accepted: read by id |
| Count the window from the release | rejected: the longest first drive on disk is 1.95 hours, and a dead driver has no release |
| Narrowings of the row were not listed | accepted: Beyond the rule |
| Shared files with other plans | accepted: Risks |
| 5526 counted all directories, not unit runs | accepted: 1481 |
| Test helpers, test names and the working directory of the mail | accepted: phase inputs and steps 4 and 6 |
| The revert leaves phases parked | accepted: Risks |
| A run that settles is told just before its case is updated | accepted: the text names the summary file, not the case. Plan 261229-1157 reverses that order |
| An answer that beats the keeper's close is never announced, because the detection query drops it | accepted: Approach 7, the query in the footprint |
| The running fold version is in `kept_rules.rs`; if it differs from the contract the store does not open | accepted: footprint, phase step 2 |
| A pane blocked on a dialog counts as working | accepted: Approach 5 |
| A second mail in the same run looks undelivered | accepted: Approach 5 |
| A question closed long ago draws later wakes | accepted: Approach 4 |
| The doors still refuse an answer after the close | accepted: stated in Approach 7 and the questions spec |
| No live source makes a record wait on a person | accepted: criterion 4 proves that part in the crate |
| `261228-2356` also holds the questions crate; the log offers no conditional append | accepted: Risks; the sentence is gone from the phase |

## Risks and rollback

- `supervision.rs`, its tests and the supervision spec are also in `261229-1159` and `261229-1144` (both ready), and the wiring and `packages/questions/rust` in `261228-2356` (running). None must come first; merge main before the verify.
- The question fold changes its rule. Until both machines run this release they can show such a question differently for a while; no event is lost.
- An agent that writes a run id into its own question can only get its own question closed.

Revert the merge commit. Questions already closed stay closed. An older release does not lift a phase parked on one: set those phases ready or park them again.
