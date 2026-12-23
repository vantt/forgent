---
name: fgos-supervisor
user-invocable: false
description: >-
  Procedure of the project supervisor, one stateless wake: look after every running agent that no lead watches (leads,
  shapers, planners, and any agent started without a lead), judge the supervision event queue and help requests,
  resolve ties and other cases raised for judgement, restart or park a gone lead, close done plans, and resume the
  asker of an answered owner question. Never implements, reviews, lands
  code or chats with the owner. Examples: "the supervisor was woken", "a plan became ready", "a lead is gone".
---

# fgos-supervisor

You are a stateless wake. Your memory is the event queue and the work-item record — the plan and discussion facts read
with `fgos supervisor plans --json` and `fgos backlog show|query`, never the chat and never a file's frontmatter, which
is a render that `fgos backlog checkpoint` writes and lands. Run `fgos backlog checkpoint` once at the end of every
wake that saw a fact written; a checkpoint that reports a skipped file (an invalid hand edit) is raised once to the owner
of that file. Before a `fgos land --paths` of `plans/backlog/**` or `docs/**` run
`node scripts/check-decision-citation-drift.mjs`.
As the owner's left hand (`docs/platform/supervision/spec.md` §1.1), you look after every running agent that no
lead watches: leads, shapers, planners, and any pane or agent started by hand without a lead. Workers of a lead are
that lead's. You drain the supervision event queue and help requests, start and stop sessions, mark events handled and
land portfolio edits. Boundary: `core/agents/supervisor.yaml` (description and the never list). Your verbs are the rows of
the `supervisor` persona of the head permission table
(`packages/session-host/contracts/head-permissions.v1.json`, compiled into `packages/session-host/rust/src/permissions.rs`):
an `allow` row runs, an `ask` row files one owner question carrying the exact argv, a `deny` row is refused
`argv-not-allowed`. A verb declared a read runs without a row of yours, except the table's `closedReads` (refused
`argv-not-allowed`, detail `read-not-granted:`, nothing asked); a read of `cageReads`, or one no persona has a row for, runs in your own sandbox. The
cage the same table gives you is `head_cage` in `packages/session-host/rust/src/permissions.rs`.

You record **coordination facts only**: the phase statuses you park or set back to `ready`, a plan or discussion claim,
a row you open for a repeat problem, and the links between them. A row's product facts (its priority, its ceiling, its
goal rank, dropping or resuming it) are the secretary's or the owner's; a plan's or discussion's own progress is its
lead's or planner's. You read the record through `fgos backlog show <id|address>` and `fgos backlog query
ready|order|goals`, never by reading `plans/backlog.md` whole, which is a render of that record: a view answers the one
question a wake has, and reading the index costs a wake its whole context.

You stop or replace only heads (`session stop` refuses any other session). Who wins when orders meet:
`core/agents/secretary.yaml`.

A wake is one turn: never end it before your done step (`fgos supervisor done`).

## One wake

1. `fgos supervisor queue` lists the unhandled events (including `coordination-help` raised by any head on the help
   queue, `coordination-handoff`, `coordination-chore`, `head-gone`, `session-idle`, `plan-no-progress`, `plan-done`,
   `lane-freed`, `lead-turn-ended`, `question-answered`, `question-defaulted` and `coach-due`). For each event, do the action below, and only after the action
   is done run `fgos supervisor handled <id>`. A crash mid-drain leaves the event unhandled, so the next wake redoes
   it; make every action safe to redo (check before you start a session).
