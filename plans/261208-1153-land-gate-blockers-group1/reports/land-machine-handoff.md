# Hand-off to the landing machine (fg-server2)

Written on fg-server, which has no supervisor and cannot run the land or release door. Branch: `land-gate-blockers-group1` (pushed to origin). The plan is NOT done; this file lists what only the landing machine can do. Persona names are those of the plan's Unattended run section.

## What is already done and proven here

Phases 1-10, 12, 14, 15 are committed; phase 13 has its three proven fixes; phases 11 and 16 are partial (see below). `origin/main` was merged into the branch on 2026-12-08. Proofs run on this machine, on the final tree:
- `node scripts/plan-contract-check.mjs --plan plans/261208-1153-land-gate-blockers-group1`: ok. `node scripts/run-tests.mjs test/scripts/doc-health.test.mjs`: 12/12.
- `cargo test --workspace --no-fail-fast`: 5523 passed, 9 failed. Eight of those (`cli_tests` run_* group) pass when the target directory is set through the `CARGO_TARGET_DIR` environment variable (13/13), because the tests build the node addon with their own `cargo build`; the ninth (`session_rotation_hook`) also fails on an untouched worktree at the main tip (stripped worktree).
- `npm test`: 6689 tests, 91 failed before the last fixes. Four were this branch's (git mutation census, the land.rs Git declaration, two rule-set start tests); fixed in commit b1655811a1 and green (30/30). About 75 are the `test/rust-host/fgctl-*` group, which pass when run alone (see the end of this file for the rerun result).

## Steps for the landing machine, in order

1. Fetch and open the branch in its own worktree:
   `git fetch origin land-gate-blockers-group1` then `fgos worktree create <path> --branch land-gate-blockers-group1 --base origin/land-gate-blockers-group1`. If `origin/main` has moved, merge it into the branch (never rebase); the only expected conflict is `packages/git/contracts/mutation-census.v1.json`: settle it by regenerating (`node scripts/git-one-door-scan.mjs --root . --write-census`; the land regenerates it too).
2. Free the disk (supervisor): `fgos git recover` once (frees finished land candidates), then `fgos worktree targets --json` before and after, and keep the numbers for `reports/disk-sweep-measure.md` and `reports/head-target-budget.md`. A cold build needs about 46 GB.
3. Write the owner's floor (supervisor): `fgos config patch .fgos/config.yaml --reason "disk floor accepted by the owner (Q1): 20, equal to the sweep trigger"` setting `supervisor.diskFreeFloorGb: 20`. The head budget (15) is the standard default; nothing to write. This must happen before the rc so heads run with the floor.
4. Keep the machine idle (lead raises `fgos supervisor raise --kind coordination-help --ref plan:261208-1153-land-gate-blockers-group1 --reason "idle machine needed for two full gates"`), then run the full gate TWICE in a row on the integrated tree:
   `fgos release check --worktree <path>`; record both ticket ids and the result in `reports/gate-twice-green.md`. A red second run names its failing test and goes back to the flaky-test work (phase 13). This is also the open step of phase 11. Run Rust tests with the target directory in the `CARGO_TARGET_DIR` environment variable, not the `--target-dir` flag.
5. rc (supervisor): ask for an rc built on that machine and activated before the second gate, so heads run the start gate, head budget, tick sweep and idle wake (phases 1, 2, 8, 14). Then:
   - tick sweep evidence: one watcher tick below the floor shows the `disk-sweep` events and frees disk; note free space before and after (`reports/disk-sweep-measure.md`);
   - idle wake live proof (supervisor): read a real idle lead's pane before and after the wake with `fgos session read <lead role> --json` and write `reports/idle-lead-live-proof.md`. Note: `.fgos/config.yaml` there sets `watcher.sessionIdleLimit: 5`, which now means 5 x `idleIntervalSec` of silence (about 75 minutes at 900 s).
6. Closing (lead + secretary), in ONE closing land of the branch: set `plan.md` status `done`; set each backlog row's status with its fixing commit as in `reports/closing.md`; the secretary opens backlog rows for the named debt (criterion 13 seat priority, floor guard for a running build, origin-branch refusal of the same plan, the unproven flaky tests, the staged-release prune and `fgos land --check` ideas); write `reports/closing.md` as the final record (replace the draft header). `plans/backlog.md` is regenerated at land, never hand-edited.
7. Cleanup: after the land, `fgos worktree remove <path> --delivered-to <ref>` for the branch's worktrees; this machine (fg-server) keeps its own worktree until the owner says.

## Things to know

- The lead-start check reads the last known origin tip and spawns no Git; a plan claimed on origin and not yet fetched is not seen.
- `land.regenerate` now runs `cargo fmt --all` (owner answered Q2 option A); the first land of a branch with an unformatted Rust file is the live proof.
- A land gate now runs without `CLAUDE_CONFIG_DIR`, `CLAUDE_PROJECT_DIR`, `FGOS_HEAD_REQUEST_SOCKET` and `FGOS_CONFINED`.
- Tests that fail only in a stripped worktree: `owners` (reads the main checkout's authority model), `session_rotation_hook`. If either is red on the landing machine in a normal checkout, it is real.

## Result of the rerun of the failing groups (this machine, after the fixes)

- The four tests of this branch (census, event-store door, run-doors doctrine, project-agents): 30/30 pass.
- All twelve `test/rust-host` files that failed in the full `npm test` (about 75 tests): rerun together, 91 tests, 90 pass, 0 fail, 1 skip. They fail only inside the full suite (load and a cold build running at once), so the full gate on an idle machine should show them green; if one is red there, it is real.
- The whole `npm test` was NOT rerun end to end after these fixes: that is the first gate of step 4.
