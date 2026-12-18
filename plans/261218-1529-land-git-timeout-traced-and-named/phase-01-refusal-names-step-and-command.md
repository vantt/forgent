# Phase 1: A land refusal names its land step and the Git command that ran out of time

Capability: `code:implement`.

## Inputs

- `plan.md` of this plan: Outcome, Facts, criteria 1 and 2.
- `docs/platform/land/spec.md` (the refusal record) and `docs/reading-map.md`.
- `packages/land/rust/src/land.rs`: `LandRefusal` (around line 130), `at` and `from_git` (around 180-200), the step
  trail `outside_step` (around 615), `sync_target` (around 780-880), where `sync` is run (around 1469).
- `packages/git/rust/src/driver.rs:299-325`: `StepTimes::stamp`, which puts `detail.command` and `detail.steps`
  (`step`, `prepare_ms`, `spawn_ms`, `run_ms`) on a `git-timeout`.
- `apps/fgos/src/wiring/land.rs:300-345` (the refusal detail and "steps reached") and `:616` (where
  `refusal::record` is called); `apps/fgos/src/wiring/land/refusal.rs` (`step_of`, `record` and its tests).
- `packages/supervision/rust/observe-kinds.json:15` (the step value list).

## Footprint

- `packages/land/rust/src/land.rs`
- `packages/land/rust/tests/land.rs`
- `apps/fgos/src/wiring/land.rs`
- `apps/fgos/src/wiring/land/refusal.rs`
- `packages/supervision/rust/observe-kinds.json`
- `packages/land/rust/observe-kinds.json`
- `apps/fgos/src/wiring/supervision.rs`

## Steps

1. Run impact analysis on `from_git`, `at`, `LandRefusal` and `step_of` (`fgos dispatch decide --for
   impact-analysis --json` decides the posture) and note the callers.
2. In `from_git`, when the Git error carries `detail.command` and `detail.steps`, append them to the refusal detail
   in one line a person can act on, for example `git status --porcelain=v2 ... ran out of time: prepare 3 ms, spawn
   40 ms, run 120002 ms`. Command text only (subcommand and flags, as the driver records it), never values.
3. Make the refusal carry the land step it arose in. The land's own step trail is the source: the step running when
   the refusal was raised is the last step `outside_step` records (the trail already includes the failing step, as
   "steps reached: sync 54484 ms" shows). Pass that name to `refusal::record` (for example by passing the trail the
   wiring already holds in `outside`), and keep the `at(...)` label (`fast-forward main`, `fetch`, `push`) in the
   friction detail as the sub-step. `step_of` stays only as the fallback when no step was reached; refusal codes that
   map to `fast-forward` or `push` today and arise inside a recorded step take the recorded step.
4. Widen the value list of `fgos.land.refusal.step` in `observe-kinds.json` to every step name the land records
   (read them from the `outside_step(` and `hold.step(` call sites), plus `prepare`. A record with an old value stays
   valid.
5. Extend the owning tests, no new test file: in `refusal.rs`, the test that reads the step a code carries
   (`a_base_overlap_is_a_conflict_at_the_prepare_step_...`) now proves a refusal inside `sync` is recorded at `sync`
   and one before any step at `prepare`; rename it to say so. In `packages/land/rust/tests/land.rs`, prove a Git
   deadline failure reaches the refusal detail with its command and step times (a fake Git port that answers a
   `git-timeout` with the driver's detail shape).
6. Read the new refusal line once through the dev host to check it reads plainly: `npm run fgos:dev -- land --help`
   needs no change; no new flag.

## Verify

- `cargo test -p fgos-land`
- `cargo test -p fgos refusal`
- `fgos coding test run --base <branch point>` (the affected tests).

Pass: all green; no other test changed.

## Rollback

Revert the phase commit on the plan branch. The observe-kinds list only widened, so records written meanwhile stay
readable after the revert.
