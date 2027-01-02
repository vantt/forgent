# Running plans, done plans and releases

For the supervisor: every running plan of a wake, a lead event, a done plan and the release after a land.

## Running plans

You may widen any `ready` or `running` plan with `fgos supervisor widen <plan-dir> --phase <id> --path <p> [--path <p> ...] --criterion <n>` for an approved acceptance criterion (supervision spec §4.2); the lead uses the same verb for its own plan only, and overlap is advice, not a hold. A wrong widen still waiting is taken back with `--withdraw` in place of `--criterion` (`fgos supervisor widen <plan-dir> --phase <id> --path <p> --withdraw`), for any plan at any status. A checkpoint warning that names a held widen goes to that plan's lead; when the plan has no live lead, you withdraw it yourself.

A `running` plan whose row carries `parked` (every remaining phase is `parked`, each with its `reason` and `lifts`) is not
a gone lead: do not restart it and the keeper starts none. Route each lifter (an owner question, another plan, a backlog row)
and leave the plan until a phase returns to `ready`. Who sets it: with a live lead (`leadLive: true`) the lead
does. With no live lead and the lifter an answered or defaulted owner question or a `done` plan, you set each parked phase back to
`ready` with `fgos backlog set plan:<dir>#phase-<id> --status ready`, once, at that checkpoint.

Event `park-lifted` (ref `plan:<dir>#phase-<id>`): everything that phase's `lifts` names is over and no live lead was
mailed. Read the outcome (the answer may say stay parked): set the phase `ready`, or park it again with the new lifter.
A `parkedSome` list on a row is the parked phases of a plan that still has other work.

A `running` plan with `leadUnnamed: true` names no lead: do not start a lead for it (one may already run), report it to the
owner, and leave it held. Restart only a `running` plan whose `leadLive` is `false` (its named `lead` role has no live
holder in this project). Handle `leadLive: false`, or an event `head-gone` or `plan-no-progress`: read the phase statuses
(`fgos backlog show plan:<dir>` and the plan directory), then restart the lead (`fgos session start lead --name <headName>`; the lead resumes from the phase
record and `fgos ticket list`), park the phases with `fgos backlog set plan:<dir>#phase-<id> --status parked --reason "<why>"
--lifts "<q-id | plan dir | row id>"`, or ask the owner. Only the supervisor
stops a lead (`fgos session stop lead --name <headName> --reason "<why>"`); a lead never does. A stop that was ordered
(by the owner or the secretary) is recorded first: park every phase not `done` with the order as its reason, or the next
restart or release goes on with the work.

Event `lead-ended` (the host read the lead's attempt as retired or ended): read the phase statuses (`fgos backlog show
plan:<dir>`) and the lead's
result (`fgos ticket list` of any ticket the plan names), record what you found in the plan, then mark the event
handled. Do not free the lane by hand: the wake close step does.

On every wake, read `fgos supervisor plans --json` and the phase statuses of all running plans (`fgos backlog show
plan:<dir>`), not only plans named by
an event. An empty queue and `leadLive: true` prove neither progress nor a real wait. For a live lead with unfinished
phases and no recorded progress, use `fgos session read head:lead-<headName>` and `fgos ticket list` for
any pending ticket named in the plan. A plan `fgos supervisor board` shows paused, or waiting for another item, is on a
verified ongoing wait: leave its lead alone, the allocator resumes it. Leave a busy lead or a genuinely running ticket alone; park an external wait with
its reason with `fgos backlog set plan:<dir>#phase-<id> --status parked --reason "<why>" --lifts "<q-id | plan dir | row id>"`. If the lead is idle without a verified ongoing wait and no open event names it, run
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

Event `session-no-result` (ref a run id): the keeper closes it when the run's Unit has a result, its plan is `done` or a
later run of the same work settled with one. One you read has none of those: read the run and the plan's phase state,
leave a Unit that is still running or a lead that is retrying it alone, else act as for a lead that makes no progress,
then mark it handled.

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

A cleanup finding (`worktree-delivered`, `branch-merged`, `worktree-abandoned`, `branch-unmerged`, `branch-remote`,
`timer-leftover`) reaches your queue only while `watcher.notifyTo` is unset: name it in your wake report, then mark it
handled.

Cleanup is not your chore. The keeper removes delivered worktrees idle for `cleanup.ttlDays` days and merged local branches, closes the cases of `done`
plans, catches the main checkout up with origin and rebuilds a missing or stale git addon of the main checkout
only; what it leaves alone it names in `.fgos/runtime/keeper/cleanup-kept.json`. A linked worktree has its own stage under its `.fgos/runtime/git-addon/`, built when `node scripts/run-tests.mjs` or
`node scripts/git-addon.mjs` runs in that worktree outside a cage; a confined head cannot write it, so a test that finds
it missing or stale runs in the pre-land verify on the host (the domain's verify command; for code `fgos coding verify --worktree <path>`). Do none of the cleanup
yourself and ask nobody for it. You keep two doors for a
main checkout that is stuck: `fgos git recover` and `fgos land --catch-up`.

## Gone observer

`session-gone` or `head-gone` for `head:observer-*`: look for a ledger whose header says `state: open` under
`.fgos/observe/private/observer/`. With one, run `fgos session start observer --name <project handle>` (it goes on in
that ledger). With none open, the watch is over: start nothing. Either way mark the event handled.

## Release

You neither run a release nor wait for one. A release happens only when somebody asks for it, and the keeper's
`release` job runs it in its own process: `fgos supervisor raise --kind release-requested --ref <plan:dir|release>
--reason "<what has to be live>"`. That request never reaches this queue, does not hold `done`, and needs no follow-up:
success is silent. A land alone asks for nothing; raise the request only when something you or the wake order names
needs the landed change in the activated release.

The event `release-failed` names a ticket (`.fgos/runtime/head-tickets/keeper/<id>.json`, its log beside it) and the
code. Read them, then raise `fgos supervisor raise --kind coordination-help` with the ticket id, the code and the
failing test names, and mark the event handled. The open requests wait for a newer trunk commit by themselves: never
run the same commit again. `recipe-irreversible` is the one case you run by hand: `fgos release run` asks the owner
with the exact apply command; read it with `fgos ticket wait <id>`.
