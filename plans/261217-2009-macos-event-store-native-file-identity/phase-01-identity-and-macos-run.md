# Phase 1: add the macOS identity, keep writes refused, add the macOS run

## Inputs

- `plan.md` of this plan, sections Facts and Choices.
- `packages/event-store/rust/src/identity.rs` (`dev_ino`, `StoreIdentity::open`, `initialize_under_append_lock`),
  `append.rs` (`append`, `append_core`), `lifecycle.rs` (`platform_supported`).
- `packages/event-store/rust/tests/all.rs`, `common/mod.rs` and the test files it loads.
- `docs/platform/event-store/spec.md`: the paragraph "Moving a clone (`mv`) keeps its store id", and section 22.
- `.github/workflows/ci.yml`, job `cross-os-macos`: the setup steps and the `TMPDIR` setting to copy.

## Files this phase may write

`packages/event-store/rust/**`, `Cargo.lock`, `.github/workflows/event-store-macos.yml`,
`docs/platform/event-store/spec.md`.

## Steps

1. Run impact analysis on `dev_ino` and `append::append`, upstream. Put the result in the phase note.
2. In `identity.rs`, add a `target_os = "macos"` branch of `dev_ino` and narrow the refusing branch to the systems that
   are neither Linux nor macOS. The macOS branch:
   - takes the inode from `fs::metadata(path)`;
   - finds the mount point of `path` with `libc::statfs` (`f_mntonname`), because volume attributes are asked of the
     volume root;
   - reads the volume UUID there with `libc::getattrlist`, `volattr = ATTR_VOL_INFO | ATTR_VOL_UUID`, into a `repr(C)`
     buffer of a `u32` length and 16 bytes, and checks the returned length;
   - returns `<uuid as 32 lowercase hex digits>:<inode>`;
   - refuses with `EventStoreUnsupportedFilesystem` when the volume has no UUID (the call answers `ENOTSUP` or `EINVAL`,
     the length is short, or every byte is zero). Any other error stays an I/O error naming the call and path.

   Add `libc.workspace = true` under `[target.'cfg(target_os = "macos")'.dependencies]` in the crate's `Cargo.toml`. Say
   in a comment on `common_dir_dev_ino` what the string holds on each system; keep the field name, it is the stored format.
3. In `append::append`, refuse with `EventStoreUnsupportedPlatform` before anything is read or created when
   `platform_supported()` is false. Leave `append_masked`, `append_masked_with_fs` and `append_in_env` alone: they are the
   library surface the harnesses use. Confirm again that no production caller uses them; if one does, stop and report it.
4. Add two tests to `registry_identity_layout.rs`, the file that owns the identity:
   - `a_store_opens_after_its_volume_comes_back_under_another_device_number` (macOS only): create two small APFS images
     with `hdiutil`, attach the first at a directory in the test's temp dir, create a repository and its store on it,
     detach it, attach the second, attach the first again, and open the store. Assert that `st_dev` of the common
     directory changed, then that the store id is the same. Detach both images in a drop guard. If the number did not
     change, the case proves nothing: change how the fixture forces it, never drop the assertion.
   - `a_production_append_is_refused_where_the_store_does_not_run` (every system but Linux): `append::append` answers
     `event-store-unsupported-platform` and leaves no `store.json`.
5. Move the crate's test gates from "Linux" to what each test needs:
   - Remove `#![cfg(target_os = "linux")]` from `registry_identity_layout.rs`, `append_recovery.rs` and `kill_append.rs`.
   - In those three files and in the files with no gate today, gate only the tests that seal, sync or publish, or that
     call `append::append`, with a short comment naming the need: a Git write, or a supported platform.
     `branch_local_refs.rs` seals, so it needs the gate it lacks today. A test that uses `append::append` only for
     convenience may move to `append_in_env`.
   - Try the unit tests of `src/refs.rs` without their gate; they only read refs.
   - Leave the files that are about sealing, syncing or reading sealed history gated, with the same comment.
   - Where a fixture compares paths, resolve its temp root first: on macOS `/tmp` and `/var` are links.
6. Add `.github/workflows/event-store-macos.yml`: on `push` to any branch with paths `packages/event-store/**`,
   `packages/durable-file/**` and the workflow itself, plus `workflow_dispatch`. One job on `macos-latest`,
   `timeout-minutes: 30`, `contents: read`, the setup steps and `TMPDIR` of `cross-os-macos`, then the step
   `Event Store tests`: `cargo test --locked -p fgos-event-store --no-fail-fast`.
7. Update `docs/platform/event-store/spec.md` in place. In the moving paragraph: the identity on Linux is the device and
   inode, on macOS the volume UUID and inode, and why; a volume copied block by block is not told apart. In section 22:
   the crate has a macOS identity, but writes stay refused there until p-zsy3fmbcpd is done.

## Verify

- `cargo fmt --all -- --check` and `cargo clippy --locked -p fgos-event-store --all-targets -- -D warnings`.
- `cargo test --locked -p fgos-event-store`: green, and no test that ran on Linux before is missing.
- `cargo check --locked -p fgos-event-store --all-targets --target aarch64-apple-darwin`, and the same for
  `x86_64-pc-windows-msvc`: clean. If a toolchain target is missing here, say so; the macOS run then decides.
- `fgos coding test run --base <branch point>`: green.

Pass: all of the above. The macOS result is read in phase 2, not here.

## Rollback

Revert the phase commit. No stored data changes on Linux, and macOS has no production store.
