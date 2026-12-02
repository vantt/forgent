# Phase 1: Config root without Git; one edit distance

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-fzuhplcgan`, `p-xtawpgzvjy`, `p-koivzbpenm`.

## Inputs

- `plan.md` Outcome 1, criterion 1, and the Authority map rows for config and the edit distance.
- The three rows under `plans/backlog/`.
- `packages/component-authority/model/components.yaml` config row: the exceptions on
  `packages/config/rust/src/lib.rs` (`T2-workspace`, about line 190) and `src/config/facade.mjs` (held at kernel),
  with their reasons. Read only; phase 8 removes them.
- `plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md` (Held files, the stack table).
- `packages/config/rust/src/lib.rs`, `provider.rs` and `provider/` (the host provider, feature `host-provider`, which
  uses `fgos_git` at about `provider.rs:16`).
- `src/config/facade.mjs` (127 lines) and `packages/git/node-addon/src/config.rs` (the `config` namespace).
- Edit distances: `packages/config/rust/src/schema.rs:35`, `packages/distribution/rust/src/suggest.rs:6`,
  `packages/observe/rust/src/friction.rs:548`; `packages/host-runtime/rust/src/cli_args.rs`.
- `test/node-files-baseline.txt` (no new `.mjs`).

## Files it may write

`packages/config/rust/src/lib.rs`, `packages/config/rust/src/provider.rs`, `packages/config/rust/src/provider/**`,
`packages/config/rust/src/schema.rs`, `packages/config/rust/tests/**`, `packages/config/rust/Cargo.toml`,
`src/config/facade.mjs`, `packages/git/node-addon/src/config.rs`, `packages/host-runtime/rust/src/cli_args.rs`,
`packages/distribution/rust/src/suggest.rs`, `packages/observe/rust/src/friction.rs`, and its report under `reports/`.

## Steps

1. Move every `fgos_git` use out of `lib.rs` into the provider module, so the crate root holds only the config
   namespace entry and module wiring. Record in the report whether the provider module still calls Git; if it does,
   phase 8 gives that module its own named exception.
2. Move the rule logic of `facade.mjs` (anything beyond calling `nativeDoor().config[...]`, path lookup and
   marshalling) into the crate behind an existing or new `config` namespace entry in `node-addon/src/config.rs`.
   Keep the facade's exported functions and their results unchanged.
3. Put one `edit_distance` in `fgos-host-runtime` `cli_args.rs` (where the command line already suggests, or move the
   command-line suggester there). Make config, distribution and observe call it, and delete their copies.
4. cfg-gate the Unix-only config test code so `cargo check -p fgos-config --tests --target x86_64-pc-windows-msvc`
   builds.

## Verify

`cargo test -p fgos-config -p fgos-host-runtime -p fgos-distribution -p fgos-observe`; `cargo check -p fgos-config
--tests --target x86_64-pc-windows-msvc`; `node --test test/config/` (if present) and `node --test
test/architecture.test.mjs` pass. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
