# Closing report: tiers 0-3 late rows (261203-1922)

Lead: head:lead-forgent-261203-1922-tiers-2c99a. Closed 2026-12-04.

## Outcome

All seven outcomes are delivered. The full gate (`fgos release check`, ticket c-356631-1796355219145) is green on the
integrated tip 2c95a2fdb5: `npm test` exit 0 and `cargo test --workspace` exit 0. Eight of the eleven source rows are
done; three stay open with a named reason (below).

| Phase | Landed | What changed |
|---|---|---|
| 1 | fa810394c8 | `activated_host_bin(project, release_root)` refuses a release outside, or equal to, `<state root>/releases` (symlink escapes included); `fgos_holder_lock::state_root::release_root()` is the one rule; every caller moved; owning proof `packages/host-runtime/rust/tests/activation.rs` |
| 2 | 9f31b40bde | credentials store uses `fgos_durable_file::is_own_temporary`; its copy is deleted |
| 3 | 05fd59b78b | `pkm-build-env` runs with no OS condition before every cargo step in both workflows |
| 4 | b71a01f26f | all eleven `src/git` modules (config.mjs included) refuse under a hot lock through `failIfInside` in `src/holder-lock/hot-guard.mjs`; one wiring proof in `test/git/inspect.test.mjs` |
| 5 | 503ac49b29 | the holder-lock status test holds the lock from a child without `FGOS_STATE_ROOT`, its spawn serialized against lock-holding tests |
| 6 | 21e9fe7ef5 | mailbox modules read through `shared::read_view`; every `apps/fgos` home lookup uses `fgos_config::machine::home_dir` |
| 7 | d8918b74ee, 06fe972f62, 17a347fef9 | `v-spawn-bench.mjs --cli-append`, self-staged release beside the fixture, run on the owner's host 2026-12-04 |
| 8 | this land | records, rows, this report |

## Acceptance criteria

1. [core] Met. Owning test in `packages/host-runtime/rust/tests/activation.rs` (inside accepted; outside, equal-to-root and symlink escapes refused); `cargo test -p fgos-host-runtime` green, and in the full gate.
2. [core] Met. `rg -n 'fn is_durable_temp' packages/execution` finds nothing; full gate green.
3. [core] Met. Step order checked in both workflow files (phase 3 report).
4. [debt-ok] Met. The first runs after the fix reach their test steps on all three OSes: process-containment 47191507438, holder-lock-cross-platform 47245279507. New causes are rows: p-j3hk6ybfvs (macOS `pre_exec` import in fgos-run-supervisor), p-255ethjzzt (Windows: fgos-git unix-only APIs, fgos-process Windows tests), p-a5t3cpjiec (ubuntu `head_request` test at line 2846).
5. [core] Met. `rg -n 'hotLockDepth\(\) > 0' src/git` is empty; wiring proof added; `test/node-files-baseline.txt` unchanged; full gate green.
6. [core] Met. `cargo test -p fgos-holder-lock` passed 16 of 16 runs with `FGOS_STATE_ROOT` set and 6 of 6 unset (lead, 2026-12-03).
7. [core] Met. Both `rg` checks find nothing; full gate green.
8. [core] Met. Owner's host run recorded in `reports/phase-07-event-store-gate-measurements.md` and cited in spec section 23.2 row 8. claim fits everywhere; move misses the section 17 p95 baseline at 1, 10 and 20 sessions (339/693/1188 ms against 125/290/480), settle at 10 and 20 (1375/2576 against 873/1556). The backlog door refused a separate gap row twice as a near duplicate of p-4cwsrjwf5f, so the gap is that row's remaining work (it stays open).
9. [debt-ok] Named debt, handed to the secretary: forge probe (p-ban7xykmtf) and the windows-x64 addon with APFS, NTFS and WSL2 power-loss runs (p-ychq22hffn).
10. [core] Met. Gate green on the merged tree; rows below.

## Rows

Done: p-ad5kajxfdq, p-l4xjlagbko, p-3tokhhkr3t, p-23svpbx35t, p-bf524ylx3o, p-eizmugbkd7, p-rjuyelsins, p-uph42aohh5.
Open: p-4cwsrjwf5f (the CLI append budget gap), p-ban7xykmtf and p-ychq22hffn (owner items).

## For the secretary (owner items)

1. Run `scripts/event-store/forge-probe.sh` with the owner's forge credentials (p-ban7xykmtf).
2. Choose which non-Linux platforms section 23.2 must cover, or narrow the spec (p-ychq22hffn).
3. The CLI append budget (p-4cwsrjwf5f): fix move and return's per-call cost, or set a section 17 budget for CLI-process appends.

## Rows opened by this plan

p-3zreemu6m3 (a unit's fallback attempt refused with binding mismatch after lane-pool-full), p-j3hk6ybfvs, p-255ethjzzt, p-a5t3cpjiec.

## Debt and notes

- Deferred review note (phase 6): four small path-to-text wrappers around the home rule in `apps/fgos` (`execution.rs`, `session_rotation_hook.rs`, `probes.rs`, `seat_binding.rs`); one text helper in `fgos_config::machine` would remove them. Cosmetic.
- Run friction seen: deepseek units stopped at the 10 MiB output limit (p-ldgg5up76w); a rerun's inherited edits were never committed (p-2zlv4bmufu), worked around with retry branches p05-r2, p05-r3, p06-r2, p07-r3; three lands needed `fgos git recover`.

## Cleanup

Kept by land or superseded, for the supervisor: `forgent-worktrees/261203-1922-tiers-0-3-late-rows-p01` (worktree-dirty-preserved, untracked reports only), and the superseded `-p05`, `-p05r2`, `-p06`, `-p07`, `-p07r2` (uncommitted copies of work that landed through the retry branches; `-p07r2` also holds a rewritten mutation census). Nobody deletes a dirty worktree without the supervisor's door.
