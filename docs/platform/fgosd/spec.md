# fgosd Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one daemon of a user account: what may live in it, how it pulses every project, how it is kept alive, and what it costs
Design status: Accepted (settled discussion ds-dewrrfsb7k; component approved by q-7unthrvp6b)
Implementation: Live on the trunk: the binary (guard, worker, pulse), its files, the OS entry, install and upgrade, the move off the per-project timers, uninstall, the `fgos daemon` verbs and the doctor rows. Not built: the parts of N2 (section 8). Not yet proved: a run on an activated release (reboot, a real Windows desktop, 24 hours).
Canonical: Yes
Owner: fgosd component
Source: packages/fgosd/rust (crate fgos-fgosd); installing and the OS entry in packages/distribution/rust/src/daemon_*.rs; the verbs and doctor rows in apps/fgos/src/wiring/daemon.rs and doctor/daemon.rs
Contracts: packages/fgosd/contracts/machine-files.v1.json, rows fgosd, fgosd-guard, fgosd-install of packages/holder-lock/contracts/lock-registry.v1.json
Provenance: First committed in plan 261224-1547-fgosd-machine-daemon (2026-12-24)
Writer type: Agent
Canonical for: The three-part test, the capabilities N1 to N5, the eight coordinator rules, the files, the budget, behaviour per OS
Use this when: Deciding whether something belongs in fgosd, or changing how it pulses, restarts or keeps state
Do not use this for: What a pulse does (docs/platform/scheduler/spec.md), writing OS entries and installing releases (docs/platform/packaging-distribution/spec.md), lock semantics (docs/platform/holder-lock/spec.md)
Last reviewed: 2026-12-25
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

The first release has N1 to N4, and N5 for the whole daemon. N5 per part arrives with the first part that needs it
(the gateway). N5 is the owner's verbs:

| Verb | What it does |
|---|---|
| fgos `daemon status` | `running`, `not running` or `cannot tell` (read from the lock, never from a status file), the owner's wish, the installed binary, the worker's memory and turns, the restarts and last death, every listed project's last pulse, and skipped files; `not looked at`, with the reason, where the account's daemon may not be touched |
| fgos `daemon stop` | ends the worker; the guard stays and waits, so nothing is pulsed until `start` |
| fgos `daemon start` | removes the wish to stop (needs no free disk) and starts the OS entry when no guard runs |
| fgos `daemon restart` | a new worker, without ever writing "stopped" |
| fgos `daemon uninstall` | removes the OS entry, the binary and the daemon's folder; names the projects that lost their clock and how to give one back; changes no project data |

`stop`, `start` and `restart` answer only once the lock shows the change. Each needs an installed `fgosd` and refuses
while an uninstall is unfinished.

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

A replaced binary needs no OS call either. The guard reads its own file every turn. It starts the worker from a new
file and becomes that file only after the worker has finished a turn (on Unix by `exec`, on Windows by starting the
new guard and ending once `guard.json` shows it). While the owner has stopped `fgosd` there is no worker to prove the
file, so the guard becomes it directly. A file whose worker does not come up is remembered, and `<path>.prev` runs
instead. A guard whose file is gone for 10 s with nothing kept beside it ends.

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
| `wanted.json` | fgos `daemon start`, `stop`, `restart` and an uninstall | the owner's wish; absent means run |
| `installed.json` | the install door | the installed binary: digest, source time, `trying` or `good`, rejected digests |
| `status.json` | the worker | a view only |
| `guard.json` | the guard | a view only: which guard runs, restarts, the last death |
| `move/<stem>.json` | the install door | the live helper that waits to remove one project's old timer |
| `fgosd.log`, `fgosd.log.1` | guard and worker | one log, cut at 1 MB, one older file kept |
| `../fgosd-kept/<stem>.json` | an uninstall | the entries as they were, beside the deleted folder, so a later install keeps each project's environment |

A broken or unknown entry is skipped and reported, never fatal. `installed.json` and entries are replaced durably;
`status.json` is replaced without a disk flush.

The locks `fgosd`, `fgosd-guard` and `fgosd-install` live in `<home>/.local/state/fgos/locks/`.

## 6. Budget

Both roles together, 20 projects, the pulsed processes not counted.

