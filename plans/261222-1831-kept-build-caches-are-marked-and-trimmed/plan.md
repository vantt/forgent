---
contract: plan-v1
title: "Every kept build cache is marked, trimmed to its budget, and named when it cannot be"
status: running
blockedBy: []
footprint:
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261222-1831-kept-build-caches-are-marked-and-trimmed.md
  - plans/261222-1831-kept-build-caches-are-marked-and-trimmed/**
source:
  - p-orrtgr5733
created: 2026-12-22
lead: head:lead-forgent-261222-1831-kept-b-babcf
host: fg-server2-jdp2bv
base: 9e046a7080ce309efb3aebf03ce69610651744ba
---

# Every kept build cache is marked, trimmed to its budget, and named when it cannot be

## Outcome

The land, release, seat and head build caches always carry `CACHEDIR.TAG` by the time the trim looks at them, however
they were created. An idle cache over its budget is therefore trimmed back within it. A cache that cargo is still using is
left whole, including while cargo runs test binaries. When free disk is below the floor and a cache stays over its
budget, the keeper raises one event that names the cache.

## Facts this plan rests on

Read on main at `466c0d85c2` unless a line says otherwise.

- **Cause.** `trim_to_budget` (`packages/distribution/rust/src/targets.rs`) returns `Unmarked` for a directory without the
  tag. Cargo writes the tag only into a directory it creates itself. fgOS creates the seat cache first
  (`seat_target_resource` in `packages/execution/engine/src/confinement/policy/resolver.rs`) and the release cache first
  (`recipe_command` in `packages/run-supervisor/rust/src/head_request.rs`), and neither writes the tag.
- **Still happening.** On 2026-12-22 `.fgos/runtime/seat/cargo-target` on this machine had no tag and held 22 GiB against
  a budget of 20. The release and land caches did not exist.
- **Silence.** `sweep_targets` (`apps/fgos/src/wiring/supervision.rs`) counts only states starting with `failed`.
  `kept: no CACHEDIR.TAG` and `kept: in-use` pass as success.
- **One place trims.** `trim_land_target` (`apps/fgos/src/wiring/worktree.rs`) is the only caller of
  `trim_shared_to_budget_and_floor`. It runs after `worktree remove`, on `worktree targets --reap` (every keeper run), and
  in the below-floor sweep.
- **Prior art.** `fgos_git::write_cachedir_tag` is the one marker door and never overwrites. `mark_head_dir` already
  repairs a head cache, but only just before a reap, not before a trim.
- **Marking alone would break running tests.** `in_use_by_process` looks for an open handle on the directory or on a
  profile's `.cargo-lock`. Measured on 2026-12-22 with cargo 1.99.0 and a scratch crate: cargo holds the lock files during
  the build and none of them while the test binary runs. A marked seat cache would then read as idle in the middle of a
  worker's tests, and the trim could delete a binary cargo is about to start. `p-zxccxoyqpj` records this failure for the
  release cache, which since then is protected by an open handle that `recipe_command` keeps. Seat and head caches have
  no such protection.
- **The scan needed already exists.** `fgos_process::facts::scan` returns each process's executable and chosen environment
  variables.
- **An event id is accepted once.** `Queue::raise` (`packages/supervision/rust/src/queue.rs`) answers `Duplicate` for an
  id already in its history, handled or not. A fixed id would report a cache once and then never again, and would not tell
  two machines apart.

## Approach

Chosen: write the tag inside `trim_shared_to_budget_and_floor`, just before trimming. It covers all four kinds of cache
and both cases of the row (a new directory and an old one) in one place.

Rejected:

- Writing the tag where each cache is created. It needs a change in two more crates, one of them the confinement engine,
  and does not repair a directory that already exists.
- Dropping the tag check in `trim_to_budget`. The check keeps the trim away from a directory that is not a cargo cache.
- An open handle held for a seat's whole life, as the release cache has. While workers follow one another the cache would
  never be idle, so it would never be trimmed.

## Acceptance criteria

1. [core] A kept cache without `CACHEDIR.TAG`, new or already filled, carries it after a trim, and an idle one over budget
   ends within its budget. The seat, release and land caches go through the same function. A symlinked cache directory gets
   no tag and is not trimmed. Test: `packages/distribution/rust/tests/targets.rs`.
2. [core] A cache is judged in use while a `cargo` process has it as `CARGO_TARGET_DIR`, and while a program inside it
   runs. A process that only has the variable set, such as an idle agent's shell, does not count. Tests:
   `packages/distribution/rust/tests/targets.rs`, and one unit test in `packages/distribution/rust/src/targets.rs`.
3. [core] Below the disk floor, each cache still over its configured budget after the trim raises one event naming the
   cache, its size, its budget and why it was kept. A second sweep the same day adds none; the next day, or another
   machine, raises its own. A cache within its budget raises none. Tests: the unit tests in
   `apps/fgos/src/wiring/supervision.rs`, and one wiring test in `apps/fgos/tests/supervision_verbs.rs`.
4. [core] The two platform specs and one changelog fragment state the new behaviour. Check: read
   `docs/platform/packaging-distribution/spec.md` ("Closed-lane cargo targets") and `docs/platform/supervision/spec.md`
   ("Disk sweep of the keeper run").

## Non-goals

- The developer cache at `CARGO_TARGET_DIR` in a person's shell: `p-3h3wwbka2r`.
- `.fgos/runtime/git-addon`. It holds staged addon copies, not a cargo cache, and
  `scripts/lib/git-addon-stage.mjs` already prunes it by age.
- Refusing a prune while the release lock is held: `p-2iiybjxz35`. Criterion 2 narrows that problem but does not close it.
- An event when a land holds the merge slot, because then no cache is measured. The next keeper run tries again.
- Event ids of the other sweep steps. They have the raise-once defect too: `p-krvypnakvz`.
- New config keys, new verbs, or a change to any budget.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| writing the tag before a kept cache is trimmed | `packaging-distribution` | grows `trim_shared_to_budget_and_floor`; the tag itself stays with `fgos_git::write_cachedir_tag` |
| judging a cache in use from the running cargo processes | `packaging-distribution` | grows `in_use_by_process`; the process facts stay with `process` |
| raising an event for a cache kept over its budget | `supervision` | grows `sweep_targets`, through the existing `raise_tending_failure_with_detail` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Mark, judge and trim](phase-01-mark-judge-and-trim.md) | - | packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/worktree.rs, docs/platform/packaging-distribution/spec.md | 1 | draft |
| 2 | [Name the cache that stays over budget](phase-02-name-the-kept-cache.md) | 1 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/supervision/spec.md, packages/git/contracts/mutation-census.v1.json, changelog.d/261222-1831-kept-build-caches-are-marked-and-trimmed.md | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land 261222-1831-kept-build-caches-are-marked-and-trimmed/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Two sequential phases with one land at the end: phase 2 reads the field phase 1 adds, and one land keeps the marking and
the in-use check together, so no release trims a seat cache without the check.

## Owner questions

None. `q-jabsih4acf`, the one-time cleanup on fg-server2, closed on its default; this plan needs no answer from it.

## Risks and rollback

- **The first trim after release deletes several GiB** from caches that were skipped until now. Only cargo output goes,
  oldest first, and the cost is a rebuild.
- **A build that starts right after the in-use check** can still lose an old file. The gap is as long as the trim itself,
  as it is today for the caches that already carry the tag.
- **A cargo run without the variable** is also seen when the `.cargo/config.toml` above its working directory names the
  cache by absolute path, as fgOS writes it in every unit worktree. One that names it another way (`--target-dir`, a
  relative path in the file) is seen while it builds and while a test binary runs, but not between two test binaries.
- **On Windows no cache can be proven idle**, today as after this plan: every cache is kept whole. It is still marked, and
  one that stays over its budget below the disk floor is named by the event.
- **Rollback**: revert the plan's land commit. A tag already written is harmless and no stored data changes shape.
