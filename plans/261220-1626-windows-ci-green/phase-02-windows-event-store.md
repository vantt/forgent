# Phase 2: The Event Store runs on Windows

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md` criterion 3; `reports/measurement.md` group "Event Store refuses" (75 Rust tests, 11 Node cases, plus the
  consumers that fail only because the store refuses: `fgos-questions` 38, `fgos-work-state`, `fgos-human-gate`).
- `docs/platform/event-store/spec.md` (read first, including its decision history on the macOS driver, row p-udfc3pk6f2),
  `packages/event-store/rust/src/lifecycle.rs` (`platform_supported`), `identity.rs` (`dev_ino`, `StoreIdentity`),
  `locks.rs` (`is_private_directory`, the 0700 lock directory), `fsio.rs`, `refs.rs`, `export.rs`.
- `packages/holder-lock/rust/src/borrow_windows.rs`: the lock guarantee on Windows already exists in `fgos-holder-lock`.

## Files it may write

`packages/event-store/**`, `test/event-store/**`, `scripts/event-store/**`, and `plans/261220-1626-windows-ci-green/reports/**`.
The doctor row `event-store-lock-dirs` is in phase 5's crate: record the change and hand it over.

## Steps

1. From the spec, list what the store needs from the platform: a native file identity of the store directory (volume
   serial and file index on Windows, in place of `dev:ino`), a private-directory check (a Windows ACL check in place of
   mode 0700), durable file writes (flush of a file; a directory cannot be flushed on Windows, so the spec's durability
   rule for the rename must be restated for it), atomic rename with replace, and the lock guarantee from `fgos-holder-lock`.
2. Add the Windows driver behind the existing platform switch: `platform_supported()` becomes true on Windows only when
   every item above is implemented and tested, and the identity and lock-directory functions get their Windows bodies.
   If the spec's durability claim cannot hold on NTFS exactly, record the weaker claim in the spec's decision history and
   in the report as a question for the owner (five-part form), and continue.
3. Run `cargo test -p fgos-event-store` on a Windows scratch run; fix every red test in the crate. Then run
   `-p fgos-questions -p fgos-work-state -p fgos-human-gate` to confirm the consumers' reds were the refusal.
4. Run the Node files under `test/event-store/**` on a Windows scratch run.

## Validation

Windows scratch run: `cargo test -p fgos-event-store` green, and the three consumer crates no longer fail on an
Event Store refusal. Linux and macOS: the crate stays green and its behaviour is unchanged.

## Risk and rollback

The store is the product's truth (law L3). A Windows write that is not durable is worse than a refusal: if any step cannot
be made durable the platform stays unsupported for that verb and the gap is named with a row. One revert per commit.