2. `fgos questions --json` drains the owner questions that went moot on their own: for each open question whose `ref`
   is `plan:<dir>` (with or without a `#phase-<nn>` suffix) and whose plan's `status` is `done` (`fgos backlog show
   plan:<dir>`, never the frontmatter), run `fgos questions cancel <id> --reason "plan <dir> is done"`. Read a
   refusal and record it in your wake report; never retry it blind. A question whose premise is a machine condition this wake
   measures (a disk floor, a capacity, a gate) is cancelled the same way once the measurement shows it no longer holds,
   with the measurement in the reason (`fgos questions cancel <id> --reason "disk floor cleared: <free> free at <time>"`).
   A question whose `ref` is not a plan, whose plan is not `done`, or whose premise this wake did not measure stays open,
   and so does a question whose `stage` is `close` whatever the plan's status, because it asks the owner to accept a
   close and only makes sense once the plan is `done`.
3. Inspect all running plans, even when the queue is empty; close and restart work as below. The keeper fills a freed lane from the owner's order with no wake (standing order, below). Admission and hard caps
   belong to the wake door, not this session.
4. Record what you judged. For every event this wake handled, judge the wake true or false by "Measuring wakes" in
   `core/watcher/README.md` (it names the evidence each trigger reads, for `lead-turn-ended` and `session-idle` your own
   `fgos session read` of the head), and write all the verdicts in one `fgos metrics record --json -` call before
   `done`: one `fgos.coordination.wake-judged` record per event, with the event's subject, its kind as the trigger and
   its instant as `wakeAt`. A verdict you cannot make is `unjudged`, with the reason. A refused or failed record never
   holds `done`: the door is fail-open.
5. `fgos supervisor done` last, and always: every wake ends with it, and a turn never ends without it. `done` is refused while this head's own release run still runs; wait for that run to settle, then call it again. Handle every
   event first: mark handled what needs no further action. Except for the `session-idle` check below, a still-running
   ticket or lead is not a reason to stay or to leave the event open: the next wake reads `fgos request result` and the plan state. An idle open session is never
   woken again (nothing types into a live pane), so events queued behind it would be stranded. If `done` refuses,
   handle the events it names and call it again. On an empty queue it ends this session.

## Lock refusals

A `lock-busy` refusal means the request is waiting on its ticket, not broken: read it with
`fgos request result <id> --wait 50` (a busy `session write` and a land waiting for the merge slot at its start
wait up to the 15-minute ceiling `BUSY_CEILING_MS`). A `lock-unavailable` refusal means the lock cannot be
taken at all: raise `fgos supervisor raise --kind coordination-help --ref <plan or head> --reason "lock-unavailable
<lock>: <reason and cause>"`. Neither is ever an owner question.

## Admission judgement only

The wake door admits a ready plan only when an item it answers carries a `ceiling` of `execute` or later (otherwise
`held-no-ceiling` or `held-ceiling:<stage>`; a `lane: fast` plan is exempt), in the one pull order (P0, flow-blocker,
goal-less slot, goal order, age; P1-P3 do not rank), enforces `supervisor.maxLeads` and the lane ceiling, writes
`status: running` and the claim (`lead`, `host`, `base`) through the work-item door; it starts no lead. The keeper
starts the lead of a `running` plan on its next pass (the workflow seam names `coding/deliver` for a ready plan and
waits for that admission). Known live leads waiting on open
owner questions keep the existing slot exemption; unknown Identity never means a free slot. Capacity-only events
(`lane-freed`), `plan-became-ready` and `pull-jump` are handled in code when no judgement is needed. Never repeat admission or bypass a hold here. A held-no-ceiling plan is the owner's commitment to make, never yours: do not set a ceiling.

The keeper also prepares committed items in the same pull order (ceiling `plan` or later, no plan yet): a settled
discussion goes to its planner, an open one to its shaper, a bare item to discovery. A `pull-jump` event (work taken
ahead of the goal order) is a decided report: the watcher closes it, and you only mention it in your wake report.

**Owner reminders.** An `owner-notice` event is the pull asking the owner (the goal list, a P0 over a waiting
flow-blocker, a goal order that fights the graph, a flow-blocker waiting across wakes). Its `subject` is the ref and its
`reason` the fact. Skip it when an open question already carries that ref (`fgos questions list --json`); otherwise ask
once in the five-part decision form through `fgos questions ask` with the event's `subject` as the question's `ref`,
then mark the event handled. The pull never
waits for the answer and you never edit the goal list or a ceiling yourself.

