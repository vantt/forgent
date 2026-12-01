# Phase 4: One random-bytes door

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-edapguuh6j`.

## Inputs

- `plan.md` Outcome 4, criterion 6, and the Authority map row `declare: door random-bytes`.
- The row under `plans/backlog/`.
- Current readers: `packages/identity/rust/src/text.rs` (`random_bytes`, 8-25, `random_hex128` 41),
  `packages/process/rust/src/containment/windows.rs` (`random_token`, about 210-214, `BCryptGenRandom`),
  `packages/config/rust/src/machine.rs` (about 192), `packages/terminal-control/rust/src/core.rs` (about 103),
  `packages/mailbox/rust/store/src/record/os_ids.rs` (`RANDOM_DEVICE`, 8). All four crates already depend on
  `fgos-process`.
- An existing door row for shape, for example `packages/component-authority/model/doors/process-identity.yaml`.

## Files it may write

`packages/process/rust/src/random.rs` (new), `packages/process/rust/src/lib.rs`,
`packages/process/rust/src/containment/windows.rs`, `packages/identity/rust/src/text.rs`,
`packages/config/rust/src/machine.rs`, `packages/terminal-control/rust/src/core.rs`,
`packages/mailbox/rust/store/src/record/os_ids.rs`, `packages/component-authority/model/doors/random-bytes.yaml`
(new), the `Cargo.toml` of process, identity, config, terminal-control and mailbox store, `Cargo.lock`, and its
report.

## Steps

1. Add `fgos_process::random::fill(&mut [u8]) -> io::Result<()>`: `getrandom(2)` on Linux, `getentropy` on macOS
   (or `/dev/urandom` in this one file only), `BCryptGenRandom` with the system-preferred RNG on Windows. Export it
   from `lib.rs`.
2. Move every reader onto it and delete its own source. Identity keeps `random_bytes`/`random_hex128` as thin
   callers if other code names them.
3. Drop a now-unused `windows-sys` feature or dependency from a crate's `Cargo.toml` only when nothing else in that
   crate uses it, and keep `Cargo.lock` consistent (`cargo metadata --locked` passes).
4. Add the door row `random-bytes.yaml` with patterns `BCryptGenRandom` and `/dev/urandom`, allowed only in
   `packages/process/rust/src/random.rs`.

## Verify

`cargo test -p fgos-process -p fgos-identity -p fgos-config -p fgos-terminal-control -p fgos-mailbox` passes;
`cargo check -p fgos-process -p fgos-identity -p fgos-config -p fgos-terminal-control -p fgos-mailbox
--target x86_64-pc-windows-msvc` passes; `node --test test/architecture.test.mjs` passes with the new door row;
`rg -l 'BCryptGenRandom|/dev/urandom' --glob '*.rs'` lists only `random.rs`.

## Rollback

Revert the phase's merge commit.
