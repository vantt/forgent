---
id: ds-6xphbmx23w
title: "Discovery: The main checkout keeps about 460,000 ignored files: its own Cargo target is in no sweep, and old unit run directories outlive their retention"
status: settled
source:
  - p-v5hxptprim
created: 2026-12-24
case: wf-run-1798111861794-f0f28160
---

# Discovery: The main checkout keeps about 460,000 ignored files: its own Cargo target is in no sweep, and old unit run directories outlive their retention

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The retention sweep does run (stamp 2026-12-24 13:48) but can never remove most of what is old: it needs a unit.json, and head session directories and legacy asgn_* directories have none. On 2026-12-24 .fgos/assignments holds 3553 head-*, 1915 unit-run-* and 177 asgn* entries; by directory mtime older than 14 days they are 2509, 474 and 175. The checkout's own Cargo target is absent from the target list and trim. Compiler output inside run directories was found in two runs, each a worker's own build inside its outbox.

## 4. Quyết định đã chốt

**D1**

> Head session and legacy asgn_* directories are in scope: 'Done when' asks that each old run's reason for being kept is intended or fixed, and the recommended fix is a retention rule for closed, uncited attempts that have no unit.json.

**D2**

> Any removal of head directories must keep generation numbers from being reused: next_gen takes the first head-<persona>-<name>-<gen> that does not exist.

**D3**

> The checkout's own Cargo target joins the existing target budget door, not a new sweeper.

**D4**

> The budget trim removes only deps, build, incremental and .fingerprint, so the leftover mutation-checkout subdirectory needs its own removal through a door, never by hand.

**D5**

> The citation rule stays: run unit-run-1795055277552-a85436e8 is kept because tracked files under plans/ name it, including this item's own backlog row. Stripping compiler output from a run is a separate matter from removing the run.

**D6**

> Planning must still split the 474 old unit-run directories by keep reason (cited, names a case, unsettled, unreadable); this pass did not measure that split.

## Hand-off

**Outcome (the item as written)**

> The main checkout keeps about 460,000 ignored files: its own Cargo target is in no sweep, and old unit run directories outlive their retention
> 
> 
> # Why
> 
> Measured 2026-12-15 in the main checkout: 463,255 ignored files. Compiler output is about half of the path bytes: the land, release and seat targets under .fgos/runtime (about 90,000 files) and the checkout's own Cargo target directory (about 88,000 files). Unit run directories under .fgos/assignments hold about 210,000 files in 5,588 runs, with 505 runs touched in the last 24 hours. The size made lands fail with git-output-limit (p-w5meuxhkgy); plan 261215-1038-land-ignored-collision-bounded removes that dependency, but the files keep growing and cost disk, inodes and every tool that walks the tree.
> 
> # Done when
> 
> Every directory that holds compiler output in the main checkout has a named owner and a budget or a reaper, including the checkout's own Cargo target. Compiler output is not kept inside a unit run directory. The reason each unit run older than cleanup.runRetentionDays is still kept is known and either intended or fixed. The ignored file count is measured again and has dropped, with no run that a tracked plan cites removed.
> 
> # Notes
> 
> Facts: (1) run_targets and trim_land_target in apps/fgos/src/wiring/worktree.rs name only the land, release, seat, head and lane targets, never the main checkout's own one. (2) Its mutation-checkout subdirectory (28,023 files) has no reference left in tracked .mjs, .rs or .json files since commit d8743b4e8a moved mutation runs elsewhere, so it is a leftover. (3) 2,051 of 5,588 run directories have a modification time older than the 14-day default; the cause is not known: cited by a plan, not settled, or the sweep not running. (4) One run, unit-run-1795055277552-a85436e8, holds 8,768 compiler files in its outbox and is 26 days old. Budgets are in GiB, so they do not bound the number of files. Delete nothing by hand (rule destructive-cleanup).

**Verify command**

> cargo test -p fgos-distribution --test targets && cargo test -p fgos-run-supervisor --test controller_sweep && cargo test -p fgos-execution --test record_facts

**Evidence**

> apps/fgos/src/wiring/worktree.rs:387-393 - trim_land_target covers only land, release, seat and head directories
> packages/distribution/rust/src/targets.rs:118-145 - the target list holds land, release, seat, pool leftovers and worktree lanes, never <main>/target
> packages/execution/engine/src/unit_run/machine_reads.rs:100-125 - the sweep removes only settled, caseless unit runs, through remove_caseless_unit_run_at
> packages/execution/rust/src/run_facts/mod.rs:186-188 - a directory with no unit.json is kept as unit-record-missing; a find at depth 2 returned no unit.json under head-* or asgn*
> packages/run-supervisor/rust/src/controller/sweep.rs:113-127 - a run with no attempt, an unreadable close or run id, or an id cited by a tracked plan is kept
> CHANGELOG.md:622 - the retention sweep was introduced for settled `fgos run` directories only
> apps/fgos/src/wiring/head_session/start.rs:1155-1159 - next_gen picks the first generation whose directory does not exist
> CHANGELOG.md:607 - the trim removes only deps, build, incremental and .fingerprint
> .fgos/assignments/unit-run-1795055277552-a85436e8/producer/1/runs/01/outbox/build/CACHEDIR.TAG - a Cargo target inside an outbox; a second one is at unit-run-1797983039727-64adad4e/red-team/1/runs/01/worker-output/outbox/probe/target
> plans/261122-0800-red-tests-and-backlog-sweep/reports/environmental-reds.md:123 - a tracked plan names that 26-day-old run
> packages/execution/engine/src/confinement/policy/resolver.rs:525-536 - only a seat with workspace write gets a shared Cargo target; that this is why other seats build into their outbox is an inference
> rg over apps, packages, scripts and test finds no reference to mutation-checkout

Source: p-v5hxptprim

discussion: settled
