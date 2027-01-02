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
  - apps/fgos/src/wiring/git_housekeeping.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/backlog_door_schema.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/src/steps.rs
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - docs/platform/supervision/spec.md
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/270102-1618-keeper-disk-step-under-a-minute.md
  - plans/270102-1618-keeper-disk-step-under-a-minute/**
created: 2027-01-02
base: 89b1e73026fbfd7d3a6391dc6411a7ad331e30f9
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
was 27 to 110 s. Two repeats were found in the active release, and a third is on its way:

1. **One scan of all processes per build directory.** `in_use_by_process` reads every open file of every process, once
   per probe. One listing of 56 directories makes 93 such scans and 56 process-table scans. Adding 300 idle processes
   raised one listing from about 4.6 to 8.4 CPU seconds.
2. **The budget trim runs on every pass.** `worktree targets --reap` always ends in `trim_land_target`, which searches
   87 worktrees a second time and sizes the kept caches. The supervision spec says the shared trim runs only below the
   disk floor; the code does not do that. Below the floor the trim runs twice. Each worktree the keeper removes, a
   leftover release checkout included, runs the whole trim once more.
3. **Coming with the next release: one full record read and one fetch from origin per done plan with an open row.**
   `plan-rows` does both for each of about 16 plans on every run. It is on main since 2027-01-01 (`828d808874`) but not
   in the active release (source `ba2b4d12b3`), so it is **not** a cause of the times measured on 2027-01-02. Without
   phase 2 the release that carries this plan would add that cost to the step.

The split on the host itself is not measured: a confined planner sees only its own processes. So this plan is partly a
bet: it removes the two repeats in the active release and the one on main and, in the same release, logs the time of each part. Measuring first would cost
one more release, and the owner wants the fix before 2027-01-04.

Other parts of the same step that are not changed: the Git journal pass (at most every 5 minutes; its last 12 passes
took 1.1 to 7.0 s, its own limit is about 40 s), the trunk catch-up, closing the cases of done plans, and the deletion
of build output, which has no time limit.

## Acceptance criteria

1. [core] One listing of the build directories asks the operating system for the process table once and for open files
   once, however many directories there are. Command: `cargo test -p fgos-distribution --test all targets`.
2. [core] A directory that a process starts using after the listing is kept by the reap. Command:
   `cargo test -p fgos-distribution --test all targets`.
3. [core] Above the disk floor the keeper reaps and trims at most once in 30 minutes, and its own worktree removals do
   not trim. An attempt that found a land in progress does not count, so the next run tries again. Below the floor the
   keeper reaps on every run and trims once per run. Command: `cargo test -p fgos --test supervision_verbs`.
4. [core] The record reads and origin fetches that find the rows done plans left open do not grow with the number of
   plans (at most one fetch per run), and those rows still close. Commands: `cargo test -p fgos --test backlog_door`
   and `cargo test -p fgos --test supervision_verbs`.
5. [core] The keeper's `steps ms` line keeps `disk=<ms>` as the total, adds `disk.<part>=<ms>` for each part that ran,
   and states the start time and the load average. Command: `cargo test -p fgos --test supervision_verbs`.
6. [core][live-proof: supervisor] On the activated release on fg-server2, over 20 consecutive runs that were not
   `skipped-busy`, with a load average of 30 or more: `disk` is under 60 s in every run and its median is at most 20 s.
   Runs that trimmed are also reported apart. Source: `.fgos/runtime/scheduler/keep.log`.
7. [core][live-proof: supervisor] The same 20 runs are reported beside the baseline below for `total`, `disk`,
   `allocator`, `wake` and `snapshot` as median / p90 / max, with the load; the median `total` is at most 150 s.
8. [core][live-proof: supervisor] The closing numbers name, from `disk.<part>`, which parts take most of the step on
   fg-server2.

Criterion 7 comes from the owner's requirement of 2027-01-02, relayed by the secretary and the supervisor: keeper run
time measured before and after on fg-server2, with a strict speed bar, before 2027-01-04. The row asks for "under 60 s
under ordinary load". The median of 20 s, the median total of 150 s and the load of 30 are the planner's numbers: in the
last 20 runs everything except the disk step took a median of about 115 s.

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
  (`supervisor.diskFreeFloorGb`, set to 20 in this project), so caches would grow until starts are refused. A trim every 30 minutes keeps the
  budgets working. The spec is changed to say so.
- **Measure on the host first, fix after.** One more release before any gain; see Cause.
- **Cache directory sizes between runs.** A stored size can be wrong, and the trim measures the files on purpose.

Prior art reused: `lock_holders_many` (one process walk that answers for many files) is the model for the new open-file
question; the age stamp of `git_housekeeping.rs` becomes the one helper both users call; `Steps` already times laps.

impact-analysis: degraded (GitNexus is present but this session has no tool to call it). Callers were found with `rg`.

| Component | Risk | Proof |
|---|---|---|
| Deleting build output on a stale answer | medium: a build in flight loses its output and must rebuild | criterion 2: a fresh check right before each deletion |
| Trim less often | medium: a cache may pass its budget for 30 minutes, or longer while lands or builds keep the trim out | criterion 3: an attempt a land blocked is repeated by the next run; below the floor every run trims |
| Rows closed from one shared read | low: a row may have closed since | criterion 4; the close door judges each row again |
| The fix misses the main cost on the host | medium: the host split is unmeasured | criteria 5, 6 and 8 |
| A run that trims is still slow | medium: runs come 8 to 19 minutes apart, so up to half of them may trim | criterion 6 counts every run; the measured parts of such a run were about 5 s to search and under 20 s to size |

## Authority map

| New thing | Model row | Note |
|---|---|---|
| open-file users of many files in one process walk | `process` | survivor: `file_users` as its one-file case; retired: its own walk |
| one in-use answer for many build directories | `packaging-distribution` | survivor: `in_use_by_process` for the fresh check before a deletion |
| reap without the trim, and the 30-minute rule | `supervision` | the verb `worktree targets --reap` keeps its answer |
| rows left open of many plans from one read | `work-item` | survivor: `rows_left_open`; retired: its one-plan form |
| timed parts of a lap | `supervision` | extends `Steps` |
| age stamp with the interval as an argument | `supervision` | survivor: the helper in `git_housekeeping.rs`, used by both steps |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [One process walk for all build directories](phase-01-one-process-walk.md) | - | `packages/process/rust/src/facts.rs`, `packages/process/rust/src/platform/linux.rs`, `packages/process/rust/src/platform/macos.rs`, `packages/process/rust/tests/file_users.rs`, `packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`, `apps/fgos/src/wiring/worktree.rs` | 1 | draft |
| 2 | [One read for the rows done plans left open](phase-02-one-read-for-plan-rows.md) | - | `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/supervision/tidy.rs`, `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/backlog_door_schema.rs` | 1 | draft |
| 3 | [Trim when due, time each part, integrate](phase-03-trim-when-due-and-integrate.md) | 1, 2 | `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/git_housekeeping.rs`, `packages/supervision/rust/src/steps.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/config-standard/cleanup.yaml`, `core/config-schema/cleanup.schema.yaml`, `docs/platform/supervision/spec.md`, `docs/platform/packaging-distribution/spec.md`, `changelog.d/270102-1618-keeper-disk-step-under-a-minute.md` | 2 | draft |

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

- `q-tdrl4dibcs`: answered Approve on 2027-01-02, but it stated `plan-rows` as a cause of today's times. Not used; the
  approval is asked again with the corrected cause.

## Reality check

Reader: two fresh agents that did not write the plan: one did the reality check, one tried to break it.
Worst case: the slowest disk step on record took 337 s in a run of 521 s. After the plan, a run in which the reap, the
trim and a long journal pass all fall due can still pass 60 s: about 40 s of journal limit, the size walk, and deletions
with no limit. Below the disk floor every run reaps and trims.
Not checked: the time of each part on the real host; the time deletions take; what the 337 s run was doing; no test was
built or run; the macOS path was only read.

| finding | disposition |
|---|---|
| A land in progress makes the trim give up at once, and the stamp would still hide it for 30 minutes (both readers) | accepted: such an attempt writes no stamp; criterion 3, phase 3 |
| The keeper's own worktree removals run the full trim, so criterion 3 was false (both readers) | accepted: the keeper's removal door skips the trim; criterion 3, phases 1 and 3 |
| Runs that trim may be up to half of all runs, and their cost was not stated | accepted: risk row added, second search removed above the floor in phase 1, such runs reported apart |
| Found by the planner after the first approval: `plan-rows` is not in the active release, so it did not cause the measured times | accepted: Cause corrected, the owner is asked again |
| The main cost on the host is unproven; measure first or call it a bet (red team) | accepted: called a bet in Cause, with the reason; criterion 8 added |
| The journal pass, the catch-up and deletions can use the whole minute | accepted: named in Cause and Worst case; criterion 6 is not narrowed, and a miss is reported as a miss |
| `keep.log` holds no time and no load, so the live proof could not be read | accepted: the line states both; criterion 5 |
| "The cause is named from a measurement" had no criterion | accepted: criterion 8 |
| The owner's relayed requirement and the origin of 150 s were not stated; load 25 is not like for like | accepted: stated under the criteria; the load is now 30 |
| Criterion 7 depends on steps the plan does not change; drop its limit (red team) | rejected: the owner asked for a strict limit; replayed on the last 20 runs, a 20 s disk step gives a median total of 133 to 138 s |
| Per plan, `plan_at_tip` also lists all row files, which the keeper never uses | accepted: split in phase 2 |
| Two done plans citing one row would raise a false event | accepted: mechanism named in phase 2 |
| Criterion 4 overstated "once" and named no way to count | accepted: reworded; the caller's view is passed in and the test counts through injected reads |
| The place of the fresh check in `reap` matters | accepted: after the age walk and before the marker, phase 1 |
| A worktree made again under the same name during a reap still looks closed | accepted: its directory is in use or costs a rebuild only; stated in phase 1 |
| "Existing tests stay unchanged" cannot hold | accepted: assertions stay, calls are updated |
| The age stamp would be a second copy | accepted: one shared helper, file added to the footprint |
| Linux reads an unreadable process list as "not in use" | accepted: the many-file form answers unknown, phase 1 |
| The proof date is tight and the load may not be reached | accepted: see Risks |
| Phase 2 named no command for `backlog_door_schema` | accepted: command added |
| The disk tests skip inside a sandbox | accepted: phase 3 says the proof is the host verify |
| The 20 GiB start floor is this project's setting, not the default | accepted: stated in Approach |
| Phase 3 did not say whether a run below the floor writes the stamp | accepted: it does, under the same rule as above the floor |
| The phase 1 report path is outside its footprint row | accepted: the worker returns the numbers, the lead writes the report |
| Recheck: some trim answers had no stamp rule | accepted: every answer writes the stamp except a land in progress, phase 3 |
| Recheck: how "below the floor" is decided in phase 1 was open | accepted: `below_disk_floor(main)`, phase 1 |
| Recheck: the config doc line of the land budget becomes wrong | accepted: both files added to phase 3 |
| Recheck: a row could be dropped that did not close | accepted: only a row the door names as closed, phase 2 |

## Risks and rollback

- If a part other than these dominates on the host, criterion 6 fails and the new `disk.<part>` numbers name it.
  The lead then opens a row with those numbers; the criterion is not narrowed.
- The live proof needs a release after the land, and 2027-01-03 is a Sunday. The follow-up row of criteria 6 to 8 is due
  12 hours after the activation. If 20 runs in a row at load 30 have not happened by then, the supervisor reports the
  numbers it has with their load and keeps the row open.
- Rollback: revert the plan's merge on main. Nothing stored changes shape; the stamp file is ignored by older code.
