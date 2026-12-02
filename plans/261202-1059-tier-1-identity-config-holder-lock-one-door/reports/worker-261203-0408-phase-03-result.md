# Phase 3 result: holder-lock Rust

## What changed, per step

1. **Stdio files on Unix.** `port.rs`: `borrowed_request` now takes the opened files and returns `MappedSpawn<'a>`;
   `BorrowStdio::Files` maps to `[Null, File(out), File(err)]` (append, create). New `open_stdio_files` opens them in
   `run_borrowed_posix`. The Unix refusal is gone. One proof: `borrowed_child_writes_its_stdout_and_stderr_into_the_named_files_on_unix`
   in `tests/borrow_io.rs`.
2. **Bounded cwd scan.** `route.rs`: `CwdResolver` resolves each distinct cwd once per scan on its own thread with a 2 s
   wait; a timeout makes the process's cwd unreadable (`cwd` added to `unreadable`). Errors keep the recorded path.
   `within()` no longer canonicalizes (Windows previously did it once per workspace directory). Output `cwd` still shows
   the recorded path. Tests: one canonicalization per cwd; a hung cwd is unreadable and not asked again.
3. **Windows status tests.** `status.rs`: the five tests no longer assume Unix (directory read is EISDIR on Unix, EACCES
   on Windows; path suffix built with `Path::join`; "free" accepts "unknown" where the platform cannot list holders).
   `release-assets-check.yml` now runs the whole `fgos-holder-lock --lib` on `windows-latest`;
   `holder-lock-cross-platform.yml` gets an explicit `--lib` step. Not run on Windows (CI only, criterion 4).
4. **One home rule.** `state_root.rs`: `home_from_os` (OsString, blank = unset, `HOME` then `USERPROFILE`), `home_from`
   (text adapter), `home_dir()`; `home_for_state_root` stays a thin delegate because `distribution/src/uninstall.rs`
   (outside scope) calls it. `machine.rs::home_dir(lookup)` now delegates to it, so config's own lookup is deleted.
   `HOME_VAR` stays as the name used in messages and by callers that read one variable. Vector test added for the blank
   rule. Changelog fragment `changelog.d/261202-1059-one-home-rule.md`.

## Verify

- `cargo test -p fgos-holder-lock -p fgos-config`: everything passes except two items that are not from this change:
  - `status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not` fails (0 problems, expected
    1). It is Linux-only and untouched; the holder here is the test process and is likely judged an fgOS host process
    because it runs inside an fgOS session (`FGOS_STATE_ROOT` pinned). Could not confirm by unsetting the variable (the
    command was refused in this sandbox), nor against a clean baseline.
  - `borrow_io::preexisting_recipient_is_killed_even_with_a_multi_page_kernel_lock_table` failed once under load and
    passed on both reruns (27/27 on a full `--test borrow_io` run): flaky.
- `cargo check -p fgos-holder-lock -p fgos-config --all-targets --target x86_64-pc-windows-msvc`: passes (two unused-import
  warnings in `status.rs` tests, not new).
- `cargo fmt -p fgos-holder-lock -p fgos-config` applied; it changed only files in scope.

## Needs a write outside the scope

- `packages/holder-lock/contracts/state-root.vectors.v1.json` vector `home-empty-string-is-set` still records the retired
  answer (empty `HOME` is set; root `.local/state/fgos`, source `home`). `tests/state_root_vectors.rs` carries an inline
  override for that vector (now `userprofile`). The JSON, and its Node mirror `src/holder-lock/state-root.mjs` plus
  `test/holder-lock/state-root.test.mjs`, must change to the new rule in a later phase, then the override is deleted.
- `HOME_VAR` callers outside this phase still name `USERPROFILE` on Windows only; harmless under the new rule.

## Question recorded

Does a module still call Git? Not asked of this phase's files; none of the touched files call Git.

## Fix round

Changes: status.rs fixed-row test restores `mainCheckout.outcome == "free"` and adds `holdersNote` to the expected keys exactly when `holders` is null; `assert_free_or_unlistable` now takes the instance and expects "unknown" iff its holders is null (parametric row only). Workflow `--lib` step dropped. `CwdResolver` resolves inline off Windows and uses `thread::Builder::spawn` (spawn error = unreadable) on Windows; the hang test is Windows-only. A cwd timeout sets only `view.cwd = None` (no duplicate "cwd unreadable"). Changelog: Fixed bullet removed, USERPROFILE fallback stated. Shared vectors: `home-empty-string-is-unset` plus three blank-HOME vectors; the inline override and the separate home-rule test are deleted; `stateRootFromEnv` treats blank HOME/USERPROFILE as unset, header comment updated.

Results:
- `cargo test -p fgos-holder-lock -p fgos-config`: all pass except `status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not` (inherited FGOS_STATE_ROOT, as expected; lib: 73 passed, 1 failed).
- The `env -u FGOS_STATE_ROOT` rerun was NOT done: the sandbox refused the command. Not verified.
- `cargo check ... --target x86_64-pc-windows-msvc`: Finished; two unused-import warnings in the status.rs test module (`Observed`, `ProcId`), not touched here.
- `cargo fmt --all -- --check`: ok.
- Node: 71 pass, 1 fail: `test/holder-lock/windows-facade.test.mjs` "stale work-directory sweep..." (sweepStaleWorkDirs returns 0, expected 1). That code is in src/holder-lock/hold-transport.mjs, untouched this round; probably the liveness probe in this sandbox, not diagnosed. The host-bin-path vector test passes.

## Census

Regenerated packages/git/contracts/mutation-census.v1.json with `node scripts/git-one-door-scan.mjs --write-census` (0 undeclared sites). Diff moved only payloadDigest and the hashes of files this branch changed (machine.rs, port.rs, route.rs, state_root.rs, status.rs, borrow_io.rs, state_root_vectors.rs, host-bin-path.mjs).

Tests: run-tests (git-mutation-census, host-bin-path, architecture) 114 pass / 0 fail; cargo test -p fgos-holder-lock state_root_vectors + borrow_io: all ok (1, 27, 1 passed).
