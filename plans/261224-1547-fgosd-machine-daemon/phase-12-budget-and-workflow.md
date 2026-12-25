# Phase 12: Budget, and the workflow on three systems

Criterion 15, and the three-system proof of criteria 1, 2, 3, 6. Runs in wave 3, beside phases 5 and 6.

## Inputs

- Phase 4; the budget table in section 6 of the discussion; `.github/workflows/holder-lock-cross-platform.yml`.

## Files it may write

`packages/fgosd/rust/tests/budget.rs`, `packages/fgosd/rust/Cargo.toml`, `.github/workflows/fgosd.yml`.

## Steps

1. `tests/budget.rs`: 20 projects, every row of the budget table, measured on a release build. The leak row replays 10,000 turns with a fake
   clock. OS process start time is printed, not judged. The short `fgosd pulse` children are printed apart from the two roles.
2. `.github/workflows/fgosd.yml`: Linux, macOS, Windows; on a push that touches these crates; no `continue-on-error`; runs the tests of
   `fgos-process` and `fgos-fgosd`, then the budget on a release build.
3. Fix what the first runs on macOS and Windows show, inside `packages/fgosd/rust` through the widen door when it is source.

## Verify

`cargo test --locked --release -p fgos-fgosd --test budget` here, and the workflow green on all three systems for the pushed plan branch (`gh run
view <id>`; record the id).

## Rollback

Revert the phase commit.
