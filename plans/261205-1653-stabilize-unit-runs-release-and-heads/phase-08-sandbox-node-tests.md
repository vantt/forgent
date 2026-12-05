# Phase 8: A confined seat can run the Node tests

Capability: `code:implement`. Rows: `p-dkkodseo63`, `p-or42hivv6m` (its remaining Node half).

## Facts

A confined `fgos run` seat cannot run a Node test: `loadNativeAddon` (`src/native/door.mjs`, about :46) answers
`git-addon-not-shipped` when `ownRelease(resolveActiveHostBin...)` finds no release manifest. The cargo half of
p-or42hivv6m is on main (`983e3876d3`, `core/config-standard/runner.yaml`); its node half is this row. The cause is not
proven: the cage may hide the release payload or drop `FGOS_HOST_BIN`. Cage binds are set in
`packages/execution/engine/src/confinement/driver/bwrap.rs`.

## Files

`packages/execution/engine/src/confinement/driver/bwrap.rs`, `packages/execution/engine/tests/confinement_driver.rs`,
`reports/phase-08-sandbox-node-tests.md`.

## Steps

1. Reproduce in a scratch directory under `.fgos/runtime/tmp/`: one confined round runs `node --test` on one small
   Node test; record the refusal text and which of the two causes it is.
2. If the cause is an environment variable the cage drops, or a path already inside the cage's allowed reads, fix it
   in `bwrap.rs` and add a `confinement_driver.rs` case.
3. If the fix needs a new sandbox read (the release payload outside today's binds), stop: write the report with the
   cause, file one owner question (`fgos questions ask`, five-part form, default "leave the cage as is; Node tests keep
   running at the land gate"), and name its id in the report. No change to `runner.confinement`.

## Verify

The report exists with the refusal text. With a fix: `cargo test -p fgos-execution-engine --test confinement_driver`
passes.

## Rollback

Revert the phase commit.
