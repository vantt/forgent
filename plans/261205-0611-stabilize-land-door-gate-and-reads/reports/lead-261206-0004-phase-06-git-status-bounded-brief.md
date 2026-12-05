# Phase 6 fix unit: `fgos git status` answers within one socket reply

## Why

Criterion 7 (core) needs `fgos git status <ticket>` to answer through a head's request socket. From two heads
started after the 22:48 release (the supervisor's and this lead's, 2026-12-05 23:59), plain `fgos git status`,
`--json`, and `fgos git status c-105226-1796487114942` all answer `host-output-unreadable` after 30-42 s.

Proved cause (this lead, 2026-12-06 00:0x): the activated host run directly in the main checkout
(`<release>/bin/fgos git status --json`, exit 0, 40 s) prints **9,051,955 bytes**:

| part | bytes |
|---|---|
| `journal` (almost all of it `journal.retention.chains`, every finished chain) | 5,957,240 |
| `retainedLand` (705 candidates) | 339,865 |
| `worktrees` (116 issues) | 23,662 |
| everything else | < 1,000 |

The head-request forwarder keeps at most `4 * STDOUT_LIMIT` = 256 KiB of host stdout
(`packages/run-supervisor/rust/src/head_request.rs`, forward path), so the document is cut, does not parse, and
`read_answer` (`packages/session-host/rust/src/forwarder.rs`) reports `host-output-unreadable`. A whole document
must also fit `ANSWER_MAX_BYTES` (60 000) or it is `reply-too-large`. The ticket part phase 8 added is already
bounded; the whole-repo status around it is not.

Only the CLI answer (`apps/fgos/src/wiring/git_incidents.rs`) and the git crate's own tests read these lists;
nothing parses them in full.

## Task

In `packages/git/rust/src/incidents.rs`, make `read_git_status` bound its two unbounded lists:

- `journal.retention.chains`: list at most the newest 20 finished chains (by their existing order key), and add
  `chainsListed` / `chainsOmitted` counts beside the existing `retainedChains`, `retainedBytes` and oldest age,
  which stay exact.
- `retainedLand.candidates`: list at most the newest 20, with `candidatesTotal` and `candidatesOmitted`;
  `complete` stays as it is.
- Where the WAL API allows it without a new mechanism, do not read a chain you will not list (the 40 s run is mostly
  that per-chain read; it must stay well under the 60 s verb timeout). If it does not allow it cheaply, keep the
  read and say so.
- Keep `worktrees.issues` as it is (23 KB), unless the bounded document still does not fit; then bound it the same way.

One named constant for the limit, in the git crate. No new flag, verb or file. Update the `status` description in
`src/cli/command-registry.mjs` only if it names list contents (it names top-level keys only today: leave it).

## Files it may write

- `packages/git/rust/src/incidents.rs`
- `packages/git/rust/tests/incidents.rs`
- `apps/fgos/src/wiring/git_incidents.rs` (only if its tests assert the full lists)

## Acceptance

1. A test in `packages/git/rust/tests/incidents.rs` (extend the owning status proof, do not add a sibling file)
   builds more retained chains and retained-land candidates than the limit and shows: the lists hold exactly the
   limit, newest first; the omitted counts and the exact totals are right; and the serialised status of 500 chains
   stays under 60 000 bytes.
2. Existing status tests still pass unchanged in meaning (lists below the limit are listed whole with omitted 0).
3. `cargo test -p fgos-git --test incidents` and `cargo test -p fgos --bin fgos git_incidents` pass;
   `cargo fmt --all --check` clean. Use `--target-dir .fgos/runtime/tmp/cargo-target` in the worktree.

## Constraints

- Rule design-principles 8: one owning proof; extend it.
- Do not touch the forwarder, the stdout limit or `ANSWER_MAX_BYTES`.
- Worker edits files and stops; the runner commits the declared writes.

End with `Status: DONE | DONE_WITH_CONCERNS | BLOCKED | NEEDS_CONTEXT`, a one-line summary, and concerns.
