# Scheduler Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one component that knows what is due when: a job table pulsed by one clock, and one-off entries that raise an event when they fall due
Design status: Accepted (settled discussion ds-5o4n4rmclt)
Implementation: Live. The core crate, the verbs fgos `scheduler pulse|jobs` with their adapters in apps/fgos/src/wiring/scheduler.rs, and the due sources landed with plan 261221-1511-one-pulse-scheduler-watcher-keeper-boundary; the pulse is sent by the machine daemon (docs/platform/fgosd/spec.md). The `presence` job runs fgos `presence heartbeat` (row p-yp2g5xvejt), the one publisher of machine presence.
Canonical: Yes
Owner: Scheduler component
Source: packages/scheduler/rust (crate fgos-scheduler)
Contracts: packages/scheduler/contracts/job-table.v1.json
Provenance: First committed in plan 261221-1511-one-pulse-scheduler-watcher-keeper-boundary, phase 01 (2026-12-21)
Writer type: Agent
Canonical for: The job table, the pulse, run records, due entries, and the rule that the scheduler does no job's work
Use this when: Adding a recurring job, a one-off due source, or changing how a pulse starts jobs
Do not use this for: What a job decides (watcher detects, keeper keeps: docs/platform/supervision/spec.md), who sends the pulse and when (docs/platform/fgosd/spec.md), lock semantics (docs/platform/holder-lock/spec.md)
Last reviewed: 2026-12-25
Related:
- docs/platform/supervision/spec.md
- docs/platform/holder-lock/spec.md
- docs/platform/packaging-distribution/spec.md
- plans/discussions/ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup/DISCUSSION.md
```

## 1. Purpose

A project has one clock. The scheduler is the only component that knows what is due when: it starts each due
recurring job and raises one event for each one-off entry that falls due. It does no job's work itself and orders
no job. Everything a job decides belongs to the job: the watcher detects, the keeper keeps.

## 2. Ownership boundary

### Owns
- The job table: rows, their merge (built-in rows and a project's) and their resolution against configuration.
- The pulse: which due job starts, which is skipped, which due entry is raised.
- Run records (job, start, end, exit, skipped) and the due instant they imply.
- The stable id of a due event, `due:<kind>:<ref>:<instant>`.

### Must not own
- Any job's work. A job is a command the scheduler starts in a process of its own.
- Sending the pulse. The machine daemon `fgosd` runs fgos `scheduler pulse --dir <project>` of each project's active release every 60 s ([fgosd/spec.md](../fgosd/spec.md), section 4); its one OS entry belongs to the managed-timer door. No project has an OS timer of its own.
- Lock semantics and process liveness (holder-lock and process own them; the adapter uses them).
- What a due event means. The keeper reads it and acts.

## 3. Ports

The crate is pure use-case code; the composition root (`apps/fgos`) supplies the adapters.

| Port | Job |
|---|---|
| `Pulse` | Hands the scheduler `now`. The verb `fgosd` runs in production, a fake in a test; no test needs an OS timer. |
| `Jobs` | The resolved job table. |
| `Runner` | Starts one job detached, in its own process group, so a head the job starts outlives the pulse. |
| `Locks` | Whether a job's own lock is held. Held means the previous run still runs. |
| `RunLog` | Records a run; answers the last run that was started (a skipped run never counts). |
| `DueSources` | Lists one-off entries `{kind, ref, instant}`. |
| `DueSink` | Raises one event for an entry by its stable id; answers `New` or `Duplicate`. |

## 4. The pulse

`pulse(clock, ports)` reads `now` once. For each enabled job whose next due instant is at or before `now`:
the job's lock held records the run as `skipped` and goes on; a free lock starts the job and records the start. It
then raises every one-off entry whose instant is at or before `now`; the sink's stable id turns a repeat into
`Duplicate`. A failure of one job, source or entry is listed in the report and stops nothing else.

The next due instant is the last started run's start plus the job's interval; a job that never ran is due at once.
A skipped run does not move it, so a skipped job is tried again at the next pulse. Lag between a cause and its
effect is up to one pulse; a "run now" trigger between jobs is not provided.

The verbs (`apps/fgos/src/wiring/scheduler.rs`) give the ports their adapters. `Runner` starts the job's argv with the
host binary for `fgos`, detached, output to `.fgos/runtime/scheduler/<job>.log`. `Locks` asks the job's repo lock
`scheduler-job:<name>` (`.fgos/locks/scheduler-job-<name>.lock`): a job takes it exclusively as its first act, through
`wiring::scheduler::job_lock`, and holds it until it ends. `RunLog` keeps one machine-local file per job under
`.fgos/runtime/scheduler/` (`last`: the last started run, `latest`: the last record, a skipped one included): a record
per job per minute would flood a synced store, and what ran here is this machine's fact. `DueSink` raises a `due`
event on the supervision queue, so the owner machine stays where host-aware claims put it; `DueSources` is `supervision::due_entries` (read-only; a source that fails is skipped, and the pulse fails only when all three do). A job name is lowercase letters, digits and dashes, because it names a lock and a file.

`jobs(ports, now)` lists every job with its switch, interval, last run and next due instant (empty for a disabled job).

## 5. Job table contract

`packages/scheduler/contracts/job-table.v1.json`. A row is `{name, argv, intervalSec | intervalKey, switchKey?,
leavesProcessesRunning?}`. Built-in rows are `scheduler.builtinJobs` in `core/config-standard/scheduler.yaml`
(presence, measure, mailbox-sync, account-probe, detect, keep, backlog-print, cleanup-digest), each naming the switch and
interval keys its job reads; `measure` (fgos `presence measure`, every 60 s) has no switch. `mailbox-sync` (fgos `hook mailbox-sync`, no arguments) runs in the project root and takes its remote from config (`store.remote`). A project adds rows under `scheduler.jobs` in `.fgos/config.yaml`; a name that clashes with a
built-in row is refused by name. No project row is shipped. A switch key that is unset counts as off; an interval
key that reads 0 turns the job off.

The `argv` of `detect` (`fgos watcher tick`), `keep` (fgos `keeper run`) and `cleanup-digest` (fgos `keeper digest`) name
verbs that exist, and so does `presence` (fgos `presence heartbeat`, row p-yp2g5xvejt): it is the one publisher of
machine presence, so a machine with no cross-machine mailbox still shows alive; `mailbox_sync.rs` no longer publishes it. `keep` runs at the
`detect` cadence (`watcher.activeIntervalSec`, switch `watcher.enabled`), and `cleanup-digest` once a day.
`backlog-print` (`fgos backlog print`) prints the record to the backlog files on main every `backlog.print.intervalSec`
seconds (14400), switch `backlog.print.enabled` (on).

`measure` reads this machine once a minute for the seat pool (run-supervisor spec, section 5.4). Each pass takes its
job lock with one try, reads the pressure, the free memory and disk, the hardware, the settings and the thresholds
(from the recorded runs), then, under the machine's `lane-door` lock, collects this project's test-run inbox, and,
unless another project sampled less than 50 s ago, appends a sample and writes the level. A busy job lock or door
ends the pass with exit 0 and nothing written; the inbox waits. Pressure that cannot be read writes nulls, records
since when, and leaves the level (lifted to a raised `workerSlots.ceiling` only).

### How a project adds a row

Under `scheduler.jobs` in `.fgos/config.yaml`, one entry per job (the verb below is illustrative):

```yaml
scheduler:
  jobs:
    - name: nightly-report
      argv: [fgos, run, --case, report]
      intervalSec: 86400
      switchKey: reports.enabled
