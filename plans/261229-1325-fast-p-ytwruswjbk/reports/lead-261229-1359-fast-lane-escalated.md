# Fast lane escalated: the echoed `not ok` fix still has a blocking review finding

Plan 261229-1325-fast-p-ytwruswjbk, rows p-ytwruswjbk, p-dsitfzygc6 and p-hhhbys4pzz. Nothing landed. The rule that ends
the fast lane: a blocking finding remains after the one fix round (`references/fast-lane.md`, "Escalate").

Work kept: branch `fast-p-ytwruswjbk/plan` at 8a56366827, worktree
`/home/vantt/projects/forgent-worktrees/261229-1325-fast-p-ytwruswjbk-plan`.

## State of each row

| Row | State |
|---|---|
| p-ytwruswjbk | Cause proven, fix not accepted (F3 below). |
| p-dsitfzygc6 | Fix written: the click test of `apps/fgos/tests/questions_hook.rs` binds its socket in `short_temp_dir()`. 9 tests pass under a 29-character TMPDIR, the length of the verify step's. No reviewer objected. Not yet proven by a `fgos coding verify` run. |
| p-hhhbys4pzz | No change needed: ffa4dac90e (2026-12-25) shortened the scene path. 76 tests pass under the same TMPDIR; 1 is ignored because it needs a previous release. Not yet proven by a `fgos coding verify` run. |

The socket fix does not depend on the parser fix and can land alone.

## What is known about the parser

Cause: a child process of a passing Rust test writes past cargo's capture, so its `not ok` line stands in the check's
log between `running N tests` and `test result:`. `failing_tests` in `packages/session-host/rust/src/release.rs` counted it.

Survey of the kept head ticket logs: all 105 echoed fixture lines are inside such a section and carry no `---` block;
none of the 3058 real node failures is inside one, and 3057 of them carry the block.

Findings of the reviewer (openai, gpt-6.1-sol), all accepted:

| Id | Input | State at 8a56366827 |
|---|---|---|
| F1 | A node test's child prints `running 1 test`; the node failures after it were hidden | closed, reproduced by the reviewer |
| F2 | A passing Rust test runs a failing node child that prints a TAP header; its failure counted | closed, reproduced by the reviewer |
| F3 | A node test fails while a cargo binary it started still runs; the binary's `test result:` drops the real name | open, blocking: it can report a new red as trunk red |

F1 and F3 need node run directly. The isolated `node --test` that `scripts/run-tests.mjs` uses prefixes child output with
`#`, and the reviewer's control under it kept the failure.

Reviews: unit-run-1798526442432-de265933 and unit-run-1798527285639-25832a4c under `.fgos/assignments/` on fg-server2;
the reproductions are in the `worker-output/outbox` of each.

## Lesson for the next attempt

Both rounds failed on the same thing: guessing from line order which runner owns a line when two runners share one stream.
Two directions, neither tried:

- Drop only what has no `---` block inside a cargo section, and keep every line that has one. This never hides a node
  failure and covers every echo seen so far; F2 then stays as a false red. Whether that is acceptable is a choice about
  criterion 1, so it belongs in the plan.
- Remember which runner opened the stream first, and let only that one end it.

## Seat problem met on the way

A confined lead cannot link `apps/fgos` (p-3p4v2masrz). `ORT_LIB_PATH` set to the one directory under
`~/.cache/ort.pyke.io/dfbin/x86_64-unknown-linux-gnu/` works for its own test builds.