| Aspect | Limit | Measured by |
|---|---|---|
| Private memory | at most 10 MB | the OS's private figure, not RSS |
| Memory growth | at most 256 KB between turn 1,000 and 10,000 | a test with a fake clock |
| Idle CPU | under 0.06 CPU seconds per minute | process CPU time of both roles summed over four 40 s windows, each between two pulses, scaled to a minute (one Windows accounting step of 15.6 ms reads as 0.0059 s/min). A minute that holds a beat of 20 pulses reads higher; it is printed, not judged |
| Binary | at most 5 MB | size of the released file |
| Program entry to first pulse call | under 50 ms | measured inside |
| A death seen to the first restart | under 1 s | measured inside |

Reached by a binary of its own, no async runtime, no network, and a ceiling on every list and log.
`packages/fgosd/rust/tests/budget.rs` measures a release build and fails on any row over its limit.

Measured by the fgosd workflow, run 51701977702 (commit `90dd7c0b63`, GitHub's hosted runners, 2026-12-25):

| Aspect | Linux | macOS | Windows |
|---|---|---|---|
| Private memory, both roles | 0.66 MiB | 2.91 MiB | 2.09 MiB |
| Memory growth, turn 1,000 to 10,000 | 8 KiB | 0 KiB | 156 KiB |
| Idle CPU, between two pulses, s/min | 0.013 | 0.037 | 0.042 |
| CPU in a minute with 20 pulses (not judged), s | 0.020 | 0.059 | 0.141 |
| Binary | 1.18 MiB | 0.98 MiB | 0.98 MiB |
| Program entry to first pulse call | 2.5 ms | 10.2 ms | 5.4 ms |
| A death seen to the first restart | 102 ms | 226 ms | 104 ms |

## 7. Per operating system

| | Kept alive by | To remember |
|---|---|---|
| Linux | systemd user service, always restarted | needs linger to run before login; doctor checks it and prints the command |
| macOS | launchd agent | runs only after a screen login |
| Windows | Task Scheduler, ignored while running: a logon trigger repeating each minute, and a time trigger repeating each minute from a date long past, because the logon repetition begins only at a logon and a task written in an open session would never start a dead guard again | the 72 h limit and both battery flags must be off |
| No systemd (WSL, container) | nothing: no pulse, as before | a first install changes nothing; the `machine-daemon` row fails as not installed and its fix says the service manager does not answer |

**No window on Windows.** `fgosd` is a GUI-subsystem program, so the logon task opens no console; a pulse's host is
started with `CREATE_NO_WINDOW`, and a detached process started through the process door gets a hidden console, so a
console program it starts opens no window either.

## 8. Parts

A part is a long-lived program of fgOS that the worker keeps alive. The list is compiled into `fgosd` and written in
`packages/fgosd/contracts/parts.v1.json`: name, program file beside `fgosd`, arguments, when it runs, how it says it
is ready, owner. Neither a project nor a configuration can add one, and `fgosd` reads no configuration for one. Today
there is one: `message-bus`, always on, which decides by itself to stay off the network.

- A part is kept by the worker's own rules (section 4): the same states, waits between restarts and "cannot stop",
  so a failing part is retried by itself and drags no other part and no pulse down. A part that found its lock held
  is tried again every 5 s without backing off.
- A part is started through the same process door as a pulse, with `fgosd`'s environment, and its standard input held
  open. It is up once it prints `ready` (30 s limit).
- To stop it, its standard input is closed; 5 s later it is killed. The worker stops its parts before it ends
  (stopped, restarted, replaced, removed), and a part whose worker died sees its input close. The next worker ends
  a part it finds still running before it starts another.
- A missing program file is a reported state, not an error; the part starts when the file appears, and a replaced
  file restarts it.
- `status.json` and `fgos daemon status` show each part's state, restarts, last death and reason.

A project's long-lived process is not a part; it may run only after the machine's owner agrees on that machine, and
nothing builds that yet.

## Lịch sử quyết định

- Settled with the owner on 2026-12-24 (`ds-dewrrfsb7k`): a real daemon; one per machine account; it replaces each
  project's OS timer; a guard between the OS and the daemon; five capabilities and the three-part test; one
  declaration shape for fgOS parts and, later, project processes. The guard was dropped once and brought back
  because the parts that follow (gateway, bus, connector) make a one-minute recovery on Windows too slow.
