# Watcher definitions

Named Observe queries the watcher runs (`fgos metrics query --def <dir>`). Detection is these files; no code names a trigger.

- `definitions/` — raised: each answer row becomes one event. Listed in `watcher.definitions`.
- `pace/` — never raised and never listed there: `watcher-active` (a row per running plan; no row means idle),
  `watcher-overdue` and `supervisor-idle-burn` (read by the doctor row `supervision-pace`).

`since` is never written in a file; the watcher passes it.

## Row to event

| Event field | Read from the answer row |
|---|---|
| `kind`, `nextCommand` | the answer's `row` template |
| `reason` | the template's `reason`, with each `{<agg>}` placeholder (`{count}`, `{sum:<measure>}`) filled from the row's aggregate values; a placeholder whose aggregate the definition does not list stays as written, and a reason with no `{` is unchanged |
| `subject` | the group's `origin.host` when it has one (`lane-freed`), else its `subject.id` |
| `ts` | the row's bucket start when the definition buckets (`main-notes-outrun-code`), else its `min:ts` when it has one (a run of point records: `supervisor-wake-failed`, `supervisor-stuck`, the run's first record), else `max:end` (a span's end: `lane-freed`), else `max:ts` |

The id is derived from `kind|subject|ts`, so a re-run over an overlapping window gives the same id.

`main-notes-outrun-code` counts the commits the trunk took, per UTC clock hour (`bucket: hour`), from the `fgos.main.commit` records (one per first-parent commit, read from git). Its instant is the hour's start, which never moves as the window slides, so one breached hour raises one event; the definition still lists `min:ts` because every raised row must carry an aggregate instant. Its window is its own (`"window": "own"`, `since` `-1h@hour`, `until` `@hour`): the last closed clock hour, never a partial one. Every tick of the next hour judges that same hour again and finds the same group and instant, so one breached hour raises one event. A commit counts once, under the first match of: `code` (any path outside `plans/`), `plan-status` (a plan's `status` changed), `backlog`, `discussion`, `report`, `plan-note`. The share's numerator is notes, reports and discussion rounds (`fgos.main.commit.note`); backlog rows are counted and named in the reason but are not in it. An hour raises when it has at least `watcher.mainCommits.minForShare` commits and that numerator is over `watcher.mainCommits.noteShareMax` of the count, or when its count is over `watcher.mainCommits.perHourMax`. It takes the default action; set `watcher.actions.main-notes-outrun-code` to change it.

`user-manager-gone` is raised by the watcher itself, not by a definition file: while any head is alive and the systemd user manager is gone (the reading behind the doctor row `systemd-user-scope`, reason `no-user-manager`), the tick raises one event per outage, subject `systemd-user-manager`, whose `nextCommand` is `fgos doctor` (the row `systemd-user-scope` names the cause). It takes the default action; set `watcher.actions.user-manager-gone` to change it. The tick asks `Definitions::head_alive` and `Definitions::user_manager_gone_since`; both default to "no", so a source that does not override them raises nothing.

`lead-turn-ended` is also raised by the watcher itself (in `tend_heads` in `apps/fgos/src/wiring/supervision.rs`, not by a definition file): for each live lead (`head:lead-` or `lead:`) of a `running` plan on this machine whose pane is `Idle`, with no running request ticket (`tickets_activity` is `None`), and at least one phase not `done`, `withdrawn` or `parked`, the tick raises one event per idle period, subject the lead role, `nextCommand` `fgos session read <role>`, and `id` derived from `lead-turn-ended|<role>|<instant>` where `<instant>` is the start of the head's current idle period (`.fgos/runtime/keeper/idle-since.json`). It takes the default action (`wake-supervisor`); set `watcher.actions.lead-turn-ended` to change it (`fgos watcher tune lead-turn-ended --disarm` sets `none`). Non-lead heads are never read here.

Outside a cage, `fgos watcher tune` takes `--dir <project root>` like every other verb. Inside a cage the cage fixes the project and `--dir` is refused, so edit the worktree's `.fgos/config.yaml`.

`lane-freed` answers one row per host (`origin.host`, newest attempt per run) with `max:end`: the end of the host's newest ended attempt.

`supervisor-wake-failed` and `supervisor-stuck` count the failures since the last `started` wake: an anti-join `after` drops a failure that a later `started` follows. Their window is their own (`"window": "own"`, `since` `-30d`), so the watcher's `--since` never moves the run's first record and the event id holds.
The own window slides: its `since` is `-30d` from now, so an incident older than 30 days with no later `started` wake leaves the window and re-raises once with a new `ts` (a new event id). Wider history is not read.

`plan-ready-waiting` is also `"window": "own"` with `since` `-30d`: Observe cuts by window before `latest_per`, so with the caller's window a plan that became ready before the lookback would never be reported after a missed edge or lost state. A plan ready for longer than 30 days leaves the window the same way.

`head-gone` is also `"window": "own"` with `since` `-30d`: the head-state source stamps a `gone` head with the `startedAt` of its placement, not with the tick, so the row's `max:ts` and the event id stay the same while the head stays gone and a handled incident is not raised again. A placement older than 30 days leaves the window.

