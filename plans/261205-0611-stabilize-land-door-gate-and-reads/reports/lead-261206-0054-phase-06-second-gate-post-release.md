# Phase 6: second gate from a post-release head; criterion 2 proved, criterion 7 waits on journal compaction

This lead head started 2026-12-05 23:59, after the 22:48 release.

## Criterion 2: proved

Release check `c-1661-1796490124960` on worktree `...-p06`, tip c3a4334997, 00:02-00:54 (Asia/Saigon).

- `cargo test --workspace`: exit 0. All 670 build paths in the log are `.fgos/runtime/release/cargo-target` (phase 2's
  release target), none in `.fgos/runtime/land/cargo-target`; 37 crates ran doc-tests, no E0463.
- `npm test`: exit 1, 6668 pass, 1 fail: `test/rust-host/closing-block.test.mjs` ("a clean doctor ends the tail
  after init..."), the same outside failure as the first gate, row p-5dp7ira76a.

## Criterion 7: the size defect is fixed; a scan-time limit remains

From this post-release head, `fgos git status` (plain, `--json`, and with a ticket id) was allowed by the phase-8 row
but answered `host-output-unreadable` after 30-42 s. Cause, proved by running the activated host directly: the status
printed 9,051,955 bytes (`journal.retention.chains` 5.96 MB, `retainedLand` 705 candidates 340 KB), which the forwarder
cuts at 256 KiB, so the document does not parse.

Fix: unit brief `lead-261206-0004-phase-06-git-status-bounded-brief.md`, unit `unit-run-1796490351968-a8024f73`,
commit ed3ee63ca0, landed a980376be6 (footprint widened under phase 6, criterion 7). `read_git_status` lists the
newest 20 chains and 20 retained-land candidates, keeps the exact totals (`chainsListed`, `chainsOmitted`,
`candidatesTotal`, `candidatesOmitted`), and no longer reads chains it does not list. Proof: `cargo test -p fgos-git
--test incidents` 31 pass, including
`status_lists_only_the_newest_chains_and_candidates_with_exact_totals_inside_one_reply`; `git_incidents` 5 pass. On this
repository the answer is 38,086 data bytes (cap 60,000), with 33,662 chains and 705 candidates counted.

Review: done by the lead on the diff (small, two files). The size assertion uses 25 chains instead of the brief's 500;
accepted, because both lists are capped, so the size cannot grow with the chain count.

After the 00:31 release (sha256:5b86fba9, includes a980376be6), the same socket read answers `verb-timeout` at 60 s. The
host itself takes 36-59 s: `strace -c` shows about 2.2 million `statx`, 2.6 million `read` and 890,000 `openat` calls
for the journal scan of 33,650 finished chains and a 103,460-entry ledger (capacity warning on). Old and new binaries
take the same time (35.7 s against 35.9 s under the same load), so the fix costs nothing; the scan cost comes from the
journal's size.

- `fgos git compact` (supervisor verb) drains the ~9,085 finished Worktree and Refs chains and archives ledger
  entries older than 30 days: coordination-help `3a942a81a1e8749f`. The supervisor's confined session could not run it
  (`git-wal-io: read-only file system`) and passed it to lead:SUPERVISOR.
- The 20,617 RemoteFetch and 3,210 RemotePush chains ("finished transfer, pin not released") are compacted by no door:
  row p-52fegurlvx (P1, git).

## Held

Branch `stabilize-land-door-gate-and-reads/p06` (changelog fragment, ten rows done) stays unlanded: p-ytkdj7qfho must not
read done before the criterion-7 live read, and criterion 11 needs a green `npm test` (p-5dp7ira76a). p-q3vwjxfg6o's
live proof is now in this report.

Owner question q-k4boheiwww (may the lead run `fgos git status`) was cancelled: the row allows it.
