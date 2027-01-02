---
contract: plan-v1
title: "The keeper's disk step stays under a minute on a busy machine"
status: draft
blockedBy: []
source:
  - p-bzguvmlc54
footprint:
  - packages/process/rust/src/facts.rs
  - packages/process/rust/src/platform/linux.rs
  - packages/process/rust/src/platform/macos.rs
  - packages/process/rust/tests/file_users.rs
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/supervision/tidy.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/backlog_door_schema.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/src/steps.rs
  - docs/platform/supervision/spec.md
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/270102-1618-keeper-disk-step-under-a-minute.md
  - plans/270102-1618-keeper-disk-step-under-a-minute/**
created: 2027-01-02
---

# The keeper's disk step stays under a minute on a busy machine

Mode: standard. A smaller lane does not cover it: the change touches two independent causes in four components and
the rule that decides when build output is deleted.

## Outcome

A keeper run on fg-server2 spends under 60 seconds in its disk step during working hours, so starts, wakes and
allocator decisions no longer wait minutes for it. The keeper log names how long each part of the disk step took.

## Cause, as measured

Full figures, method and limits: [reports/planner-270102-1618-disk-step-measurements.md](reports/planner-270102-1618-disk-step-measurements.md).

The disk step repeats the same expensive reads many times in one run, and the price of each read rises with the number
of processes and the load. On a quiet machine the step takes about 8 s; in working hours of 2027-01-02 its hourly median
was 27 to 110 s. Three repeats were found:

1. **One scan of all processes per build directory.** `in_use_by_process` reads every open file of every process, once
   per probe. One listing of 56 directories makes 93 such scans and 56 process-table scans. Adding 300 idle processes
   raised one listing from about 4.6 to 8.4 CPU seconds.
2. **The budget trim runs on every pass.** `worktree targets --reap` always ends in `trim_land_target`, which searches
   87 worktrees a second time and sizes the kept caches (about 480 GiB in all directories). The supervision spec says
   the shared trim runs only below the disk floor; the code does not do that. Below the floor the trim runs twice.
3. **One full record read and one fetch from origin per done plan with an open row.** `plan-rows` does both for each of
   about 16 plans on every run, including plans that keep a row open on purpose. This code landed on 2027-01-01.

The split between the three on the host itself is not measured: a confined planner sees only its own processes. Phase 3
adds that measurement to the log.

## Acceptance criteria

1. [core] One listing or reap asks the operating system for the process table and for open files once for all
   directories, and asks again only right before it deletes one. Command: `cargo test -p fgos-distribution --test all targets`.
2. [core] A directory that a process starts using after the listing is kept by the reap. Command:
   `cargo test -p fgos-distribution --test all targets`.
3. [core] Above the disk floor the keeper reaps and trims at most once in 30 minutes; below the floor it does so on
   every run, and trims once per run, not twice. Command: `cargo test -p fgos --test all supervision_verbs`.
4. [core] One keeper run reads the record once and fetches origin at most once to find the rows that done plans left
   open, however many plans there are, and still closes those rows. Commands: `cargo test -p fgos --test backlog_door`
   and `cargo test -p fgos --test all supervision_verbs`.
5. [core] The `steps ms` line keeps `disk=<ms>` as the total and adds one `disk.<part>=<ms>` per part that ran. Command:
   `cargo test -p fgos --test all supervision_verbs`.
6. [core][live-proof: supervisor] On the activated release on fg-server2, over 20 consecutive runs that were not
   `skipped-busy`, in working hours with a load average of 25 or more: `disk` is under 60 s in every run and its median
   is at most 20 s. Source: `.fgos/runtime/scheduler/keep.log`.
7. [core][live-proof: supervisor] The same 20 runs are reported beside the baseline below for `total`, `disk`,
   `allocator`, `wake` and `snapshot` as median / p90 / max, with the load; the median `total` is at most 150 s.

Baseline on fg-server2, last 20 runs read 2027-01-02 16:07 by the supervisor, load about 40 on 24 cores, seconds as
median / p90 / max: total 220/273/337, disk 99/165/193, allocator 26/45/57, wake 31/57/82, snapshot 20/27/46.

## Non-goals

- The other slow steps (snapshot, allocator, wake). Criterion 7 reports them; it does not change them.
- The order of the trim and the discoveries (`p-isgymk7mgn`), and a budget for the developer build cache
  (`p-3h3wwbka2r`).
- A new config key, verb, job or background process.

## Approach

Chosen: remove the repeats, keep the step where it is.

Rejected:

- **Move the disk step to the end of the run or into its own job.** It hides the cost. The next run still waits for
  the keeper's lock, and it works against `p-isgymk7mgn`, which needs the trim earlier.
- **Never trim above the floor, as the spec says.** Starts on this project are held at the same 20 GiB floor
  (`supervisor.diskFreeFloorGb`), so caches would grow until starts are refused. A trim every 30 minutes keeps the
  budgets working. The spec is changed to say so.
- **Cache directory sizes between runs.** A stored size can be wrong, and the trim measures the files on purpose.

Prior art reused: `lock_holders_many` (one process walk that answers for many files) is the model for the new open-file
question; the age stamp of `git_housekeeping.rs` is the model for the 30-minute rule; `Steps` already times laps.

impact-analysis: degraded (GitNexus is present but this session has no tool to call it). Callers were found with `rg`.

| Component | Risk | Proof |
|---|---|---|
| Deleting build output on a stale answer | medium: a build in flight loses its output and must rebuild | criterion 2: a fresh check right before each deletion |
| Trim less often | medium: caches may pass their budget for up to 30 minutes | criterion 3: every run below the floor |
| Rows closed from one shared read | low: a row may have closed since | criterion 4; the close door judges each row again |
| The fix misses the main cost on the host | medium: the host split is unmeasured | criteria 5 and 6 |

## Authority map

| New thing | Model row | Note |
|---|---|---|
| open-file users of many files in one process walk | `process` | survivor: `file_users` as its one-file case; retired: its own walk |
| one in-use answer for many build directories | `packaging-distribution` | survivor: `in_use_by_process` for the fresh check before a deletion |
| reap without the trim, and the 30-minute rule | `supervision` | the verb `worktree targets --reap` keeps its answer |
| rows left open of many plans from one read | `work-item` | survivor: `rows_left_open`; retired: its one-plan form |
| timed parts of a lap | `supervision` | extends `Steps` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [One process walk for all build directories](phase-01-one-process-walk.md) | - | `packages/process/rust/src/facts.rs`, `packages/process/rust/src/platform/linux.rs`, `packages/process/rust/src/platform/macos.rs`, `packages/process/rust/tests/file_users.rs`, `packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`, `apps/fgos/src/wiring/worktree.rs` | 1 | draft |
| 2 | [One read for the rows done plans left open](phase-02-one-read-for-plan-rows.md) | - | `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/supervision/tidy.rs`, `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/backlog_door_schema.rs` | 1 | draft |
| 3 | [Trim when due, time each part, integrate](phase-03-trim-when-due-and-integrate.md) | 1, 2 | `apps/fgos/src/wiring/supervision.rs`, `packages/supervision/rust/src/steps.rs`, `apps/fgos/tests/supervision_verbs.rs`, `docs/platform/supervision/spec.md`, `docs/platform/packaging-distribution/spec.md`, `changelog.d/270102-1618-keeper-disk-step-under-a-minute.md` | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Two independent causes run in parallel, then one phase wires and proves them together; each is undone by a revert, so
no staged release is needed.

## Owner questions

- The approval of this plan (asked after the reality check).

## Reality check

Reader: none yet.
Worst case: not judged yet.
Not checked: not judged yet.

## Risks and rollback

- If a part other than these three dominates on the host, criterion 6 fails and the new `disk.<part>` numbers name it.
  The lead then opens a row with those numbers; the criterion is not narrowed.
- The owner wants this fixed before 2027-01-04. The live proof needs a release after the land, so the follow-up row of
  criteria 6 and 7 is due 2027-01-03 in the evening (+07).
- Rollback: revert the plan's merge on main. Nothing stored changes shape; the stamp file is ignored by older code.
