# integrate-land-fixes-261211: report

Branch `integrate-land-fixes-261211`, base main 307ae74c5c (main has since moved to 714094ac55).

## Merge order and conflicts
1. worktree-agent-a08ecc63b98438e33 (release base, land directory gates): clean.
2. worktree-agent-a98e681bb7d9e746d (land timing, trim off land path, friction subject): clean.
3. worktree-agent-af165be485d28a368 (sweep compacts Git chains): one conflict in `packages/supervision/rust/observe-kinds.json`; kept both sides (branch 2 land.gate/intake/seat/release/tail entries and branch 3 git.* entries). `tend_disk` / `span_record` did not conflict (span_record is `pub(super)` and used by git_housekeeping.rs).
4. plan-done-principle: conflicts in `.fgos/instructions/effective/rules.json` (took ours, then regenerated) and `docs/platform/run-supervisor/spec.md` (kept both decision lines). AGENTS.md, .agents and plugins merged textually and were then regenerated.
5. Timeout change: `CONTEXT_ENGINE_TIMEOUT_MS` 60_000 to 300_000. The same constant serves the context-engine compile and the outside-text route (one `runHostRoute`), so both are raised. `src/setup/outside-labels.mjs` has no timeout; `registrations.mjs` (`fgctl status`) is not on the regenerate path; both untouched. No test or doc pinned the number. Changelog line added to `changelog.d/261211-1052-land-tail-measures-and-friction-subject.md`.

Regenerate: `FGOS_HOST_BIN=<activated release> npm run build:skills` took 5 m 36 s under load 10-14; afterwards `build-skill-wrappers` answers "instruction projections already up to date". Relation candidates (not refusals): ready-plan-runs-unattended is close to writes-to-main (0.911), run-door-contract (0.899), coding-worktree-safety (0.897). No relation declared.

## Integration-caused failures, fixed (commit afd30e605d)
- architecture door rows: `incidents.rs` 3 to 4 (new sweep door function), `process/platform/linux.rs` 37 to 39 (load average read, inside the process door), `scripts/test-affected.mjs` row added to the parse-CLI door (parseArgs exported by branch 1).
- decision-citation drift: D-ADR0086 line in run-supervisor spec lacked a gloss.
- `packages/git/contracts/mutation-census.v1.json` regenerated (the suite rewrites it).

## Tests
| run | result |
|---|---|
| `cargo test --workspace` on db6cf55143 (no-fail-fast, valid, no disk errors) | 5788 passed, 1 failed, 14 ignored |
| the 1 failure `the_shared_directory_row_recognises_this_machines_own_events...` | passes when run alone on the branch; load flake in a self re-exec child; code untouched by the branch |
| `cargo test --workspace` after afd30e605d | NOT completed: my watchdog stopped it when root free space fell under 20 GiB (other processes fill the disk) |
| `npm test` on db6cf55143 | 6550 tests, 6486 pass, 42 fail, 22 skipped |
| the 15 failing files rerun on branch vs clean main (own worktree) | main 382/383 pass 0 fail; branch 379/383, 3 failures only on the branch = the three integration-caused items above, all fixed |
| the other 39 failures | not reproduced when rerun alone (fgctl init cluster, login-copy sandbox, runner loop): load or disk pressure |
| `npm test` second full run after fixes | 6550 tests, 6480 pass, 48 fail with a different mix of names; same load/disk pattern; not clean |
| rerun of the second set's 13 files, plus `cargo test -p fgos-component-authority -p fgos-git -p fgos-process` | stopped by me at 17 GiB free: NOT done |
| `node scripts/run-tests.mjs` instruction-projections, skill-wrappers, plan-contract-check | 133/133 pass |
| `test/architecture.test.mjs` after fixes | 86/86 pass |
| `fgos authority check --diff main` / `--all` (via `npm run fgos:dev`) | 0 new violations (588 baselined) |

Doc-health live self-check fails only when the checkout lives under `.claude/worktrees/` (a link to plans/260925-.../plan.md reads as missing there); it passes in a worktree under `.cache` and on main from `.cache`.

Tooling trap: two checkouts sharing one CARGO_TARGET_DIR gave a stale `fgos-git` rlib (E0609 `scan`); `touch` of the sources fixed it. Do not share a target between the branch and a main worktree.

## Latest main
main moved to 714094ac55. `git merge-tree` against it conflicts in exactly one file, the generated `mutation-census.v1.json`; resolution is to take either side and run `node scripts/git-one-door-scan.mjs --write-census` (done in a trial merge, not committed). The trial merge commit was refused by the pre-commit hook: its plan-contract gate runs the main checkout's scripts (hooksPath is shared) and that checkout's addon build fails on `git_incidents.rs:637` (4 args to `compact_git_journal`), which is main-checkout state, not this branch. I aborted the merge rather than bypass the hook. Land door regenerate should handle the census.

## NOT proven
- full `cargo test --workspace` on the final tip, and a clean full `npm test` on the final tip (disk and load, see above);
- behaviour of the 300 s timeout under a real loaded land;
- merge with main 714094ac55 is not committed.
