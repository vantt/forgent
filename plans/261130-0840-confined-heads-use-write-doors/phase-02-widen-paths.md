# Phase 2 — Widen keeps every path

Host side of criterion 2 (p-3w52u3aw72). Capability: `code:implement`.

## Inputs

- Backlog row `plans/backlog-archive/p-3w52u3aw72-supervisor-widen-keeps-only-the-last-path.md`
- `packages/host-runtime/rust/src/cli_args.rs:5,83-138` (a flag is kept once unless the verb lists it repeatable)
- `apps/fgos/src/wiring/supervision.rs:254-262` (the widen verb), `packages/supervision/rust/src/portfolio.rs`
- `src/cli/command-registry.mjs` (`supervisor.widen.parameters.properties.path` is `type: 'string'`)
- `packages/host-runtime/contracts/command-manifest.json` (help text)

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/portfolio.rs`,
`src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json`,
`test/cli/subcommand-flag-drift.test.mjs`.

## Steps

1. List `path` as repeatable for `supervisor widen` the way other verbs declare repeatable flags (find one with
   `rg -n repeat apps/fgos/src/wiring`); do not edit `cli_args.rs` unless no such declaration exists.
2. Pass every path to the portfolio widen in one call, so one commit carries them all.
3. Change the registry schema of `path` to an array of strings; regenerate or align the manifest help so help and
   schema agree.
4. Extend the existing widen test in `apps/fgos/tests/supervision_verbs.rs`: two `--path` flags, both in the
   footprint, one commit.

## Verify

`cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos-supervision --test portfolio`,
`node --test test/cli/subcommand-flag-drift.test.mjs` pass.

## Rollback

Revert the phase commit.
