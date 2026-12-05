# Phase 3: doctor --fix shows before it writes and keeps a backup

Capability: `code:implement`. Row: `p-68be2ae3`.

## Facts

`fgos doctor --fix --only <id>` already runs one fix (`4259868c5b`, tested in `apps/fgos/src/wiring/doctor/mod.rs`
about :513), and fixes still served by Node run under a 30 s limit (`FIX_DEADLINE`,
`apps/fgos/src/wiring/doctor/bridge.rs:40`). Missing: a dry run, a backup of a rewritten file, and a parse failure's
location. `packages/distribution/rust/src/agent_hooks.rs` (about :1046) rewrites a whole settings file with
`to_string_pretty`. About twelve doctor rows are still Node (`src/setup/registrations.mjs`); they are not edited here.

## Files

`apps/fgos/src/wiring/doctor/mod.rs`, `apps/fgos/src/wiring/doctor/bridge.rs`,
`packages/distribution/rust/src/agent_hooks.rs`, `docs/platform/packaging-distribution/spec.md`.

## Steps

1. `--fix --dry-run` lists each fix that would run and the files it would write, and changes nothing; the bridge does
   not call a Node fix on a dry run and lists it as "would run".
2. Before a Rust fix rewrites a file, it copies it to a timestamped backup beside it and names the backup in the result.
3. A file a doctor row cannot parse is reported with file, line and column.
4. The packaging spec states the three behaviours.

## Verify

`cargo test -p fgos doctor` and `cargo test -p fgos-distribution agent_hooks` pass.

## Rollback

Revert the phase commit.
