# Hand-off: open planners for the three throughput groups

Owner order 2026-12-08 11:48 (chat): open the planners for group 1 (9 rows), group 2 (D, 12 items) and group 3 (E).
Principle from the owner: do first what makes each later item less blocked, faster and more stable.
Coverage was read from plan text and the speed plan's closing report; no code was run.
Standing frame: two running plans at most; the disk of this machine is at 94 percent, so group 1 rank 1 goes first.

## Group 1: nothing handles these yet (in this order)

| Rank | id | Description |
|---|---|---|
| 1 | p-inh62ci72t | Root disk fills: dead land candidates, delivered worktrees, test leaks, staged releases; land and gate do not refuse below a floor |
| 2 | p-sted27obso | Each head's cargo directory has no space budget (one cold build about 46 GB) |
| 3 | p-r6xet7742u | land --test accepts a path the test runner cannot run and loses a whole cycle |
| 4 | p-zeudjtunww | A branch reaches land needing merge main, census regeneration and cargo fmt |
| 5 | p-uasaspfcmd | Gate environment traps turn a worktree gate red falsely |
| 6 | p-llul5d2tzw | Full gate never green in one run, 35 minutes each (residual of p-lkankv25yz, p-k4tf5aerpc, p-wwegrs5c6e, p-vqwpkam4be) |
| 7 | p-oltzcvhioi | Release run and lead release check share one gate seat; the loser waits 30 minutes |
| 8 | p-uknpx5rgp5 | An idle head never sees queued mail or an open event |
| 9 | p-yold5al67r | The same plan can run on two machines at once and diverge |

## Group 2: D, P1 rows (in this order)

| Rank | id | Description | Existing handling |
|---|---|---|---|
| 1 | p-sejldapfcy | Land gate skips cargo test | Code on main; waits for the owner's land.gates write (q-u2iwvx2cct) |
| 2 | p-xwlnza4fsz | Backlog reconciliation check red on main | none |
| 3 | p-g3btj3bpqc | Scratch clone installs live watcher timers | Plan 261205-1709 phase 1 (running) |
| 4 | p-h4iivn52op | Pi seat HTTP 402 exits 0, fallback walk stops | none |
| 5 | p-hmgeirtvfb | Codex seat hangs on update banner | none |
| 6 | p-auypprszfz | Head quota rotation shares the workers' pool | none |
| 7 | p-jiiyn2oteu | CI macOS and Windows as a non-blocking stage | none |
| 8 | p-24dxhwq7zr | Councils cost tokens because seats are unstable | measurement only (ops-metrics, done) |
| 9 | p-vyzy7isj3z | Build once, download everywhere | none; ds-e6j4mqobei paused; after group 1 ranks 1-6 |
| 10 | p-i33nf2avje | Restore gateway, cluster of machines | ds-64l3h22msc open, not settled |
| 11 | p-r3qqbow2zp | Merge queue with independent review | out of scope per umbrella; plan 1357 covers throughput |
| 12 | p-52uy2agwoq | Stabilize before any new plan | standing order, not work |

## Group 3: E, P2 rows

| id | Description | Existing handling |
|---|---|---|
| p-ancvomg2vt | Unit run passes and commits a .mjs file that does not parse | none (do first) |
| p-5zmej72z2l | Plan-done land flips rows kept open as named debt | none |
| p-5iq6tnsjdl | Footprint overlap of two active plans ordered by the system | earlier plans done |
| p-eiwz6yypdg | Doctor 140 s against a 12 s target | umbrella phase 14 debt (Wal::scan, identity group) |
| p-gjurdvd6a7 | Two gates meeting, warm npm test | speed plan measured part only |
| p-6rkfzc5n6i, p-whvn2fgyep | Live head-mail rerun, mailbox latency | earlier plans done |

## Already closed 2026-12-08 (verified commit on main)

p-3s3x2sjk7e (c406043470), p-xzc4voe4zh (29e2774cf3), p-du3gbevrs5 (e5833f6a2e), p-b74au44z64 (dd43f091f2).

## Not touched (left to the umbrella closing land)

p-6rrwwlke77, p-nr4c6h5oz2, p-3rqqbow2zp, p-yiowsownsw, p-33ekaafjer, p-hp7nru5cwz, p-52fegurlvx.

## Open questions

- Does the owner want group 1 as one plan or one plan per rank? Ranks 1-5 touch the land and gate door and would collide in files.
- Has the owner written land.gates (q-u2iwvx2cct)?
