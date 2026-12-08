# Host runs H1 to H7 of plan 1033 (supervisor, unconfined host, 2026-12-09 03:56 to 04:15)

Run in the p10 integration worktree at the lead's tip, env stripped, `CARGO_TARGET_DIR` set to the lead's head target
(cargo load in a separate scratch target). Machine load was 5 to 40 during the runs (other leads' gates), so H1's "idle machine" was not met; load is noted per row.

| Step | Result |
|---|---|
| H1 loop tests, run 1 (load 11 to 14) | exit 0, 94 of 94 pass, 177 s in all, slowest single test 17 s, no skipped |
| H1 loop tests, run 2 (load rose to 40) | exit 0, 94 of 94 pass, 345 s in all, no skipped |
| H2 loop tests `--test-concurrency=6` beside `cargo check --workspace --all-targets` (own target), two runs | 94 of 94 pass both, 0 `git-spawn-failed` lines, 0 `loop-verify-retry-breaker` failures, cargo check exit 0 both |
| H3 `node scripts/test-proof-inventory.mjs --duplicates` | exit 0; it lists the 11 title groups below that appear in more than one file |
| H4 `cargo test -p fgos-holder-lock --test multiprocess` x20 under 12 busy loops | 20 of 20 pass |
| H5 `facade-multiprocess` + `hold-transport-borrow` node tests x20 under 12 busy loops | 20 of 20 pass |
| H7 `mailbox-live-confined.test.mjs` x5 after the cleanup merge | 5 runs, 19 of 19 each, `/tmp/mbx-confined-*` count 17 before and 17 after every run (no leak) |

## H2 first attempt, not evidence about the loop

`cargo test --workspace` in the same target directory as the host binary the loop tests execute made 46 of 94 loop tests fail at the first
`runOnce` (exit code 1 where 0 expected, line 23 of loop.test.mjs) and the linker died with SIGBUS (ld bus error). Cause: two things
rewrote the one target directory. The repeat with the cargo load in its own target passed. For the plan's load criterion the load must
never share the target of the binary under test; a gate that builds and tests in one target is not that.

## H3 duplicate title groups (for the proof inventory phase)

- title 'thesharedgoldenvectorsgivethesameanswerhereasintheRustcrate': test/convention/definition-files.test.mjs, test/convention/seat-id.test.mjs
- title 'atagwithpathcharactersisrefusedbeforeanyrequest': test/install/install-ps1.test.mjs, test/install/install-sh.test.mjs
- title 'plainhttpisrefusedunlessthehostisloopback,beforeanyrequestismade': test/install/install-ps1.test.mjs, test/install/install-sh.test.mjs
- title 'aSHA256SUMSthatliststhetarballtwiceisrefused': test/install/install-ps1.test.mjs, test/install/install-sh.test.mjs
- title 'findNewFindings/baselineFromFindingsdonotthrowona"__proto__"'+'file(tsk-1pf:Object.create(null)hardening)': test/scripts/check-decision-citation-drift.test.mjs, test/scripts/check-decision-codes.test.mjs
- title 'arunnerconfigthatcannotbeloadedpasseswithanoteinsteadofthrowing': test/setup/blind-steps-proven-pools-check.test.mjs, test/setup/seat-binding-dry-bind.test.mjs
- title 'theregisteredcheckrunsagainsttheshippedWorkflowswithoutthrowing': test/setup/blind-steps-proven-pools-check.test.mjs, test/setup/seat-binding-dry-bind.test.mjs
- title 'anitemwithanunmetdepisneverpicked,evenastheonlycandidate': test/state/discover-pool.test.mjs, test/state/plan-pool.test.mjs
- title 'anitemanchoredbyanopendecomposedchildisneverpicked,evenwithstatus:todoandnounmetdeps': test/state/discover-pool.test.mjs, test/state/plan-pool.test.mjs
- title 'STATUSESexposesthefullflatstatusdomain': test/state/fsm.test.mjs, test/state/porting.test.mjs
- title 'everylegaledgeisexactlythedeclaredtable;everyotherstatuspairisprecondition': test/state/fsm.test.mjs, test/state/porting.test.mjs

## Not done here

H6 (cheap gates before the test gates in `.fgos/config.yaml`) is a separate land by the supervisor; its result is recorded in main when landed.