```

The job needs no registration anywhere else; fgos `scheduler jobs` lists it with its last run and next due instant. The job's
argv is a verb that takes its own lock (`wiring::scheduler::job_lock`) as its first act.

## 6. Due entries

A one-off entry is a thing that falls due once: a lead's `wakeAt`, a question's default deadline, a scheduling
record's `until`, a backlog row's `notBefore`. The scheduler raises one `due` event per entry at or after its
instant; the keeper waits on that event, never on time. The sources are wired (`wait-until`, `question-deadline`, `not-before`; the keeper's side is in [supervision/spec.md](../supervision/spec.md) section 1.2).

## 7. Decision history

- 2026-12-21 (discussion ds-5o4n4rmclt): the scheduler is a component of its own (declared with `--approved-by` the settled discussion), not a part of supervision, because a scheduler that did a job's work would be a second keeper.
- 2026-12-21 (plan 261221-1511-one-pulse-scheduler-watcher-keeper-boundary): the scheduler replaces three per-job OS timers; this decision supersedes the decision of ds-64l3h22msc to run one OS timer per job, while fgosd as a pulse source stays with ds-64l3h22msc (the `Pulse` port is where it would plug in). The `jobs` and `pulse` verbs are a thin wiring over the crate.
- 2026-12-25 (discussion ds-dewrrfsb7k): the machine daemon `fgosd` replaces each project's OS unit as the only source of the pulse; the `scheduler pulse` verb and the job table are unchanged.