`coach-due` and `coach-due-floor` both raise row kind `coach-due` from `fgos.friction.unsettled` (subject `project:friction`), with their own window. `coach-due` answers one row per signature with at least `coach.signatureThreshold` unsettled records in 30 days (`min:ts`: the signature's first record, so the id is stable while it grows); `coach-due-floor` answers one row when any friction is unsettled (`max:ts`: the newest). Each drops its rows while a head whose role starts `head:coach-` was seen within `coach.minGapHours` (signature) or `coach.floorDays` (floor). The supervisor starts the coach (supervision spec §5, "Coach due").

Plan subject ids and plan refs are `plans/<name>`, never the bare name.

A lead is a head whose `fgos.head.role` starts `head:lead-` or `lead:` (`lead-ended`, `watcher-active`). `watcher-active` raises one row per running plan or live lead; no row means idle. `watcher-overdue` takes its factor from `watcher.overdueFactor`; `supervisor-idle-burn` tests only the newest tick at or before the wake.

Plan changes read `fgos.plan.status` records: `fgos.plan.change` is `status` or `priority` and `fgos.plan.to` is the new value. A plan-history query walks git (30-80 s until the Git lane adds a walk door), so these definitions stay on the watcher's short window.

## `session-no-result`

`session-no-result` (`definitions/session-no-result.query.json`) counts every `fgos.run.settled` record per `subject.id` whose verdict is neither `pass` nor `findings`, and raises a row when one subject settled that way more than `watcher.sessionNoResultLimit` times. The subject is a run, and the shipped limit is 0, so every such run raises one row. The keeper closes the row when the run's work no longer misses a result (supervision spec, "Events that ask nobody"); what it cannot prove takes the default action unless `watcher.actions.session-no-result` says otherwise.

- **True wake:** a run settled without a usable result and nothing has retried or replaced it. The supervisor reads the run and acts.
- **False wake:** the run settled with a result (a pass is counted like any other settle); or the run's work has since ended for good (a plan done, a run abandoned). Nothing needs the supervisor.

The unhandled-event fallback wakes only for kinds whose action is `wake-supervisor`. Set the action to `none` to silence this kind; the fallback no longer wakes the supervisor for it.

A tick also turns full when a plan or discussion status commit reached the trunk since the last tick, but only where the source asks `Definitions::status_changed_since`. The production source (`QueryDefinitions` in `apps/fgos/src/wiring/supervision.rs`) answers it from the plan and discussion status records since the last tick; a phase's status fact (`fgos.plan.change: phase-status`) does not count. `watcher-active` cannot carry it: Observe has no per-record age filter, so a status branch there would keep every done plan active for good.

## Measuring wakes

One door measures true and false wakes: the count query, the definition below, and a verdict written as a record.

Count the window's wakes per trigger and outcome (`--since`/`--until` are the window; name the release and the machine in the report, because Observe records are local to the machine whose watcher raised the wakes):

```sh
fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.trigger --by fgos.supervisor.outcome \
  --agg count --since <start> --until <end>
```

Add `--where fgos.supervisor.trigger=session-idle` (or `lead-turn-ended`) to read one trigger, for example at the limits `watcher.sessionIdleLimit: 2`.

**True or false, per trigger.** A false wake is one that needed nothing from the supervisor: the head was still mid-work, waiting on a settled ticket, or already done.

- `session-no-result`: see the true and false wake definition in its section above. Read `fgos.run.settled`, then the plan and phase status through `fgos backlog show`; this one can be judged afterwards.
- `lead-turn-ended`: true when the lead's turn ended with phases left and nothing running for it, so it needs a nudge or a read; false when it was mid-work, waiting on a ticket, or its plan was already done. Judged live from the supervisor's `fgos session read <role>`.
- `session-idle`: true when the head sat idle past the limit with work undone; false when it was working, waiting on a ticket, or finished. Judged live from `fgos session read`.
- Any other trigger seen in the window: judge it by the same question, "did the supervisor have to act?", from the evidence its event names.

No record keeps what a head was doing at the time, so a verdict for `lead-turn-ended` and `session-idle` is written live, by the supervisor that handles the event. A wake with no verdict, or whose evidence is missing, is `unjudged`; the count of unjudged wakes is part of the answer.

Write the verdicts in one call before `fgos supervisor done`. The subject is the wake record's own (`event:<subject>` or `session:<writer>`), `fgos.supervisor.trigger` is the event's kind, `fgos.coordination.wakeAt` its instant, `fgos.coordination.verdict` is `true`, `false` or `unjudged`, and `fgos.coordination.reason` is one line:

```sh
fgos metrics record --json - <<'JSON'
{"kind":"fgos.coordination.wake-judged","subject":{"kind":"event","id":"lead-p1"},
 "attrs":{"fgos.supervisor.trigger":"lead-turn-ended","fgos.coordination.wakeAt":"2026-12-20T03:10:00Z",
          "fgos.coordination.verdict":"false","fgos.coordination.reason":"lead was mid-work: a ticket was still running"}}
JSON
```

Read the verdicts back for the same window:

```sh
fgos metrics query --kind fgos.coordination.wake-judged --by fgos.supervisor.trigger --by fgos.coordination.verdict \
  --agg count --since <start> --until <end>
```
