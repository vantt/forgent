# Phase 8: whole-feature proof and land

## Context
All earlier phases merged into `plan/store-window-ledger`; `main` merged in. Criteria are in `plan.md`.

## Files owned
`open/tests/previous_release.rs` (extend), `open/tests/topologies.rs` (extend); fixes go back to the file's owner
phase, or here when its agent is gone.

## Steps
1. Map A1-A11 to the test that owns each; add only the missing ones. Do not duplicate a proof from phases 3-6.
2. Previous release, now with the real feature: A6 over git and link; A7 = roll back (also after a killed window
   push), write, let its retention run, upgrade, compare states.
3. Random three-machine run over real git with P=N and P<N, including a lost lease and a new machine (A2, A3, A8).
4. Size over 10 periods in a throwaway repository, then `git gc --prune=now` there only (A10).
5. Run the port conformance function against the git adapter if not already run.
6. `cargo test --workspace`; `fgos coding verify --base main`: no new red against the branch point. Build first as the
   project requires for the git addon; report any hook or cage refusal, do not work around it.
7. Land the plan branch once through `fgos land`. Then tell the allocator plan's lead what its branch must change
   (`plan.md`, "Dependency").

## Tests
The steps above; previous-release run is
`cargo test -p fgos-store-open --test previous_release -- --ignored` with `FGOS_PREVIOUS_RELEASE`.

## Risk
Main moves often: merge main, rerun the pre-land verify, land. Real stores and the real origin are never used.

## Rollback
Revert the land's merge commit; no window ref exists anywhere yet, so no state to clean.
