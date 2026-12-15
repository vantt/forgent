# Ignored-read phase close evidence

## Scope and judgment

Checked tree: `df99e534d2` (includes follow-ups `51559ec5ac` and `8d04cbdb8e`). No `packages/*/src` file was edited in this worktree; no staging or commit was performed.

- Kept the borrowed Publication output-bound test: it uses a real blob over the existing 64 MiB limit, exercises the borrowed port, and checks the command, stream, limit and safe diagnostic. Added the one-line explanation of why contained driver tests do not prove this boundary; removed redundant implementation comments.
- Cut Git spec sections 7–9 to contracts and section 20 to one cause/decision/reuse/proof entry. Included submodule-ignore independence, non-UTF-8 names, ignored nested repositories, failed-check abandonment/pin release, and both older protection gaps.
- Reused existing collision, scope-prefix/matcher and failure-detail mechanisms; no new mechanism. Prior art confirmed with `git log -S` for `ignored_checkout_collisions`, `output_ceiling_and_borrow_gate` and `fn prefix` (origins `78429d1dda`, `dc6c912497`, `3ee9408910`).

## Red: new tests against old source

Temporary clone: `/tmp/fgos-ignored-red-ercsr8y0/repo`, beneath `${TMPDIR:-/tmp}`. Cloned current HEAD with `git clone --shared --no-checkout`, checked out detached HEAD, then restored **all 798** tracked `packages/**/src/**` files from `194bde17c937ab97dc0aa3ef86fc8fc1c9bc8679` using `git archive` piped to `tar -x` in the clone. The old and current source path sets are identical. Every restored file's `git hash-object` was checked against `194bde17c9:<path>`: zero mismatches. No production source in this worktree was changed.

The new test files and fixture remained identical to this worktree:

| File | SHA-256 |
|---|---|
| `packages/git/rust/tests/land_crash_matrix.rs` | `ed946e2ed28cb8f7ae1c802277a6d8010aab319b22d6d1915e257b1a194e5367` |
| `packages/git/rust/tests/scoped_commit_sync.rs` | `bc78b9fb2255b8cb6d10c9f4ce9efab2def877b57bbea9dd00a94aa48e1212cf` |
| `packages/git/rust/tests/support/ignored_tree.rs` | `d9d8210d563cf266495ebdc5f385a8d4ae3c007ffcc1e29ecd0c932c28386566` |

The fixture asserts its real full ignored listing exceeds 64 MiB. The scoped test covers both success and refused-hook rollback. Commands below ran inside the clone; literal harness output follows (compiler warnings omitted).

```text
$ cargo test -p fgos-git --test land_crash_matrix a_land_succeeds_when_the_ignored_tree_passes_the_listing_bound -- --exact --nocapture
running 1 test

thread 'a_land_succeeds_when_the_ignored_tree_passes_the_listing_bound' (2605) panicked at packages/git/rust/tests/land_crash_matrix.rs:1228:10:
called `Result::unwrap()` on an `Err` value: OperationError { code: Refused, cause: "git-output-limit", retryable: false, operation_id: None, receipt: None, exit_code: None, signal: None, stderr: [], detail: Some(Object {"path": String("contained")}) }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test a_land_succeeds_when_the_ignored_tree_passes_the_listing_bound ... FAILED

failures:

failures:
    a_land_succeeds_when_the_ignored_tree_passes_the_listing_bound

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 17 filtered out; finished in 1.51s

error: test failed, to rerun pass `-p fgos-git --test land_crash_matrix`

EXIT_CODE=101
```

```text
$ cargo test -p fgos-git --test scoped_commit_sync a_scoped_commit_ignores_a_tree_past_the_listing_bound -- --exact --nocapture
running 1 test

thread 'a_scoped_commit_ignores_a_tree_past_the_listing_bound' (2857) panicked at packages/git/rust/tests/scoped_commit_sync.rs:2404:31:
called `Result::unwrap()` on an `Err` value: OperationError { code: Refused, cause: "git-output-limit", retryable: false, operation_id: None, receipt: None, exit_code: None, signal: None, stderr: [], detail: Some(Object {"path": String("borrowed"), "diagnostic": String("borrow-output-limit: stdout")}) }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test a_scoped_commit_ignores_a_tree_past_the_listing_bound ... FAILED

failures:

failures:
    a_scoped_commit_ignores_a_tree_past_the_listing_bound

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 43 filtered out; finished in 1.60s

error: test failed, to rerun pass `-p fgos-git --test scoped_commit_sync`

EXIT_CODE=101
```

