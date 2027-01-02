# Answered questions, help requests and going on site

For the supervisor: an answered or defaulted question, a help request, a due coach and any session you read or type into.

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
   of one wake.

Event `question-defaulted`: a question reached its deadline and the watcher applied its stated default. Resume the
asker exactly as for `question-answered` (the same four steps); the asker goes on with the default, and a later owner
answer still reaches it the same way.

## Coach due

Event `coach-due`: the watcher found friction for the learning loop and the keeper found no coach live or started
since. Unless a `head:coach-` role is live, run
`fgos session start coach --name <project handle>`; then `fgos supervisor handled <event id>`. Once the coach's report
is on main, stop it with `fgos session stop coach --name <name> --reason "report landed"`. A `coordination-help` event
whose reason starts `coach finding:` goes to the secretary's backlog route like any other help event: open its row
with `fgos backlog add` naming the report, or mail the secretary when the row needs the owner's own wording (the skill's Reports). An owner question it needs takes the five-part form of `../../_shared/owner-communication.md#decision-question`.

## Observer

A `coordination-help` event whose reason starts `observer finished:` asks only to be stopped. Check that the report it
names is on main and that no ledger under `.fgos/observe/private/observer/` has a header saying `state: open`, then run
`fgos session stop observer --name <project handle> --reason "report landed"` and `fgos supervisor handled <event id>`.
Do nothing else with the report. A report that is not on main: leave the head running and the event open. An open ledger
means a new watch was asked for meanwhile: leave the head running and mark the event handled.

An event `needs-judgement` about `idle-nudge` for `head:observer-*` means nothing wakes it any more. First look for a
ledger whose header says `state: open` under `.fgos/observe/private/observer/`. With one, run
`fgos session stop observer --name <project handle> --reason "not waking"`, then
`fgos session start observer --name <project handle>`: the watch goes on in the same ledger. With none open, only stop
it and start nothing. Either way mark the event handled.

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

A help request that needs a head or a fact on another of the owner's machines is answered with `fgos fleet`
(`docs/platform/fleet-coordination/spec.md`): `fgos fleet ask <machine> <query>` to look, `fgos fleet start|stop
<machine> --persona <p> --name <n>` to start or stop a head there; `<machine>` is the machine id, not an alias. A start
or stop answers a `ticket`; follow the reply's `readTicket` to learn how it ended, and send no second order for one
already taken. A refusal is final: report its word (`commands-off` is the owner's switch on that machine), never work
around it.

## On site and the drone

- `fgos session read` reads the recent screen of a session read-only, to see what a stuck or silent session is doing.
- `fgos session type` types a line into a pane and submits it (`--no-enter` only types, answering `held`), only when an open coordination or drone event names that session (refused
  `target-not-stuck` otherwise).
- `fgos watcher tune` changes the drone's definition within config bounds.
- `fgos supervisor raise` puts a coordination event on the queue; `fgos metrics record` records coordination evidence
  and `fgos metrics prune` clears settled evidence.
- `fgos run` is for one urgent chore only, never plan work (a lead's).
- An urgent item is never given to a busy lead; it waits for a free lane (`docs/platform/supervision/spec.md`, section 1.2). There is no yield: stopping a lead frees no lane.
- Reach a session by mailbox (`../../_shared/head-mail.md`), SendMessage (peers), or, for a stuck one, the pane.
- Work your confinement refuses (an account probe, a full-suite run, a host build, a read of a private store) goes to
  the unconfined `lead:SUPERVISOR` session on the same machine: find it with `fgos identity resolve lead:SUPERVISOR`
  and send one `fgos mailbox send --to lead:SUPERVISOR "<event, exact command, where to put the result>"` (`--wake` for
  an idle session; answers and refusals in `../../_shared/head-mail.md`); record the delivery answer in your wake report
  and leave the event open until the result is back. Never leave such an event unanswered for a second wake. When the
  send is refused or no `lead:SUPERVISOR` is live, ask the owner once with `fgos questions ask`.
