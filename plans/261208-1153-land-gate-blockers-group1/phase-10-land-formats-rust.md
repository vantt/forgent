# Phase 10: The land formats Rust

Capability: `code:implement`. Row: `p-zeudjtunww`. Acceptance criterion 7. Waits for the owner's answer to Q2 of the plan
(`land` is a protected config key); the phases that Q2 does not touch do not wait. Depends on phase 2 (same
`.fgos/config.yaml`).

Facts already on main, so nothing is built for them: the land merges the trunk itself, and a conflict in a file
`land.regenerate` declares (the mutation census included) is settled by the regeneration, proven by
`a_conflicting_census_lands_regenerated` in `packages/supervision/rust/tests/land.rs:334`. A lead merges the trunk only
on `land-conflict-aborted` (fgos-lead skill). The remaining loss is `cargo fmt --all --check`, a land gate that
nothing runs for the lead.

## Inputs

- `.fgos/config.yaml` `land.regenerate` (run: `npm run build:skills && node scripts/export-command-selectors.mjs &&
  node scripts/git-one-door-scan.mjs --root . --write-census && fgos authority render`; files list; `when` globs) and
  `land.gates` (`cargo fmt --all --check` for Rust paths).
- `packages/supervision/rust/src/land.rs`: regenerated files are exempt from the footprint judge only through the
  regeneration the land performs (about line 1519, 1895). Read only here.
- The owner's answer to Q2.

## Footprint

`.fgos/config.yaml`, `test/config/land-regenerate-formats-rust.test.mjs`,
`changelog.d/261208-1153-land-gate-blockers-land-format.md`.

## Steps

1. After the answer is A: through `fgos config patch` (the supervisor's host step in the plan), append `&& cargo fmt
   --all` to `land.regenerate.run` and add `apps/**/*.rs`, `packages/**/*.rs`, `test/**/*.rs` to `land.regenerate.files`
   and keep `when` to the Rust and code globs; the format gate stays as the backstop. Answer B: this phase is
   `withdrawn`, and the lead skill's close step instead says "format before the release check" (a prose change, outside
   this footprint, named debt).
2. The test reads the real project config (through the config door, not a private parser), asserts the run command
   contains `cargo fmt --all` and the files list covers the Rust globs the `cargo fmt --all --check` gate watches
   (so a regenerated file can never be refused as outside the footprint for that reason), and runs the command's format
   step on a fixture crate with an unformatted file, asserting only whitespace changed.
3. Changelog fragment.

## Verify

Owning proof: `node --test test/config/land-regenerate-formats-rust.test.mjs`. The live proof is the first branch land
of the integration phase carrying an unformatted Rust file (there is none planned; the proof is recorded if one
occurs, otherwise only the test proves it, and the closing report says so).

## Rollback

`fgos config patch` back to the previous `land.regenerate` (the old text is in the supervisor's host-step record), or
revert the commit.
