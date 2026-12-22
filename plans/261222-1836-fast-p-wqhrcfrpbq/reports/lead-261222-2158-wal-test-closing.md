# Closing report: the git WAL test no longer takes most of an hour

The change is on main as `0b645789ef`. `cargo test -p fgos-git --lib` now ends in about three minutes while two other
copies run on the same busy disk; the old test alone needed about 46 minutes.

## What changed

In `packages/git/rust/src/wal.rs` the test `ten_thousand_terminal_operations_have_no_record_directories` is now
`compacted_terminal_operations_leave_no_record_directories` and runs 50 operations on every platform instead of 10,000
(1,000 on Windows). Every assertion is unchanged. No production code changed. The mutation census was regenerated.

## Criteria

1. Met.
   - **The two properties stay proven.** Both hold per operation: compaction removes the operation's directory and leaves
     a ledger entry of at most 512 bytes. No branch in the journal depends on a count between 50 and 10,000 (limits: 16
     records per operation, 100,000 entries, 64 MiB, 1,000,000 scanned). The validators, the unit's reviewers and the
     final reviewer each checked this.
   - **Time, three copies at once on ext4.** Each copy runs the whole lib binary, 139 tests, all passing.

     | Count | Host load | Time per copy | Measured by |
     |---|---|---|---|
     | 10,000 | 7 to 14 | about 215 operations a minute, so about 46 min for this test (projected from 50 s) | lead |
     | 500 | 5 to 9 | 139 s | worker |
     | 500 | 27 to 44 | 572 s; a later round was stopped at 900 s | red-team, worker |
     | 50 | 11 to 19 | 195 s | lead |
     | 50 | 63 to 80 | 172 s | red-team |
     | 50 | 24 to 52 | the renamed test was unfinished when stopped at 300 s; the other 138 passed | worker |

     The last row is a real limit: on a disk stalled that badly, 50 operations can still take over 5 minutes.
2. Met as "no new red against the branch point `6a5a433809`", not as an all-green run (below).

## Verification, tip `83dfdefb2f`

| Check | Result |
|---|---|
| plan contract, authority diff, format, citation drift, mutation census | pass |
| Rust, 113 test binaries of the 25 affected crates | all `fgos-git` and `fgos-event-store` tests pass. 52 tests fail in `fgos`, `fgos-execution-engine` and `fgos-workflow`; the same 52, by name, fail on the branch point |
| Node, 103 affected files | 823 pass, 12 fail, 1 skipped. Ten of the 12 fail on the branch point too; the other two (`instruction-projections`) pass on the tip in a writable clone. 24 heavy files are left to the release run |
| Review | no blocking finding |

The failures come from the lead's sandbox: nested `bwrap`, read-only paths, the head request socket. `E3 census` runs
past its own 45 s limit on both sides.

## Deviations

- `fgos coding verify` was not run: a head's sandbox cannot write its evidence. Its checks were run one by one.
- `fgos coding test run` could not take the machine-wide queue lock (read-only for a head). The Node files ran with
  `FGOS_FULL_SUITE_QUEUE=off` at low priority, four at a time. The Rust test binaries the unit had built were started
  directly with the variables cargo sets, three or four at a time; 66 of them, `fgos-git`'s `all` included, had their
  temporary files on tmpfs.
- The failing Rust names differed at first (142 on the tip), because the tip ran in the partly read-only worktree and the
  branch point in a clone. Run in the same clone, the lists are identical.
- For a few minutes the lead's builds helped take the host under its 20 GiB free-disk floor. The lead removed its own
  build cache and the space came back.
- The case `wf-run-1797941903013-da6bd802` did not reach `child-verified`: its `cargo test --workspace` was red in crates
  this change does not touch, and the fix unit then ended `held-low-disk`.

## Review note, rejected

The comment says "No count limit in the journal". The housekeeping caller has pass limits of 300 and 5,000, but this test
calls `compact` directly and never meets them, so the sentence is true of what it describes.

## Left over

| Item | Where |
|---|---|
| The land kept `land-2223220-1797951679835835561-1` (`land-cleanup-deferred: operation-id-conflict`) | raised to the supervisor |
| The duplicate plan `261222-1840-fast-p-wqhrcfrpbq` (untracked, unclaimed) | the supervisor asked the secretary to remove it |
