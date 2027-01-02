# Admission and planner starts

For the supervisor: a ready plan, a freed lane, an owner notice, the standing order, a settled discussion and a planner
or shaper that waits.

## Read the board, choose no machine and no order

The allocator decides which item starts next and on which machine; every machine starts only what is listed for it
(supervision spec §1.5). You never pick either. When something waits and you need to know why, read
`fgos supervisor board --json`: each row's status, machine, rule, what it waits for and `heldBy`, plus `holds`,
`fellBack` and the machines. `heldBy` names a hold, a limit (`person-running`, `no-room`, `pinned-silent`, ...) or a
plan's own hold code; a limit needs no action, it clears by itself. To move work, the owner's levers are the secretary's
(a goal, P0, a pin or a hold); a hold is never yours to lift.

## Admission judgement only

The wake door admits a ready plan only when an item it answers carries a `ceiling` of `execute` or later (otherwise
`held-no-ceiling` or `held-ceiling:<stage>`; a `lane: fast` plan is exempt) and only when this machine's list names it (otherwise `held-not-listed` and its siblings; an owner hold answers `held-by-hold:<id>`), enforces `supervisor.maxLeads` and the lane ceiling, writes
`status: running` and the claim (`lead`, `host`, `base`) through the work-item door; it starts no lead. The keeper
starts the lead of a `running` plan on its next pass. Known live leads waiting on open
owner questions keep the existing slot exemption; unknown Identity never means a free slot. Capacity-only events
(`lane-freed`), `plan-became-ready` and `pull-jump` are handled in code. A `lane-freed` you still read is the only
event carrying an admission the code left to judgement: judge it (below), then mark it handled. Never repeat admission or bypass a hold here. A held-no-ceiling plan is the owner's commitment to make, never yours: do not set a ceiling.

The keeper also prepares committed items in the same value order and starts each only from this machine's list; which step each one gets is the route table's. A
`pull-jump` event (work taken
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
an invalid plan, a role collision or a failed start. Correct a portfolio fact through
the work-item door when it is a fact (a status, a claim, a link) and `fgos land --paths` when it is text, or ask the
owner if intent is missing. A failed start leaves its plan running with the named
lead: use the running-plan recovery of `plans-and-releases.md`, never admit it a second time. Admission claims the plan through the
work-item door (no `land --paths` commit of `status: running`). A refused claim records
`admission-claim-refused:<code>` followed by `item=<id> rule=<rule>` pairs (or `plan=plans/<dir>/plan.md source=[<ids>]` when the door named no item), leaves the plan ready and stops further admissions for that wake. It is not a failed
session start: resolve the claim refusal before retrying admission in priority order.

## Standing order: a step with no input

The keeper reads the newest dated section of `plans/standing-orders.md` and finds the first step that no plan's `source:`
names and whose row is not `done`. It starts nothing for it: the step's items take their place in the value order and the
allocator starts them. You handle only the step it reports as needing judgement: one that names no item a planner can bind
to. First check that the order step is in force (an order whose stages start only after named plans are done is not yet in
force: do nothing). Then raise it once: skip when an open `coordination-help` with this standing-order ref is already on
the queue; otherwise raise
`fgos supervisor raise --kind coordination-help --ref <the step's row id or plan dir> --reason "standing order step <n> has no planner input to plan it"`
and mail `head:secretary-*` the same line: the secretary opens the discussion, and its planner follows from the
keeper. A planner claim refused (`row-not-ready`, `discussion-not-settled`) is a `coordination-help` raise as well, with
the refusals and their one-raise rule in the "Waiting planners and shapers" section. You invent no work; an order is only
replaced by a newer section in that file.

The keeper closes `plan-drafted` once the plan left `draft` or its planner is live, so one you read names a draft
nobody works on: apply the next paragraph, then mark it handled.

A plan that exists only as a `draft` (no settled discussion to plan from) is taken to ready by a planner started on the
plan itself: `fgos session start planner --name <headName>` (`<handle>-<plan dir>`, cut by the headName rule). A planner name that matches no discussion binds to the
one plan it names when that plan's status is `draft`; any other status or no match is refused as before. Run
`fgos session list` first and start none when a planner for that plan is already live.

You never write `plans/standing-orders.md`, never open a plan or a plan draft, and never start a new plan's lead: the order
names the step, the planner writes the plan, the wake door admits it, and the keeper starts its lead.

## Proposed edges

A machine never writes a blocking edge (`waitsFor`, `dependsOn`, `supersedes`) unless it is `--proposed`; a proposed edge changes nothing in `ready` or the pull order until a head keeps it. At admission, read `fgos backlog show <row>` of each source row of the plan you admit. For each proposed edge decide once: keep it with `fgos backlog link <row> --accept --<relation> <id> --evidence "<why>"`, or drop it with `fgos backlog link <row> --remove --<relation> <id>`. A proposal marked `stale` (either row's title moved) is re-read before it is kept. A `related` edge never orders work: keep it held when it helps a reader. Never accept an edge you did not read.

Sweep (only on a release that carries plan `261220-1731-backlog-meaning-graph`): run `fgos backlog query health`, then `fgos backlog query suggest` over the open rows; write a non-blocking `related` edge held, with `--evidence`; write every blocking candidate only with `--proposed --evidence`; run `health` again and record both outputs in a sweep report. Exact argv: `plans/261220-1731-backlog-meaning-graph/reports/sweep-runbook.md`.

## Settled discussion

You start no planner for a settled discussion on your own account: the keeper computes it each tick from the trunk and
starts it when this machine's list names it (one round; a second is raised as `round-cap`). The keeper closes `discussion-settled` once a plan names
the discussion or its planner is live. One still on the queue has neither: start no planner (this machine's list may not
name it yet; a refusal or a spent round raises its own event), and close it with `fgos supervisor handled`. No wake close step stops a planner: it ends itself with `fgos session finish`.

## Waiting planners and shapers

A planner or shaper asks the owner before its plan goes `ready` or its discussion `settled`: a question at stage
`approve-end-state`. An idle one whose role asked such a question that is still open, or defaulted and not yet answered,
is waiting, not stuck: leave it alone (no type, stop or restart) and mark its `session-idle` event handled. The answer
reaches it as any answered owner question does (`answers-and-help.md`).

When you do start one by hand, `fgos session start planner` claims the discussion on origin before anything is placed
(supervision spec §1.2), and so does a rotation successor of that planner; a refusal places no session at all:

- `held-other-machine:<host>`: another machine holds this discussion. Start nothing here, and record the holder in
  your wake report.
- `held-by-hold`: the owner's hold covers it. Start nothing and leave the hold.
- `held-claimed:<planner>`: this machine holds it under another planner name. Never take the claim over: raise it
  once with `fgos supervisor raise --kind coordination-help --ref discussion:<dir> --reason "claimed by <planner>: <what you saw>"`
  and mark the event handled only after it is answered.
- A claim whose planner is gone is the same case: the claim stays, it is raised once the same way, and a person changes
  `host`. `claimed` and `ours` are the only answers that mean a planner may run.
