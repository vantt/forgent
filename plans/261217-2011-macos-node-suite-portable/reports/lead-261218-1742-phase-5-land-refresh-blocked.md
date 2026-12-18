# Phase 5: closing gate read, land refused, refresh blocked

Lead report, 2026-12-18 17:42 (Asia/Saigon). Plan branch tip `2ade4b3866`, branch point on main `1f5c1277a6`.

## Closing gate (criterion 6): no new red

Ticket `c-17460-1797579407233` (`fgos release check --worktree <plan-branch worktree>`) settled after 102 min with
`green: false`. Its four checks:

| check | exit | failing | whose |
|---|---|---|---|
| `fgos coding test run --only node` | 1 | `CLI run against the real repo root, with the checked-in baseline, exits 0` (`test/scripts/check-decision-citation-drift.test.mjs`) | trunk: the 15 findings are in `plans/backlog/p-jctgbaw444-*.md` and `plans/backlog/p-mi3rofswm7-*.md`, both already at the branch point and not touched by the plan; owned by row p-a35yslgjvu |
| `fgos coding test run --only rust` | 101 | `herdr_driver_fake::commands_do_not_inherit_the_callers_descriptors` (`descriptor limit too low for this test: [200, 201, -1]`) | trunk/seat: the gate's scope has a descriptor limit below what the test needs; the plan touches no terminal-control file; owned by row p-4p463ojp5j |
| `fgos coding authority check --all --record` | 0 | - | - |
| `cargo fmt --all --check` | 0 | - | - |

Node: 1404 pass, 1 fail, 1 skipped. `R3: Staged release tree runs P02 harness…` passes in the gate (`ok 661`), so the
one red integration.md recorded for criterion 4 was the producer seat's missing request socket, as it said.

## Criterion 2: met

`holder-lock-cross-platform` run 50250606594 on the pushed tip `2ade4b3866`, job `crates (macos-latest)`
(154984791710). The job is red for other crates (`fgos` bin and `all` tests), which the criterion allows. The three
`macos_scan` tests of `fgos-process` pass:

```
test macos_scan::child_entry ... ok
test macos_scan::scan_sees_child_facts_and_pid_1_and_honors_include_self ... ok
test macos_scan::view_of_a_zombie_is_none ... ok
```

## Land: refused, refresh blocked

`fgos land macos-node-suite-portable/plan` (ticket `c-21137-1797590350733`) answered `land-conflict-aborted` on the
derived `packages/git/contracts/mutation-census.v1.json`: main moved 44 commits since the branch point. The fix is a
refresh unit in the plan worktree (`fgos run … --sync origin/main --writes <census>,<integration.md> --case <c>
--activity fix-verify-red`).

That run is refused `lead-run-outside-case`, and opening the case fails: `fgos workflow propose --slices
plans/261217-2011-macos-node-suite-portable/phase-05-slices.json --plan …/plan.md --worktree <plan worktree> --branch
macos-node-suite-portable/plan` answers `host-output-unreadable` (exit 1). The relayed JSON is cut off inside
`slices[0].writes`, so the refusal itself cannot be read. The plan check passes (`ok`). The same signature,
`workflow-propose-output-truncated`, is already recorded once in the friction store.

## What lifts it

Either the supervisor runs the refresh as its one urgent chore (merge `origin/main` into
`macos-node-suite-portable/plan` in `/home/vantt/projects/forgent-worktrees/261217-2011-macos-node-suite-portable-plan`,
take main's census on conflict, `node scripts/git-one-door-scan.mjs --root . --write-census` until stable, commit,
push), or the propose relay is fixed so the lead can open the case. After that the lead lands again; the rest of the
tree has already passed the gate above.