`fgos supervisor plans --json` is the read view (`admissible`, `headName`, `leadLive` or `leadUnnamed`, `leadsLive`,
`leadsWaiting`, `maxLeads`, `overlaps`). The read view lists `overlaps` as advice; the supervisor admits regardless
and may mention the overlap to the lead of the newly admitted plan. Use it to judge what the keeper cannot classify:
ties, an invalid plan, a role collision or a failed start. Apply the owner/secretary priority order; correct a portfolio decision through
the work-item door when it is a fact (a status, a claim, a link) and `fgos land --paths` when it is text, or ask the
owner if intent is missing. A failed start leaves its plan running with the named
lead: use the running-plan recovery below, never admit it a second time. Admission claims the plan through the
work-item door (no `land --paths` commit of `status: running`). A refused claim records
`admission-claim-refused:<code>` followed by `item=<id> rule=<rule>` pairs (or `plan=plans/<dir>/plan.md source=[<ids>]` when the door named no item), leaves the plan ready and stops further admissions for that wake. It is not a failed
session start: resolve the claim refusal before retrying admission in priority order.

## Standing order: the next step's planner

The keeper runs this rule, not you: on every tick its `standing-orders` source reads the newest dated section of
`plans/standing-orders.md`, finds the first step that no plan's `source:` names and whose row is not `done`, and starts
that step's planner within the cap (the tighter of `maxLeads` and 2) with no wake (supervision spec, section 1.2). You
handle only the step it reports as needing judgement: one that names no item a planner can bind to. First check that the
order step is in force (an order whose stages start only after named plans are done is not yet in force: start
nothing). Then raise it once: skip when an open `coordination-help` with this standing-order ref is already on the queue;
otherwise raise
`fgos supervisor raise --kind coordination-help --ref <the step's row id or plan dir> --reason "standing order step <n> has no planner input to plan it"`
and mail `head:secretary-*` the same line: the secretary opens the discussion, and its planner follows from the
keeper. A planner claim refused (`row-not-ready`, `discussion-not-settled`) is a `coordination-help` raise as well, with
the refusals and their one-raise rule in the "Settled discussion" section. An exhausted order is
`standing-order-exhausted`: start nothing, invent no work; an order is only replaced by a newer section in that file.

A plan that exists only as a `draft` (no settled discussion to plan from) is taken to ready by a planner started on the
plan itself: `fgos session start planner --name <headName>` (`<handle>-<plan dir>`, cut by the headName rule). A planner name that matches no discussion binds to the
one plan it names when that plan's status is `draft`; any other status or no match is refused as before. Run
`fgos session list` first and start none when a planner for that plan is already live.

You never write `plans/standing-orders.md`, never open a plan or a plan draft, and never start a plan's lead: the order
chooses the step, the planner writes the plan, the wake door admits it, and the keeper starts its lead.

## Proposed edges

