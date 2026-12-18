# Phase 1: app tests install executables through one door; the mailbox body test owns its repository

## Inputs

- `reports/planner-261218-1525-land-gate-failed-causes.md`, group B (why: ETXTBSY, `text file busy`, when a test
  writes an executable and runs it while another thread's fork still holds the file open for writing).
- The door: `packages/process/rust/src/test_support.rs` (`install_script`, `install_executable`; feature
  `test-support` of `fgos-process`). Prior use: commits `443f93c6f9` (gateway_control) and `ca923530ac` (execution
  engine, git, questions_head).
- Sites: every `.rs` file under `apps/fgos/` and `apps/fgctl/` that writes a file, makes it executable (a `0o7xx`
  mode) and then runs it. Inventory with
  `rg -l 'from_mode\(0o7[0-7][0-7]\)|mode\(0o7[0-7][0-7]\)' apps/fgos apps/fgctl -g '*.rs'`, then keep the files
  that run what they wrote (36 candidate files on 2026-12-18; a file that only makes a directory or never runs the
  file is not a site).
- `apps/fgos/src/wiring/mailbox_body.rs`, test
  `a_body_is_read_from_the_senders_mirror_and_a_missing_ref_or_blob_is_expired` (friction `test-flake-under-load`,
  2026-12-17 and 2026-12-18: `git-driver-io: No such file or directory` under the full parallel run, green alone).

## Footprint

`apps/fgos/src/**`, `apps/fgos/tests/**`, `apps/fgctl/tests/**`. Not `Cargo.lock` and not any `Cargo.toml`: both
crates already depend on `fgos-process`; if one lacks the `test-support` feature, stop and hand the crate to phase 2,
which owns `Cargo.lock`.

## Steps

1. Build the site list as described in Inputs, and record it in the phase commit message body as a count (the paths
   go in the lead's phase note in the plan directory, not in a commit message).
2. At each site, replace the write, the mode change and any `retry_on_busy` wrapper around that one write with
   `fgos_process::test_support::install_script(path, bytes)` (or `install_executable` for a file that already
   exists). Keep every assertion as it is. Do not add a retry, a sleep or a skip.
3. Prove the mailbox body failure's cause before you change it: run the `fgos` bin unit tests twice at the same time
   (`cargo test -p fgos --bin fgos wiring::` in two shells) and once alongside `cargo test -p fgos --test
   supervision_verbs`, and read which path is missing. The likely cause is the shared directory name
   `fgos-body-mirror-<pid>` under the system temp dir, which another run or test removes. Fix the cause: a directory
   no other run can name (the crate's existing tempdir helper, or `CARGO_TARGET_TMPDIR` as `41f82483a9` did).
4. Run the stress proof: each test this phase touched, 20 runs, with `cargo test -p fgos` running in parallel the
   whole time. Zero failures. Write the counts into `reports/phase-01-stress.md` in the plan directory.

## Verify

- `fgos coding test run --base <plan branch point>`: green.
- `rg -n 'from_mode\(0o7[0-7][0-7]\)' <each site from step 1>` shows no write-then-run left outside
  `install_script`/`install_executable` (directories and files that are never run may stay).
- The stress counts from step 4: 0 failures.

## Rollback

Revert the phase commit on the plan branch. Tests only, plus the test module of `mailbox_body.rs`; no production
behavior changes.
