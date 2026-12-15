# Phase 1: Bound the ignored reads and name an overflow

## Inputs

- `plan.md` in this directory: the facts tables and the measured Git behaviour.
- `packages/git/rust/src/refs.rs`: `ignored_checkout_collisions` and its caller in the checked-out fast-forward.
- `packages/git/rust/src/land.rs`: `land_gate` (read only).
- `packages/git/rust/src/worktree.rs`: `ignored_entries`.
- `packages/git/rust/src/scoped_commit.rs`: the two `--ignored` listings, `checkout_bytes`, `is_store_path`.
- `packages/git/rust/src/driver.rs`: `child_failure`, `StepTimes`, `borrow_failure`, `invoke_input`, `capture`, and the
  test `output_ceiling_and_borrow_gate`.
- `packages/write-scope/src/lib.rs`: `prefix`, `overlaps`, `matches`.
- `docs/platform/git/spec.md`: sections 7, 8, 9 and 20.

## Files it may write

The phase's row in `plan.md`. The mutation census is generated: the land rebuilds it, never edit it by hand.

## Steps

1. **Write the failing tests first.** Add `packages/git/rust/tests/support/ignored_tree.rs` (Unix only): it fills one
   deep ignored directory with empty files until the full listing passes 64 MiB. Create the files relative to an open
   directory descriptor (`openat`) so the absolute path limit does not apply. The proven shape is 14 nested names of 240
   bytes and about 20,800 files. Use it in a `prepare_land` test in `land_crash_matrix.rs` and a scoped-commit test in
   `scoped_commit_sync.rs`. Run both on the base code, see `git-output-limit`, and keep that output for the report.
2. **Read A, `ignored_checkout_collisions`.** Make `ignored_entries` `pub(crate)` and use it in place of the full
   listing. An entry without a trailing `/` keeps today's comparison. For an entry `D/`:
   - an incoming path equal to `D` or an ancestor of it collides when `D` holds at least one non-directory;
   - an incoming path under `D/` is walked component by component with `symlink_metadata`: an absent component means no
     collision; a non-directory (file, symlink, other) collides; reaching the full path as a directory collides when
     that directory holds at least one non-directory;
   - the search for a non-directory stops at the first one, never follows a symlink, and an error other than not-found
     is a refusal.

   Return the path of the existing file, so the `.fgos` classification in `land_gate` still works. Look incoming paths
   up by range in the sorted set. Do not add `--no-empty-directory`.
3. **Prove the shapes in `refs_remote.rs`**, next to `ignored_checkout_collision_refuses_before_target_attempt`: same
   file; incoming file over an ignored directory; incoming file over an ancestor of one; incoming path through an
   ignored file; incoming path through an ignored symlink; a new sibling inside an ignored directory (allowed); an
   empty ignored directory (allowed); an ignored file beside an untracked one.
4. **Reads B and C, `scoped_commit.rs`.** Add one private helper that takes `writes` and returns the ignored files in
   scope, and call it from both places. Make `fgos_write_scope::prefix` public and pass each distinct prefix as
   `:(top,literal)<prefix>`, skipping a prefix that lies under another, plus `:(top,exclude,literal).fgos`. If any
   prefix is empty (an entry such as `**`), pass only the exclusion. Excluding `.fgos` loses nothing: `matches` never
   accepts a store path. Keep the existing `matches` filter on the result.
5. **Name the overflow, `driver.rs`.** Give stdout and stderr their own overflow flag. When a contained or a borrowed
   run ends in `git-output-limit`, add `command` (the subcommand and its `--flags`, cut at `=` and ending at `--`, never
   a path, URL or `-c` value), `stream` and `limitBytes` to `detail`, and set `diagnostic` to one line, for example
   `git ls-files --others --ignored passed 67108864 bytes on stdout`. Use one function for both routes. The land door
   already prints `diagnostic` (`from_git` in `packages/supervision/rust/src/land.rs`), so it needs no change. Extend
   `output_ceiling_and_borrow_gate`, and add one borrowed case to `publication.rs`.
6. **Spec and changelog.** In `docs/platform/git/spec.md`, state in sections 8 and 9 how the two checks read ignored
   files, correct the `borrow-output-limit: stderr` sentence in section 7, and add one entry to section 20 (cause,
   decision, what was reused). Add the changelog fragment with one `- Fixed:` bullet.
7. **Verify, then report** to `reports/` the red run of step 1, the green run, and the full and collapsed listing sizes
   measured in the main checkout.

## Verify

Before editing, run impact analysis on `ignored_checkout_collisions`, `invoke_input` and `prefix`. `invoke_input` runs
every Git child, so only its failure path may change.

```bash
cargo fmt --all --check
cargo clippy -p fgos-git -p fgos-write-scope --all-targets -- -D warnings
cargo test -p fgos-git -p fgos-write-scope
node scripts/test-affected.mjs run --base <branch point>
rg -n '"--ignored"' packages/git/rust/src
```

Pass: every command exits 0, the last one shows only the two places named in criterion 5, and the two tests of step 1
were seen failing on the base code.

## Rollback

Revert the phase's commits. Nothing persisted changes shape, so an older release reads every journal as before.
