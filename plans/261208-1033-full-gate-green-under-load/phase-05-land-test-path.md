# Phase 5: land refuses an unrunnable --test path

Row: p-r6xet7742u.

## Inputs

- `packages/supervision/rust/src/land.rs:53` (test paths), `:165` (gate command placeholders), `:1604`
  (`{tests}` substitution); `apps/fgos/src/routing.rs:888` and `:1850-1866` (`--test` parsing; read only).
- `.fgos/config.yaml` `land.gates` (the `{tests}` gate runs `node scripts/run-tests.mjs ... {tests}`).
- `docs/platform/supervision/spec.md`.

## Footprint

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land*.rs`, `docs/platform/supervision/spec.md`.

## Steps

1. Decide what "a path the `{tests}` runner can run" means from data the land door already has: the path exists in
   the candidate and is a file the `{tests}` gate's runner accepts. Prefer a rule read from the gate's own command
   (a `node` runner accepts `.mjs`/`.js`/`.cjs`) over a hard-coded list elsewhere; write the rule in the spec.
2. Refuse before any gate runs, with a named code (for example `land-test-unrunnable`) and the path in the detail.
3. One test in `packages/supervision/rust/tests/land.rs`: a `.rs` `--test` path is refused by name and no gate ran.
4. Update `docs/platform/supervision/spec.md`.

## Verify

`cargo test -p fgos-supervision --test land` exits 0.

## Rollback

Revert the phase's commits.
