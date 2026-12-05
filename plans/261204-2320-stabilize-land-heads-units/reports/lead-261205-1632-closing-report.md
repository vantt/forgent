# Closing report: plan 261204-2320 stabilize land, heads and units

All eleven phases are done. The full gate is green on the integrated tree: `fgos release check --worktree
<phase-11 worktree>` (ticket `c-192361-1796469677423`, tip `9fbcf929f1`, main at that time plus this plan's row and
changelog edits). `npm test` passed 6,667 tests with none failing, and `cargo test --workspace` exited 0. Six of
the nine source rows are done; three stay open on purpose: p-owuhoifa2p (waits on activation), p-jiiyn2oteu
(the owner's promotion rule) and p-siwamt2owf (the owner's choice).

## Acceptance criteria

| # | Result | Evidence |
|---|---|---|
| 1 [core] | met | p01 `c8d80c986f`, p01b `1c9e9058f3`; `reports/phase-01-land-leaves-main-clean.md`; incidents' checkout state in `reports/supervisor-261205-0406-land-incident-checkout-state.md` |
| 2 [core] | met | p02 `2937106e93`; `reports/phase-02-chosen-tests-fresh-release.md` |
| 3 [core] | met | p03 `b88dc5f0f8`; `reports/phase-03-contract-check-reads-within-limit.md` |
| 4 [core] | met | p04 `aa7cec6e25`; measured split and times in `reports/phase-04-questions-read-fast.md` |
| 5 [core] | met | p05 `7b59b34641`; `reports/phase-05-session-write-restores.md` |
| 6 [core] | met | p06 `5c7173627f`; `reports/phase-06-resumed-unit-commits-inherited.md` |
| 7 [core] | met | p07 `f5471314fb`; incidents tests (30) and targets tests (9) pass; the 22 candidates and their states are in `reports/phase-07-dead-candidates-and-land-target-budget.md` |
| 7 [debt-ok] | named wait | Free disk over a day of lands waits on activation of a release containing `f5471314fb`. The land that delivered it ran on the older activated release, so it trimmed and reclaimed nothing. Recorded on p-owuhoifa2p, which stays open. |
| 8 [core] | met | p08 `be14cec3c3`; first run https://github.com/vantt/forgent/actions/runs/47496882529 starts both legs after `test` and `rust-workspace`. That run was already red on unrelated Linux jobs, so "not deciding the result" rests on job-level `continue-on-error: true`. |
| 8 [debt-ok] | recorded | One row per leg failure: macOS p-j3hk6ybfvs; Windows p-255ethjzzt, and p-uaodratg6d (a duplicate the secretary opened the same day). |
| 9 [core] | met | p09 `9a31b35103`; `cargo clippy -p fgos-git --all-targets --no-deps -- -D warnings` is clean |
| 9 [debt-ok] | recorded | The workspace clippy step is still red outside fgos-git; the crates are named on p-grigol6jzj, and main's red Linux CI is p-sr2f5prpnl. |
| 10 [debt-ok] | recorded | Phase 10 took step 2 (no record maps an old head role to a new one). The owner's options A, B and C are in `reports/phase-10-renamed-head-closes-its-questions.md`; p-siwamt2owf stays open. |
| 11 [core] | met | Source rows set with commits in the phase-11 branch; release check green as above. |

## What went wrong along the way, and how it was handled

- **Phase 7, first unit:** it was killed by the out-of-memory killer while compiling, at the run scope's 8 GB
  limit (`runner.supervisorScope.memoryMax`, a protected key, not changed). Later units built with two jobs, one
  crate at a time.
- **Phase 7, first land:** the gate refused it: a raw `libc::flock` on cargo's lock sat outside the
  kernel-lock-primitive door. The trim now holds the land target branch's merge slot instead. That is the slot
  every land gate already holds while it builds into that target.
- **Phase 7, default budget:** set to 60 GiB from a measurement, not the unit's guess of 20. The land target held
  about one full build (31.7 GB of test binaries, 16 GB incremental, 1.7 GB release, 55 GB in all).
- **Phase 11, first gate:** red on two failures of this plan, both fixed in `0f42cd03a8`. The config fixture did
  not record the new key as standard-only, and a row cited RUL104 without its gloss. The gate also failed four
  doctor tests from plan 261204-1306's new doctor row (fixed by 1306 at `4e49a584`) and tests hit by a memory kill
  or by a changed git addon digest. The final run, on a base including `4e49a584`, is green.
- **Phase 11, row closes:** the land door refused rows set `done` while this plan was `running`. The plan close
  was landed before the rows.

## Cleanup

- The phase worktrees were removed by their lands, and the phase-11 worktree goes with its land.
- No branch is left unmerged.
- Land candidates: 22 remain (19 GB). Four are proven delivered; the supervisor removes them after activation with
  `fgos worktree remove <path> --delivered-to main` (host step 2). Eighteen are not proven delivered and are kept;
  nobody deletes them. The list is in the phase-7 report.

## Ideas for the owner (RUL104: not built, each needs your choice)

1. **`fgos run` through a head's request socket keeps only the last of several `--writes` flags.**
   - Evidence: phase 8, where the worker's edit to `ci.yml` went uncommitted.
   - Benefit: no silent loss of a unit's write scope.
   - Already row p-45ttz25w25.
2. **Units that compile Rust run out of memory under the 8 GB run scope.**
   - Evidence: phase 7 (`rustc` in `fgos-run-cmd_*`, kernel `Memory cgroup out of memory`).
   - Options: a per-capability memory limit, or a default `CARGO_BUILD_JOBS` for code units.
   - Benefit: no lost unit time.
3. **A land is refused `main-checkout-dirty-overlap` by another plan's uncommitted plan file in the main checkout.**
   - Evidence: phase 7, which waited about a minute on plan 261204-1306's table edit.
   - Benefit: fewer refused lands between parallel leads.
   - This is the writes-to-main rule in practice, so it may need only stricter habits.
4. **A gate run under heavy memory load mixes real failures with memory kills and addon-digest changes.**
   - Evidence: phase 11's second gate.
   - Option: the release check names memory kills in its own scope next to the failing tests.
   - Benefit: a red result is read correctly the first time.

## Outstanding questions

None for this plan. Open for the owner elsewhere: p-siwamt2owf's option (default C), and p-jiiyn2oteu's rule for
making a leg required once it is green.
