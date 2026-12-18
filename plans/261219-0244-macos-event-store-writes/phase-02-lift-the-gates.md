# Phase 2: lift the in-crate gates

## Inputs

- Phase 1's tip, pushed, and its green `event-store-macos` run.
- `packages/event-store/rust/tests/*.rs` files with `#![cfg(target_os = "linux")]`: legacy_import, read_memo,
  offline_sync, legacy_reader, seal_cas_race, three_clones, seal_publication, cursor_incremental, seal_checkpoint,
  shared_machine_id, branch_local_refs, checkpoint, walk_certified, v_event, reader_seal_stress, sync_unchanged_mirror,
  git_children, reader_review_regressions, lifecycle, read_head_children, sync_review; the `reader_support` and
  `sync_support` gates in `tests/all.rs`; the Linux gates inside `kill_append.rs` (lines 216, 296) and
  `append_recovery.rs` (line 769).
- The closing report of plan 261217-2009-macos-event-store-native-file-identity, "Named debt".

## Files this phase may write

`packages/event-store/rust/**`, `.github/workflows/event-store-macos.yml`.

## Steps

1. Remove every gate whose only reason was a Git write or the supported-platform switch (both now available on macOS).
   Keep a gate only where the test itself uses a Linux-only facility (`/proc`, `dm-flakey`, a signal or fd semantics
   macOS lacks); write on that gate the facility it needs, in plain words.
2. Push and read the run. For each failure, one cause, by the same three kinds as phase 1: fix the fixture, fix the code,
   or name another row. A test that needs the holder borrow (`borrow-unsupported`) is named and stays out until the
   holder-lock plan lands; do not edit holder-lock or fgos-git.
3. Repeat until the run is green or every red target has a named cause outside this plan. The seal and kill-append
   matrix must run on macOS (spec section 22 item 8 style evidence): record the test names that prove it.
4. Keep the one-proof rule: edit the existing tests in place; add none unless a macOS-only behaviour has no owner.

## Verify

- `cargo test --locked -p fgos-event-store` green on Linux, with no test lost: the count of tests run on Linux is not lower than before.
- `event-store-macos` run on the tip: green or red only on named causes; the lifted files' tests show `ok`.

Pass: all of the above.

## Rollback

Revert the commit; the gates return, the macOS run is back to the identity tests.