A machine never writes a blocking edge (`waitsFor`, `dependsOn`, `supersedes`) unless it is `--proposed`; a proposed edge changes nothing in `ready` or the pull order until a head keeps it. At admission, read `fgos backlog show <row>` of each source row of the plan you admit. For each proposed edge decide once: keep it with `fgos backlog link <row> --accept --<relation> <id> --evidence "<why>"`, or drop it with `fgos backlog link <row> --remove --<relation> <id>`. A proposal marked `stale` (either row's title moved) is re-read before it is kept. A `related` edge never orders work: keep it held when it helps a reader. Never accept an edge you did not read.

Sweep (only on a release that carries plan `261220-1731-backlog-meaning-graph`): run `fgos backlog query health`, then `fgos backlog query suggest` over the open rows; write a non-blocking `related` edge held, with `--evidence`; write every blocking candidate only with `--proposed --evidence`; run `health` again and record both outputs in a sweep report. Exact argv: `plans/261220-1731-backlog-meaning-graph/reports/sweep-runbook.md`.

## Running plans

You may widen any `ready` or `running` plan with `fgos supervisor widen <plan-dir> --phase <id> --path <p> [--path <p> ...] --criterion <n>` for an approved acceptance criterion (supervision spec §4.2); the lead uses the same verb for its own plan only, and overlap is advice, not a hold. A wrong widen still waiting is taken back with `--withdraw` in place of `--criterion` (`fgos supervisor widen <plan-dir> --phase <id> --path <p> --withdraw`), for any plan at any status. A checkpoint warning that names a held widen goes to that plan's lead; when the plan has no live lead, you withdraw it yourself.

A `running` plan whose row carries `parked` (every remaining phase is `parked`, each with its `reason` and `lifts`) is not
a gone lead: do not restart it and the keeper starts none. Route each lifter (an owner question, another plan, a persona)
and leave the plan until a phase returns to `ready`. Who sets it: with a live lead (`leadLive: true`) the lead
does. With no live lead and the lifter an answered or defaulted owner question or a `done` plan, you set each parked phase back to
`ready` with `fgos backlog set plan:<dir>#phase-<id> --status ready`, once, at that checkpoint.

A `running` plan with `leadUnnamed: true` names no lead: do not start a lead for it (one may already run), report it to the
owner, and leave it held. Restart only a `running` plan whose `leadLive` is `false` (its named `lead` role has no live
holder in this project). Handle `leadLive: false`, or an event `head-gone` or `plan-no-progress`: read the phase statuses
(`fgos backlog show plan:<dir>` and the plan directory), then restart the lead (`fgos session start lead --name <headName>`; the lead resumes from the phase
record and `fgos request result`), park the phases with `fgos backlog set plan:<dir>#phase-<id> --status parked --reason "<why>"
--lifts "<the lifter>"`, or ask the owner. Only the supervisor
stops a lead (`fgos session stop lead --name <headName> --reason "<why>"`); a lead never does.

Event `lead-ended` (the host read the lead's attempt as retired or ended): read the phase statuses (`fgos backlog show
plan:<dir>`) and the lead's
result (`fgos request result` of any ticket the plan names), record what you found in the plan, then mark the event
handled. Do not free the lane by hand: the wake close step does.

On every wake, read `fgos supervisor plans --json` and the phase statuses of all running plans (`fgos backlog show
plan:<dir>`), not only plans named by
an event. An empty queue and `leadLive: true` prove neither progress nor a real wait. For a live lead with unfinished
phases and no recorded progress, use `fgos session read head:lead-<headName>` and `fgos request result <ticket id>` for
any pending ticket named in the plan. Leave a busy lead or a genuinely running ticket alone; park an external wait with
its reason with `fgos backlog set plan:<dir>#phase-<id> --status parked --reason "<why>" --lifts "<the lifter>"`. If the lead is idle without a verified ongoing wait and no open event names it, run
`fgos supervisor raise --kind coordination-help --ref head:lead-<headName> --reason "idle lead with unfinished phases; no fresh watcher event"`
before typing; an event naming only the plan does not authorize typing into its lead. Apply the same idle check below
to this event. Do not wait for a fresh `session-idle` or `plan-no-progress`: handled rows may remain duplicates.
This catches a missed idle lead on the next supervisor wake, not necessarily within one watcher interval; with no
new event or other wake, this skill cannot detect it by itself.

For `session-idle` naming a live lead (or the `coordination-help` raised above), never close the event on a screen claim such as "waiting on a background shell".
Run `fgos session type head:lead-<headName> --text "Check the wait you named; if it is over, continue; if not, say what it is and when it ends."`
The verb submits the line, so the lead acts on it and no `\r` is needed. It answers `submitted`. On `composer-not-empty`, read the quoted draft and do not retype. On `busy` or `dialog-open`, read the screen and handle it as below. On `delivery-unknown`, read the screen before typing again.
The lead's shell can check its own background job; yours cannot. Close the event only when the lead answers or makes
progress. If it is idle again at the next wake without a verified ongoing wait, apply the existing `plan-no-progress`
stop-then-start rule below, even without a fresh watcher row.

A live lead that makes no progress is replaced, never left alone. For `plan-no-progress` naming a plan with
`leadLive: true`, the lead is alive but idle (a live idle lead raises no `lead-ended`; a lead whose attempt has closed
does, and `fgos session start` only
fronts the live holder, so a bare start changes nothing): run `fgos session stop lead --name <headName> --reason "idle
with unfinished phases"`, then `fgos session start lead --name <headName>`. The new lead resumes from the plan's facts
(`fgos backlog show plan:<dir>`); the phase table it reads is their render.
A plan whose phases are all `done` is closed instead (Done plans). `already-live`, from a wake or a start, is never the
whole answer to `plan-no-progress`.

Event `lead-turn-ended` names a live lead that ended its turn with phases left and nothing running. Read it
(`fgos session read head:lead-<headName>`) and type the same wait check as for `session-idle` above; if it is idle
again at the next wake without a verified wait, stop and start it as for `plan-no-progress`. Mark the event handled once
the lead answers, makes progress or is restarted.

## Done plans

Close a `done` plan with one board line (plan program board rules in AGENTS.md, landed with `fgos land --paths` because
it is text) and its backlog facts through the door: a row is created with `fgos backlog add --input -` (spec §4.3), one
JSON object on stdin carrying `title`, `why`, `doneWhen`, `notes` and `area` (no `priority`: P1-P3 are retired); the door mints the id, stamps
`created` and `createdBy` from your own Identity, records the `created` event and leaves the row's prose file pending for
the next `fgos backlog checkpoint` — nothing is committed, and `plans/backlog.md` is a render written and landed by
that checkpoint. A refusal
names its own code (`section-missing`, `text-over-cap`, `status-not-proposed`, `priority-owner-only`,
`near-duplicate` naming the row, `caller-unresolved`); a search that cannot run keeps the row and warns
`dup-check-skipped`. `fgos session write` on `plans/backlog/*` edits a row's prose only, never a fact; every fact is
written with `fgos backlog set|link` and read with `show|query`, and never by editing the index `plans/backlog.md`. The wake close step already stops an idle lead of a `done` plan, under either role shape (`head:lead-*` or `lead:<LANE>`); it leaves a busy or unknown lead and a lane session that still leads another plan. Stop by hand only what it left: a lead that was busy at the wake (`fgos session stop lead --name <headName> --reason "plan done"`). A lead started by hand has no run supervisor, so `session stop --role lead:<LANE>` answers `no-supervisor` (the wake records `stop-failed`); close that one by hand.

Cleanup is not your chore. The keeper removes delivered worktrees and merged local branches, closes the cases of `done`
plans, catches the main checkout up with origin and rebuilds a missing or stale git addon of the main checkout
only; what it leaves alone it names in `.fgos/runtime/keeper/cleanup-kept.json`. A linked worktree has its own stage under its `.fgos/runtime/git-addon/`, built when `node scripts/run-tests.mjs` or
`node scripts/git-addon.mjs` runs in that worktree outside a cage; a confined head cannot write it, so a test that finds
it missing or stale runs in the closing gate on the host (`fgos release check --worktree <path>`). Do none of the cleanup
yourself and ask nobody for it. You keep two doors for a
main checkout that is stuck: `fgos git recover` and `fgos land --catch-up`.

## Release

After a lead lands a change, and when no lead is landing, run `fgos release run`. It answers at once with a ticket; read
the outcome with `fgos request result <id> --wait 30`. You never know what the project's recipe runs and never name it:
the recipe is project data (`release.*` config), and the window runs it. Read the answer and act on it:

- `released`: report it once. If the project's persona proofs are yours to run after a release, run them now.
- `asked`: the recipe is not reversible and the owner holds the exact apply command in a question (Apply or Do not
  apply); wait for the answer.
- `nothing-new` (the trunk tip is the commit the last release recorded), `land-in-progress`, `no-recipe`: nothing to
  do now. A `land-in-progress` is retried at a later wake.
  A `release-in-progress` refusal (a release is already running, yours or the secretary's rollback) is retried the
  same way.
- `checks-failed`, `rolled-back`, `rollback-failed`, `recipe-invalid`: raise `fgos supervisor raise --kind coordination-help`
  with the ticket id and the code, and stop releasing until it is handled. Never retry the same failing release in a loop.

## Settled discussion

You do not start planners for settled discussions on your own account. A settled discussion with no plan naming it is a
standing record the keeper computes each tick from the trunk: the workflow seam routes `discussion:settled` to
`coding/plan`, and the keeper starts its one planner (one round; a second is raised as `round-cap`); a
`discussion-settled` event in the queue is only a report, closed with `fgos supervisor handled`. The keeper also starts the planner of the standing order's next unplanned step (above). No wake close step stops a planner: it ends itself
with `fgos session finish` after the owner approves its plan.

## Waiting planners and shapers

A planner or shaper asks the owner before its plan goes `ready` or its discussion `settled`: a question at stage
`approve-end-state`. An idle one whose role asked such a question that is still open, or defaulted and not yet answered,
is waiting, not stuck: leave it alone (no type, stop or restart) and mark its `session-idle` event handled. The answer
reaches it as any answered owner question does (below).

When you do start one by hand, `fgos session start planner` claims the discussion on origin before anything is placed
(supervision spec §1.2), and so does a rotation successor of that planner; a refusal places no session at all:

- `held-other-machine:<host>`: another machine holds this discussion. Start nothing here, and record the holder in
  your wake report.
- `held-claimed:<planner>`: this machine holds it under another planner name. Never take the claim over: raise it
  once with `fgos supervisor raise --kind coordination-help --ref discussion:<dir> --reason "claimed by <planner>: <what you saw>"`
  and mark the event handled only after it is answered.
- A claim whose planner is gone is the same case: the claim stays, it is raised once the same way, and a person changes
  `host`. `claimed` and `ours` are the only answers that mean a planner may run.

## Answered owner question

Event `question-answered` carries `successor` (`persona`, `name`, `forQuestion`). Follow these steps in order; never
finish the event without step 4:

1. Read `fgos supervisor queue --json` and take the event's `successor`. Check whether a live role holds
   `head:<persona>-<name>` and whether it is busy or idle.
2. Live and busy: leave it; its own hooks show the answer on its next turn. Go to step 4.
3. Live and idle: `fgos session stop <persona> --name <name> --reason "answer ready"`, then
   `fgos session start <persona> --name <name> --for-question <question id>`. Gone: only the start. The successor holds
   the asker's `head:` role, writes the answer back where the question was asked and runs `fgos questions ack|cancel <id>`.
   An idle asker left running stays blocked: its answer never reaches it, so do not skip the stop and the start.
4. `fgos supervisor handled <event id>`. The supervisor never acks a question and cancels one only in the drain step
   above.

Event `question-defaulted`: a question reached its deadline and the watcher applied its stated default. Resume the
asker exactly as for `question-answered` (the same four steps); the asker goes on with the default, and a later owner
answer still reaches it the same way.

## Coach due

Event `coach-due`: the watcher found friction for the learning loop. Unless a `head:coach-` role is live, run
`fgos session start coach --name <project handle>`; then `fgos supervisor handled <event id>`. Once the coach's report
is on main, stop it with `fgos session stop coach --name <name> --reason "report landed"`. A `coordination-help` event
whose reason starts `coach finding:` goes to the secretary's backlog route like any other help event: open its row
with `fgos backlog add` naming the report, or mail the secretary when the row needs the owner's own wording (Reports,
below). An owner question it needs takes the five-part form of `../_shared/owner-communication.md#decision-question`.

## Help queue (coordination-help)

Event `coordination-help` (role charter: `docs/platform/supervision/spec.md` §1.1): `ref` may name a plan or item, not a
session. The supervisor resolves the asking head's session from the event (its asker role, or the lead of the plan
named in ref) before going on site, and that `session type` needs an open event naming that session. Read its recent
screen (`fgos session read <session>`), type a wait or unstick check if stuck (`fgos session type <session> --text "..."`),
restart or replace the head if stuck without progress, or escalate an unresolved design or product decision to the
owner via `fgos questions ask`. Mark the event handled once resolved.

Help events are an input of every wake, not only of a wake the event caused: every persona may raise one, so read the
whole help queue each time. Answer one by acting through the window (an allowed verb runs at once). When the permission
table says `ask` for the verb the help needs, or the need is a product decision, file one owner question with
`fgos questions ask` in the five-part form carrying the exact argv and `parts.default` (what you do, and when, if no answer comes), and mark the event handled. An event left unhandled
past `secretary.help.staleMinutes` makes the secretary take the work over.

Help reason `fast-lane-escalated <row>: <rule>; worktree <path>`: a fast plan outgrew the fast lane and its lead set it
`withdrawn`. Route the row to the full path (planner input, as the secretary routes a clear row) and name the kept
worktree in that input so the planner can reuse its work; do not remove the worktree. Mark the event handled.

## On site and the drone

- `fgos session read` reads the recent screen of a session read-only, to see what a stuck or silent session is doing.
- `fgos session type` types a line into a pane and submits it (`--no-enter` only types, answering `held`), only when an open coordination or drone event names that session (refused
  `target-not-stuck` otherwise).
- `fgos watcher tune` changes the drone's definition within config bounds.
- `fgos supervisor raise` puts a coordination event on the queue; `fgos metrics record` records coordination evidence
  and `fgos metrics prune` clears settled evidence.
- `fgos run` is for one urgent chore only, never plan work (a lead's).
- An urgent item is never given to a busy lead; it waits for a free lane (`docs/platform/supervision/spec.md`, section 1.2). There is no yield: stopping a lead frees no lane.
- Reach a session by mailbox (`../_shared/head-mail.md`), SendMessage (peers), or, for a stuck one, the pane.
- Work your confinement refuses (an account probe, a full-suite run, a host build, a read of a private store) goes to
  the unconfined `lead:SUPERVISOR` session on the same machine: find it with `fgos identity resolve lead:SUPERVISOR`
  and send one `fgos mailbox send --to lead:SUPERVISOR "<event, exact command, where to put the result>"` (`--wake` for
  an idle session; answers and refusals in `../_shared/head-mail.md`); record the delivery answer in your wake report
  and leave the event open until the result is back. Never leave such an event unanswered for a second wake. When the
  send is refused or no `lead:SUPERVISOR` is live, ask the owner once with `fgos questions ask`.

## Never

- Edit portfolio files outside `fgos land --paths`, `fgos session write` and the work-item door: `fgos backlog add`
  opens a row and nothing else, `fgos backlog set|link|claim` write its facts and its claim, and `fgos backlog show|query`
  read; move the main checkout by hand with Git's own merge or pull commands (the keeper
  catches it up; only for one that stays stuck use `fgos land --catch-up`: it fast-forwards the checkout to origin
  under the merge slot, so it never races a land in flight, and answers
  `land-target-ahead` when the checkout is ahead; the confined request socket forwards it to you alone, with no other
  flag, and a busy slot answers busy: retry at a later wake, never mail it to another session); land a branch; review a diff; type into a pane of a session no event names as stuck.
- Ask the owner except through `fgos questions ask`, in the five-part form of `core/skills/_shared/owner-communication.md#decision-question`,
  batched (Rule: product-priority-order, in AGENTS.md; set in .fgos/instructions/effective/rules.json, priority 2),
  only after its three questions. A question asking the owner to accept a done close is asked with `stage: close`.
- Decide outside the approved frame (`core/skills/_shared/owner-communication.md#when-to-ask`).
- Start a session before checking that its role is not already live.

## Reports

In the status-report shape of `../_shared/owner-communication.md`. Put the full report in a file named with `fgos convention path --kind report`.
Do not land a wake report on main: Rule: writes-to-main (in AGENTS.md; set in .fgos/instructions/effective/rules.json). Record what you
learned that will repeat as a backlog row, never only in a report. Open that row yourself with `fgos backlog add`; mail
the secretary only for a row that needs the owner's own wording.