### Shared-target freshness correction

The clone inherited `CARGO_TARGET_DIR=/home/vantt/projects/forgent/.fgos/runtime/seat/cargo-target`. The first two clone commands exited 0 because archive-restored source mtimes were older than cached current artifacts. Those are **not** accepted as old-source evidence. Updating only the restored clone files' mtimes forced recompilation; the red runs above then failed on the intended bound.

On returning here, `cargo clean -p fgos-git` exited 0 but the old write-scope library remained cached. The first requested Git integration command and both first green attempts exited 101 with:

```text
error[E0603]: function `prefix` is private
    --> packages/git/rust/src/scoped_commit.rs:1462:44
     |
1462 |             .map(|write| fgos_write_scope::prefix(write))
     |                                            ^^^^^^ private function
```

`cargo clean -p fgos-write-scope` exited 0; the next Git test command recompiled both current packages and passed. No source workaround or test bypass was used. Temporary clone and raw logs remain under `/tmp/fgos-ignored-red-ercsr8y0`; no hand-rolled ignored-file deletion was used.

## Green: same tests here

Literal harness output, with repeated third-party compiler warnings omitted:

```text
$ cargo test -p fgos-git --test land_crash_matrix a_land_succeeds_when_the_ignored_tree_passes_the_listing_bound -- --exact --nocapture
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running tests/land_crash_matrix.rs (/home/vantt/projects/forgent/.fgos/runtime/seat/cargo-target/debug/deps/land_crash_matrix-e3eda7e9fa4073e4)

running 1 test
test a_land_succeeds_when_the_ignored_tree_passes_the_listing_bound ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 2.46s


EXIT_CODE=0
```

```text
$ cargo test -p fgos-git --test scoped_commit_sync a_scoped_commit_ignores_a_tree_past_the_listing_bound -- --exact --nocapture
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running tests/scoped_commit_sync.rs (/home/vantt/projects/forgent/.fgos/runtime/seat/cargo-target/debug/deps/scoped_commit_sync-7e4c7c9fc4315b6d)

running 1 test
test a_scoped_commit_ignores_a_tree_past_the_listing_bound ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 43 filtered out; finished in 3.25s


EXIT_CODE=0
```

## Read-only real-merge measurement

Measured 2026-12-15 in `/home/vantt/projects/forgent`, observed HEAD `ec1e76cee8781b28da70017a7cb6232506020d31`. Used its latest first-parent merge, `7b452a5aa4cee603bd74d60c066677066b7c7746` (`land land-ignored-collision-bounded/p01-fast`), against first parent `194bde17c937ab97dc0aa3ef86fc8fc1c9bc8679`.

This is a Python read-only replay of the new check's Git/filesystem operations, **not** an invocation of the private Rust function or an actual land. No ref, index, checkout file or journal was written. All Git commands used `git --no-optional-locks -C /home/vantt/projects/forgent`; timing uses `time.perf_counter()` around each stage. It measures the current checkout against that real merge's old/new trees, not a reconstruction of the checkout at publication time. It excludes driver containment, config validation and lock overhead.

| Read | Result | Seconds |
|---|---|---:|
| Full `ls-files --others --ignored --exclude-standard -z` | **64,569,716 bytes**, 567,857 NUL-delimited paths | 8.678634 |
| `diff --ignore-submodules=none --name-only --no-renames --no-relative --diff-filter=d -z <old> <merge>` | 11 written paths | 0.001367 |
| Component-by-component `os.lstat`, stopping at absence or first obstruction, never following symlinks | 11 distinct hits; all UTF-8 | 0.000107 |
| `ls-files --full-name --others --ignored --exclude-standard -z --` with sorted `:(top,literal)<hit>` pathspecs, grouped by 256 | 1 group, 0 bytes, 0 collisions | 0.004954 |
| **New check stages combined** | exit 0 | **0.006429** |

