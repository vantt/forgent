# Phase 8: Land: one candidate, regenerate once, warm target pool, early refusal

Status: ready. Capability: code:implement. Criteria: 13 (land half), 14, 15 (debt-ok), 16.

## Inputs
- `plan.md` "Decisions taken in planning": Pool, not seeding; One candidate; Regenerate once; Early refusal by the
  same checks.
- `plans/261209-0854-land-and-disk-reliability/reports/target-isolation-measure.md`: why the per-candidate target was
  chosen (mtime staleness of overlapping candidates in one target).
- `packages/supervision/rust/src/land.rs` as phase 7 left it: `plan_outside_slot` (`build`, `rebuild!`, the two
  `regenerate` calls ~:2700-2725), `candidate_cargo_target` and the owner-file code (~:926-1000),
  `free_retained_candidates` (~:861), `regenerate` (~:3261), `run_logged`.
- Phase 1's `GateCandidate::apply_files` and `main_checkout_overlap` (`packages/git/rust/src/land.rs`).
- `packages/holder-lock/contracts/lock-registry.v1.json` (rows `lane` ~:101, `gate` ~:110: shape and ranks) and the
  holder-lock mutex API the merge slot uses.
- `apps/fgos/src/wiring/supervision.rs` `run_land` (`worker_start_hold`, ~:4364).
- `packages/supervision/rust/tests/land.rs`: `two_land_candidates_gating_at_once_compile_against_different_cargo_targets`
  (~:736), `a_regeneration_with_when_runs_only_when_a_landed_path_matches`, `moved_regeneration_input_regenerates_on_the_new_tip`,
  `an_unrelated_dirty_main_checkout_file_does_not_block_a_branch_land_with_a_footprint`.

## Footprint
- `packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`,
  `apps/fgos/src/wiring/supervision.rs`, `packages/holder-lock/contracts/lock-registry.v1.json`,
  `plans/261213-0816-land-and-run-fail-early-visible/reports/target-pool-measure.md`

## Steps
1. Impact: `plan_outside_slot`, `candidate_cargo_target`, `free_retained_candidates`, `regenerate`, `run_logged`
   (GitNexus when full; `rg` cross-check).
2. One candidate: in `plan_outside_slot` replace both `rebuild!` uses with `apply_files` on the one gate candidate
   (door files, then regenerated files); delete the macro.
3. Regenerate once: one `regenerate` call per attempt; apply its changed files in place; delete the second run and the
   "regeneration is not stable" refusal (no test owns it; say so in the commit).
4. Pool: one lock row `land-target` in the lock registry (mutex, two keys `<k>` = 0..1, rank above the merge slot's so
   the slot-first attempt may take it while holding the slot; follow the `gate` row's shape). Before `build` (and before
   the slot-first attempt's candidate), take a free slot without waiting, else wait up to `BUSY_CEILING_MS` showing
   phase `target-wait`, else refuse `land-target-busy` naming the holders. Hold it until the attempt's last gate ends,
   release it before the merge slot is taken on the optimistic path. `run_logged` exports
   `CARGO_TARGET_DIR=<main>/.fgos/runtime/land/cargo-target/pool/<k>` (a caller-named target is still kept; a paths
   land keeps the land target root). Delete `CANDIDATE_TARGETS`, `CANDIDATE_TARGET_OWNER`, `write_candidate_owner_once`,
   the owner-byte helpers and `free_orphaned_candidate_targets` with its tail step. If the registry needs a Rust or Node
   constant beside the JSON row, widen through `fgos supervisor widen` naming criterion 14.
5. Early refusal: at the start of each branch attempt, before the target slot or any candidate, call
   `main_checkout_overlap` with the land's paths (branch diff against the target) and refuse
   `main-checkout-dirty-overlap` at once; pass `worker_start_hold` into `LandPorts` as a capacity port from the wiring
   and call it before each attempt's candidate (refuse `capacity-held` as `run_land` does). `run_land`'s call-start
   check stays (one function, now also per attempt).
6. Tests in `packages/supervision/rust/tests/land.rs`:
   - retire `two_land_candidates_gating_at_once_compile_against_different_cargo_targets` and replace it with
     `two_land_candidates_gating_at_once_never_hold_the_same_target_slot_and_build_after_taking_it`: two lands gate at
     once on the fixture; they get different slots; a third waits (`target-wait`) and proceeds when one frees; each
     candidate's checkout creation time is after its slot's take (recorded through a test port); a caller-named target
     is kept. The commit names this test as the new owner of "concurrent candidates never share build output".
   - `an_attempt_builds_one_candidate_and_regenerates_once`: count candidate builds and regeneration runs through test
     ports (1 and 1) on a land that adds door files and regenerated files; extend
     `a_regeneration_with_when_runs_only_when_a_landed_path_matches` where it owns the count.
   - `a_land_onto_a_dirty_main_checkout_path_refuses_before_building_a_candidate` (no candidate built, no gate ran);
     the existing `an_unrelated_dirty_main_checkout_file_does_not_block_...` keeps owning the non-overlap case.
   - `a_land_below_the_disk_floor_at_its_second_attempt_refuses_before_that_candidate` (capacity port answers held on
     attempt 2).
7. Measure (criterion 15, debt-ok): after the lead's quiet-window host step, time
   `cargo test -p fgos-supervision -p fgos --no-run` in a fresh gate candidate into an empty target and into a warm pool
   slot (same commit, warm slot built once from the previous commit), three runs each, with the machine's load average;
   write `reports/target-pool-measure.md`.

## Verify
`cargo test -p fgos-supervision --test land` passes; `cargo test -p fgos --bin fgos wiring::supervision::tests` passes;
`rg -n "CANDIDATE_TARGET_OWNER|free_orphaned_candidate_targets" packages apps` prints nothing;
`cargo clippy -p fgos-supervision -p fgos -- -D warnings` is clean.

## Rollback
`git revert` the phase commit: per-candidate empty targets, up to three candidate checkouts and the double
regeneration return. Pool directories are build output; the land target trim removes them.
