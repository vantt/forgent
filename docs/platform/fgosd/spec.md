# fgosd Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one daemon of a user account: what may live in it, how it pulses every project, how it is kept alive, and what it costs
Design status: Accepted (settled discussion ds-dewrrfsb7k; component approved by q-7unthrvp6b)
Implementation: Partial. Live: the decisions and the files (packages/fgosd/rust), the contract and the lock rows. Not built yet: the binary (guard and worker), the OS entry, install and upgrade, the verbs, the doctor rows.
Canonical: Yes
Owner: fgosd component
Source: packages/fgosd/rust (crate fgos-fgosd)
Contracts: packages/fgosd/contracts/machine-files.v1.json, rows fgosd, fgosd-guard, fgosd-install of packages/holder-lock/contracts/lock-registry.v1.json
Provenance: First committed in plan 261224-1547-fgosd-machine-daemon (2026-12-24)
Writer type: Agent
Canonical for: The three-part test, the capabilities N1 to N5, the eight coordinator rules, the files, the budget, behaviour per OS
Use this when: Deciding whether something belongs in fgosd, or changing how it pulses, restarts or keeps state
Do not use this for: What a pulse does (docs/platform/scheduler/spec.md), writing OS entries and installing releases (docs/platform/packaging-distribution/spec.md), lock semantics (docs/platform/holder-lock/spec.md)
Last reviewed: 2026-12-24
Related:
- docs/platform/scheduler/spec.md
- docs/platform/packaging-distribution/spec.md
- docs/platform/holder-lock/spec.md
- plans/discussions/ds-dewrrfsb7k-fgosd-machine-process/DISCUSSION.md
```

## 1. Purpose

Each user account on a machine has exactly one `fgosd`, a real daemon that is always alive, is restarted when it
dies, and pulses the scheduler of every fgOS project on the machine every 60 seconds, on Linux, macOS and Windows.
It replaces the separate OS timer of each project. The operating system is used only as far as one install entry
that starts it and keeps the outermost layer alive. It needs no administrator rights and the user does no extra
install step.

## 2. What may live in fgosd

A job may live inside `fgosd` only when all three hold:

1. it is a matter of the whole machine;
2. it needs continuous presence;
3. nothing is lost when `fgosd` restarts.

If one is missing, it is a child process or a job of the scheduler. `fgosd` does no business work: it detects,
decides and measures nothing. It never ends an agent session: stopping, killing or upgrading it leaves the work and
sessions its pulses started alive.

| # | Capability | Meaning |
|---|---|---|
| N1 | Know | which projects the machine has, which parts must run, which do run |
| N2 | Keep | start, stop and restart each part by its declaration (section 8) |
| N3 | Pulse | pulse the scheduler of every project |
| N4 | Tell | the state of each part, its last death and why |
| N5 | Listen | start, stop and restart, the whole or one part |

The first release has N1, N3, N4 and N5 for the whole daemon. N2, and N5 per part, arrive with the first part that
needs them (the gateway).

### Owns
- The guard and the worker, the coordinator's decisions, the pulse and its limits.
- The files of section 5 and their shapes.

### Must not own
- What a pulse does (scheduler).
- Writing OS entries, installing, replacing or removing its own binary (packaging-distribution).
- Lock semantics (holder-lock) and process primitives (process).

## 3. Shape

One binary in two roles. The **guard** is what the OS starts; its only job is to run the worker again when it exits.
The **worker** pulses. The two are not tied to die together: the lock of the worker, held for its whole life,
prevents a second one. A guard started while a worker lives finds the lock held and tries again later. The worker
watches its own loop and exits when it hangs, so the guard never probes for a hang. Stopping `fgosd` leaves the
guard alive and waiting, so starting again needs no OS call.

`fgosd` never declares a process domain on its locks, so a successor never kills what a pulse started.

## 4. The coordinator: eight rules

1. **Deciding is separate from doing.** A pure function takes what is wanted, what runs and a clock, and answers
   what to do (`packages/fgosd/rust/src/decide.rs`). Every failure can be tried with a fake clock.
2. **Compare state, do not count events.** Each turn compares from the start, so a missed signal is repaired by
   the next turn. A person only changes what is wanted.
3. **One loop that sleeps until the next thing.** One working thread and one thread watching for a hang. It wakes
   when something is due or a process exits, and looks at the wish and its own file every 2 seconds.
4. **Every state has a limit:** off, starting (30 s), ready, stopping (killed after 10 s, given up on after 20 s),
   waiting to restart. "Cannot stop" has none: it is reported once and no second worker starts while the lock is
   held. A ready worker is bounded by the hang rule.
5. **Restart with growing waits:** 0.1 s, then 1, 2, 4 up to 60 s; five stable minutes start over. It never gives
   up; 5 failures in 10 minutes are reported once. "Lock held elsewhere" is tried again every 5 s and never backs
   off. A new own file or a restart request starts at once.
6. **Locks are the truth.** `fgosd` holds its lock for its whole life; status files are views. A file that cannot
   be written (full disk) is tried again next turn and never ends the process.
7. **Monotonic clock.** A changed wall clock or a sleeping machine is never read as a hang: limits are counted in
   time the loop was awake, and the hang watch counts its own turns (3 turns of 10 s) without a sign of life.
8. **One door for processes.** Every process is started through `packages/process`, never waited for in a way that
   blocks the loop, and reaped by the loop.

### The pulse

- Each project is pulsed every 60 seconds from its last start; a new project at once.
- At start, the project with the oldest last pulse goes first, as fast as the limit allows, and none within 60 s of
  its recorded last start. A record of another boot, or in the future, counts as none.
- At most 4 young pulses run at a time; a pulse older than 45 s no longer counts. Pulses left running by an earlier
  worker count as running and keep their limit.
- Once running, starts drift apart by up to 5 s, so a burst spreads out again.
- A pulse over 10 minutes (of loop time) is stopped, that process only.
- A project whose last pulse still runs is not started again, and the status says so.
- A late loop or a woken machine gives one pulse per project, never a catch-up.

Which release pulses a project is asked at each pulse from the project's own activation, so the list of projects
never names a program.

## 5. Files

Under `<home>/.local/state/fgos/fgosd/` of the account, whatever `FGOS_STATE_HOME` says, so one account never gets
a second `fgosd`. Shapes: `packages/fgosd/contracts/machine-files.v1.json`.

| File | Writer | Meaning |
|---|---|---|
| `projects/<stem>.json` | the install door | one project: directory and environment, never a program |
| `wanted.json` | the daemon start, stop and restart verbs (not built yet) and an uninstall | the owner's wish; absent means run |
| `installed.json` | the install door | the installed binary: digest, source time, `trying` or `good`, rejected digests |
| `status.json` | the worker | a view only |
| `guard.json` | the guard | a view only: which guard runs |

A broken or unknown entry is skipped and reported, never fatal. `installed.json` and entries are replaced durably;
`status.json` is replaced without a disk flush.

The locks `fgosd`, `fgosd-guard` and `fgosd-install` live in `<home>/.local/state/fgos/locks/`.

## 6. Budget

Both roles together, 20 projects, the pulsed processes not counted.

| Aspect | Limit | Measured by |
|---|---|---|
| Private memory | at most 10 MB | the OS's private figure, not RSS |
| Memory growth | at most 256 KB between turn 1,000 and 10,000 | a test with a fake clock |
| Idle CPU | under 0.06 CPU seconds per minute | process CPU time over a minute's worth of turns |
| Binary | at most 5 MB | size of the released file |
| Program entry to first pulse call | under 50 ms | measured inside |
| A death seen to the first restart | under 1 s | measured inside |

Reached by a binary of its own, no async runtime, no network, and a ceiling on every list and log.

## 7. Per operating system

| | Kept alive by | To remember |
|---|---|---|
| Linux | systemd user service, always restarted | needs linger to run before login; doctor checks it and prints the command |
| macOS | launchd agent | runs only after a screen login |
| Windows | Task Scheduler, at logon and every minute (also in a session that was already open when it was written), ignored while running | the 72 h limit and both battery flags must be off; no window may show |
| No systemd (WSL, container) | nothing: no pulse, as before | doctor says so |

## 8. Declaration of a part (agreed, not built)

Each part of N2 is one row: name; command; when it is on (always, or under a condition such as "a paired machine
exists"); how to tell it is alive; whether it belongs to fgOS or to a project. Adding a part adds a row, not code. A
failing part is restarted by itself with growing waits and drags no other down. The first release of N2 runs only
fgOS's own parts; a project's long-lived process will run only after the machine's owner agreed on that machine, so
downloading a project starts nothing.

## Lịch sử quyết định

- Settled with the owner on 2026-12-24 (`ds-dewrrfsb7k`): a real daemon; one per machine account; it replaces each
  project's OS timer; a guard between the OS and the daemon; five capabilities and the three-part test; one
  declaration shape for fgOS parts and, later, project processes. The guard was dropped once and brought back
  because the parts that follow (gateway, bus, connector) make a one-minute recovery on Windows too slow.
