# Phase 1: Bound the ignored reads and name an overflow

## Inputs

- `plan.md` in this directory: the facts tables and the measured Git behaviour.
- `packages/git/rust/src/refs.rs`: `ignored_checkout_collisions` and its caller in the checked-out fast-forward.
- `packages/git/rust/src/land.rs`: `land_gate` (only its call of the collision check changes).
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
2. **Read A, `ignored_checkout_collisions`: delete the list.** Give the function the old tip beside the new one; both
   callers have it (`req.target` in `land_gate`, `old` in the checked-out fast-forward). Then:
   - list the paths the move writes: `diff --name-only --no-renames --diff-filter=d -z <old> <new>`;
   - walk each one component by component with `symlink_metadata`, never following a symlink. An absent component means
     the path is free. A non-directory, or anything at the full path, is a hit. An error other than not-found is a
     refusal;
   - no hit: no collision, and no further Git call;
   - otherwise run `ls-files --others --ignored --exclude-standard -z --` with each distinct hit as
     `:(top,literal)<hit>`. Every path it prints is a collision. Tracked files that the move replaces are not printed.

   Pass the hit, never the full incoming path, so no pathspec reaches beyond a symlink. The returned paths keep today's
   meaning, so the `.fgos` classification in `land_gate` still works. Remove the whole-tree `ls-tree`.
3. **Prove the shapes in `refs_remote.rs`**, next to `ignored_checkout_collision_refuses_before_target_attempt`: same
   file; incoming file over an ignored directory; incoming file over an ancestor of one; incoming path through an
   ignored file; incoming path through an ignored symlink; a new sibling inside an ignored directory (allowed); an
   empty ignored directory (allowed); a tracked directory that becomes a file while an ignored file sits inside; a
   tracked file that becomes a directory (allowed); an ignored file beside an untracked one.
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
7. **Verify, then report** to `reports/` the red run of step 1, the green run, and the full listing size and the time
   of the new check, measured in the main checkout.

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

Pass: every command exits 0, the last one shows only the places named in criterion 5, and the two tests of step 1
were seen failing on the base code.

## Rollback

Revert the phase's commits. Nothing persisted changes shape, so an older release reads every journal as before.