Filtering of queried results follows the merged code: keep paths having a hit as ancestor, or a returned repository directory containing a hit. The full listing size was measured without the driver's ceiling so its actual size is known; it is below 67,108,864 bytes on this observation. This is one observation under current machine load, not a benchmark guarantee.

## Verify commands and actual exit codes

All requested Verify commands ran in this worktree. Existing third-party `arraydeque` lifetime warnings appeared; Clippy still exited 0 with the requested warning policy.

| Command | Actual exit code | Evidence |
|---|---:|---|
| `cargo fmt --all --check` | 0 | No formatting diff |
| `cargo clippy -p fgos-git -p fgos-write-scope --all-targets -- -D warnings` | 0 | Completed dev check |
| `cargo test -p fgos-git --test publication --test refs_remote --test land_crash_matrix --test scoped_commit_sync` | 101 initially; **0 after cache correction** | 136 passed, 3 intentionally ignored helper tests |
| `cargo test -p fgos-write-scope` | 0 (both runs) | 19 passed; 0 doc tests |
| `rg -n '"--ignored"' packages/git/rust/src` | 0 | Three surviving reads, below |
| `git diff --check` | 0 | No whitespace errors |
| `node scripts/doc-health.mjs` | 1 before report creation | Sole finding: the link to this not-yet-created report; final recheck recorded below |

Literal successful suite summaries:

```text
land_crash_matrix:
test result: ok. 16 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 206.68s
publication:
test result: ok. 46 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 100.06s
refs_remote:
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.14s
scoped_commit_sync:
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.16s
```

The green run includes `a_borrowed_read_past_its_output_bound_names_the_read_the_stream_and_the_bound`, `failed_collision_check_releases_branch_for_a_later_fast_forward`, `incoming_gitlink_preserves_ignored_file_despite_submodule_ignore_configuration`, `names_outside_utf8_allow_tracked_updates_and_preserve_ignored_collisions`, and all three ignored nested-repository cases.

```text
$ rg -n '"--ignored"' packages/git/rust/src
packages/git/rust/src/refs.rs:666:                "--ignored",
packages/git/rust/src/scoped_commit.rs:1491:                "--ignored",
packages/git/rust/src/worktree.rs:409:                "--ignored",
EXIT_CODE=0
```

Refs and scoped-commit reads are pathspec-bounded; worktree removal retains its required whole-answer listing.

**Left to the lead's full gate, as assigned:** the `fgos-git --lib` suite and `scripts/test-affected.mjs` were not run. This report does not certify the full release gate, trunk-wide green, landing, or the activated-release live-proof criterion.

## Tooling and documentation door

Convention returned this report path via `fgos convention path --kind report --type implementation --slug ignored-collision-close --plan 261215-1038-land-ignored-collision-bounded --dir /home/vantt/projects/forgent --json`. Initial attempts without `--dir` or `--type` were refused; specifying both resolved it.

`fgos doc locate --draft-file docs/platform/git/spec.md --dir /home/vantt/projects/forgent --json` exited 1: `cannot write the locate profile: Read-only file system (os error 30)`. Grew the explicitly assigned existing Git spec sections after reading them and the merged code; no new maintained document was invented. Other sections are unchanged. The unavailable write door is not treated as successful locate evidence.

`fgos dispatch decide --for impact-analysis --dir /home/vantt/projects/forgent --json` exited 0 and reported configured/in-process GitNexus. No GitNexus MCP tool is exposed in this producer's tool set, so symbol impact evidence is degraded; reviewed the exact merged source and owning integration tests directly. No production mechanism changed in this assignment.

Final rechecks after report creation: `cargo fmt --all --check` exited 0; `cargo clippy -p fgos-git -p fgos-write-scope --all-targets -- -D warnings` exited 0; `node scripts/doc-health.mjs` exited 0 (the report link now resolves); `git diff --check` exited 0. `mdview open <path> --json` was attempted for both changed Markdown files; each exited 1 with `database error: attempt to write a readonly database` (error code 8). The sandbox prevents viewer indexing; neither file's content was altered to bypass that refusal.
