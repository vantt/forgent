# Lead handoff, 2026-12-09 03:30 (head:lead-forgent-261208-1033-full-g-42050)

Local, untracked. Replaces lead-261208-1935-handoff.md.

## State
- Integration worktree `forgent-worktrees/261208-1033-full-gate-green-under-load-p10`, branch
  `full-gate-green-under-load/p10`: main d15bc30dc2 + p03 merge (c03b65a446) + phase 2 fix 71bb95bc75 + changelog
  6cffbe6c0c. Lead-verified: fmt clean, fgos-process 82 unit + all pass, holder-lock multiprocess 10/10.
- Phase 2 cause (proved from code + the round-3 "Absent" reproduction): ESRCH on /proc/<pid>/stat of a pid being
  reaped was read Unreadable; fix in packages/process/rust/src/platform/linux.rs (widen c-31015, criterion 3).
- Main e7de20ef6c: phase 6 done; 1, 2, 3 running.

## Host runs asked of the supervisor (all in the p10 worktree)
H1 phase 1: `node scripts/run-tests.mjs test/runner/loop.test.mjs test/runner/loop/*.test.mjs`, twice on an idle
   machine: per-file seconds (each < 300 s), pass/fail, any temp-dir leak line.
H2 phase 1: the same once with `--test-concurrency=6` beside `cargo test --workspace`: any `git-spawn-failed` (errno),
   and any `loop-verify-retry-breaker` exitCode 1 failure (its message now prints the logs).
H3 phase 1: `node scripts/test-proof-inventory.mjs --duplicates`.
H4 phase 2: 20 consecutive `cargo test -p fgos-holder-lock --test multiprocess` under load.
H5 phase 2: 20 consecutive `node scripts/run-tests.mjs test/holder-lock/facade-multiprocess.test.mjs
   test/holder-lock/hold-transport-borrow.test.mjs` under load.
H6 criterion 14: in main's `.fgos/config.yaml` `land.gates`, move the `cargo fmt --all --check` gate and the
   `node scripts/export-command-selectors.mjs --check` gate (unchanged, with their `when` lists) to sit directly
   before the `node scripts/run-tests.mjs test/architecture.test.mjs ...` gate, with the comment
   "# Cheap checks run before the test gates, so a red one refuses the land in seconds and its refusal names the
   repair."; land with `fgos land --paths .fgos/config.yaml`. The lead seat cannot write it (read-only).
Then the lead runs phase 10: two `fgos release check --worktree <p10>` on an idle machine, closing report, land p10.

## Review of p10 (03:25) and dispositions
- Duplicate world-base cleanup in mailbox-live-confined (two exit handlers after the p03 merge): accepted, fixed in
  671344a489 (one door: BASES/removeBases with retries). Lead-checked: node --check, no worldBases left.
- Two untested classify cases (PermissionDenied/NotFound with the pid gone): accepted, added in 671344a489; test passes.
- "Reaping zombie" window: rejected. A zombie's /proc/<pid>/stat stays readable (state Z); the read fails ESRCH only
  after the pid is unhashed, when kill(pid, 0) fails too, so exists is false. Any residual window answers Unknown,
  which only makes admission wait (safe).
H7 phase 3: rerun `node scripts/run-tests.mjs test/scripts/mailbox-live-confined.test.mjs` 5 times on the host in p10
   (the cleanup changed after the 5/5 runs): 19 pass and no `/tmp/mbx-confined-*` base left.
