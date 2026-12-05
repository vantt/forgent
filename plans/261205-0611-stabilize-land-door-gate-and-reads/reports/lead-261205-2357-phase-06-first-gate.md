# Phase 6: first full gate on the integrated tree (red on one outside test)

Release check c-105226-1796487114942 on worktree `...-p06`, tip c3a4334997 (main plus the changelog fragment and the
ten rows set done), 23:11-23:57 (Asia/Saigon).

- `cargo test --workspace`: exit 0, doc-tests included.
- `npm test`: exit 1, 6668 pass, 1 fail: `test/rust-host/closing-block.test.mjs:155` ("a clean doctor ends the tail
  after init...", an extra `doctor fix`). Not this plan's: the same test fails in release checks at 16:13, 17:43 and
  18:16, before phase 3 landed (20:10), and in every check since. It is row p-5dp7ira76a.

## Why this check does not prove criterion 2

A release check's runner is the asking head's request server. Mine started before the 22:48 release, so it ran the
old `head_request.rs`: the log's 23 build paths are all `.fgos/runtime/land/cargo-target`, all inside step 2. Phase
2's `RELEASE_CARGO_TARGET` is in the 22:48 release and applies to checks run by heads started after it. The same
staleness left this head without the phase-8 `git status` row (it was asked to the owner; I cancelled q-u7artrh6px).

## Criterion 7

From the supervisor's post-22:48 head, `fgos git status c-105226-1796487114942` was allowed but answered
`verb-timeout` (`--json`: `host-output-unreadable`). The ticket part is one file read, a 16 KiB tail and one process
scan; the suspect is the whole-repo `read_git_status` it also runs. Timing of plain `fgos git status` asked of the
supervisor.

## Held

Branch `stabilize-land-door-gate-and-reads/p06` (changelog fragment, ten rows done) stays unlanded until the closing
check: rows p-q3vwjxfg6o and p-ytkdj7qfho must not read done before their live proof.
