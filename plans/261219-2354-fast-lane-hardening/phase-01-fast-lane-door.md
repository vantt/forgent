# Phase 1: Fast-lane door: lock, land ready, claim after origin

Rows: `p-cogpl73u3o` (faults 1 and 2), `p-g7ncliattc`. Capability: `code:implement`.

## Inputs

- `plans/261219-2354-fast-lane-hardening/plan.md` (Current state, criteria 1-4).
- `plans/backlog/p-cogpl73u3o-*.md`, `plans/backlog/p-g7ncliattc-*.md`.
- `apps/fgos/src/wiring/supervision.rs`: `run_fast_lane`, `HostAdmission::admit`, the watcher lock (`WatcherLock`,
  `Resource::new("watcher", ...)`).
- `packages/supervision/rust/src/fast_lane.rs` (`check`, `Facts`, `render`), `packages/supervision/rust/src/wake.rs`
  (`admit_on_record`, `ready_plan_hold`).
- `apps/fgos/src/wiring/land.rs` `run_catch_up`; `docs/platform/supervision/spec.md` section Fast lane.

## Footprint

- `apps/fgos/src/wiring/supervision.rs`
- `apps/fgos/tests/supervision_verbs.rs`
- `packages/supervision/rust/src/fast_lane.rs`
- `packages/supervision/rust/tests/fast_lane.rs`
- `test/scripts/fixtures/fast-lane-plan/plan.md`
- `domains/coding/rust/tests/plan_check.rs` (only if it asserts the fixture's `running` status)

## Steps

1. Write the failing tests first: two concurrent calls leave two plans today (verbs test); a post-land failure leaves
   `running` in `plan.md` with no claim (fast_lane tests). Record each red run in the commit body.
2. Delete `Facts.lead` and the `running` branch of `render`; the render is always `ready` with no `lead`. Update the
   golden fixture and every test that read the `running` form.
3. Move the post-land sequence into one function in `fast_lane.rs` behind small ports (set record `ready`; does origin
   hold `<sha>`; claim and set `running`; start the lead), returning `admitted` or a named hold. It waits for origin
   within a bound and for a busy claim up to `fgos_holder_lock::BUSY_CEILING_MS`; any refusal after the land returns a
   hold and leaves the plan `ready` with no claim.
4. Wire it in `run_fast_lane`: the origin port fetches and checks that the remote trunk contains the landed
   `mainSha` (reuse `run_catch_up` and the land driver; add no new Git helper if one exists, search first); the claim
   port is `wake::admit_on_record`; the start port is the existing `HostStart`.
5. Take a machine-local holder lock (`Resource::new("fast-lane", .fgos/locks/fast-lane.lock)`, as the watcher lock)
   before the first catch-up and hold it to the end of the call.
6. Resume on retry: when `fast_lane::check` finds the row's only plan is a `lane: fast` plan that is `ready` with no
   claim, run the post-land sequence on that plan instead of refusing `row-already-planned`. Any other status still
   refuses.
7. Run the verify below.

## Verify

- `cargo test -p fgos-supervision --test all fast_lane` (or the crate's test target that holds `tests/fast_lane.rs`)
  and the fast-lane cases of `apps/fgos/tests/supervision_verbs.rs`; then `fgos coding test run --base <branch point>`.
- Pass: criteria 1-4 of the plan each have a green named test; no test was weakened.

## Rollback

Revert the phase commit on the plan branch.
