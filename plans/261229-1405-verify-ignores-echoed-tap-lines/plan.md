---
contract: plan-v1
title: "The pre-land verify stops naming a bare `not ok` line that a passing Rust test's child printed as a failing test"
status: draft
blockedBy: []
source:
  - p-ytwruswjbk
footprint:
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/release.rs
  - domains/coding/rust/tests/verify.rs
  - changelog.d/261229-1405-verify-ignores-echoed-tap-lines.md
  - plans/261229-1405-verify-ignores-echoed-tap-lines/**
base: 37acd117771f27bea8398be808f22b057c6659ed
created: 2026-12-29
---

# The pre-land verify stops naming an echoed `not ok` line as a failing test

Mode: small (1 flag: existing covered behavior). No smaller lane: the fast lane was tried and withdrawn
(`plans/261229-1325-fast-p-ytwruswjbk/reports/lead-261229-1359-fast-lane-escalated.md`), because two fix rounds each
left a way to hide a real failure.

## Outcome

A check that is red only because of trunk is answered as trunk red, also when a passing Rust test's child process printed
a line such as `not ok 1 - alpha` into the check's log. No node failure that carries its `---` block is ever dropped, so
the change cannot make a new red look like trunk red through a node test's name. What is left errs towards a false red,
which costs a look.

## Acceptance criteria

1. [core] `failing_tests` does not name a `not ok N - name` line that stands inside a cargo test binary's output and is
   not followed by a `---` line; it still names a failing node test, before, after and inside such output. The owning
   test covers both: `cargo test -p fgos-session-host --test release not_ok`.
2. [core] `failing_tests` names a node failure with its `---` block in each shape that broke an earlier attempt: a node
   test's child printed `running 1 test` first; that child's `test result:` line came after the failure; a cargo binary
   died without a result line. Same command as criterion 1.
3. [core] A verify whose only real failure also fails at the branch point answers `inherited` and passes when the branch
   run alone also carries a bare echo inside a cargo section:
   `cargo test -p fgos-coding --test verify a_red_check_fails_the_branch_only_when`.
4. [debt-ok] Replaying the new function over the kept ticket logs drops only `alpha` and `beta` and no other name; the
   counts go in the closing report. The logs are local to fg-server2 and may be pruned.

## Non-goals

- A whole node run (with `---` blocks) that a passing Rust test starts and expects to fail: its names stay counted, a
  false red. See Beyond the rule.
- A raw `not ok` line printed by a child of a node test outside any cargo output. `scripts/run-tests.mjs` runs node
  isolated, which prefixes such output with `#`, so it does not occur here.
- The socket-path reds `p-dsitfzygc6` and `p-hhhbys4pzz`: the lead of the withdrawn fast plan lands them.
- The 600 s hang of `test/plugins/terminal-skill-attach.test.mjs` that the row's notes mention.
- The `test <name> ... FAILED` lines, the cap on names, and `mark_origins`.

## Approach

`failing_tests` (`packages/session-host/rust/src/release.rs`) keeps one flag: inside cargo output, set by a
`running <n> test(s)` line and cleared by a `test result:` line. A `not ok` line is skipped only when the flag is set
**and** the next line is not `---`. Everything else in the function stays as it is, read line by line.

Why it is enough. The branch-point rerun is narrowed to the failing names, so the passing test that echoes does not run
there and its echo is missing, which is what turned the red into `introduced`. Dropping the echo on the branch side
removes the difference.

Evidence, measured on 2026-12-29 over 1,832 logs under `.fgos/runtime` on fg-server2:

| `not ok` line | followed by `---` | bare |
|---|---|---|
| inside cargo output | 0 | 115 (92 `alpha`, 23 `beta`, all echoes) |
| outside | 3,081 | 1 (a real failure whose line was cut by another writer; still counted) |

Rejected:

- Let `test result:` decide about a line that has a block (the kept branch, 8a56366827): it hides a real node failure
  when a cargo binary the node test started finishes later (finding F3).
- Remember which runner opened the stream and let only that one end it: a binary that dies never ends its section, and
  every node failure after it would be hidden. Errors must fall towards a false red.
- Require the `---` block everywhere, with no flag: simpler, but another project's TAP runner may print no block, and
  the one cut line in the survey would be lost.
- Have the runners report failing names in a file: a new contract between the coding pack, the runners and the release
  check, for a fault the log already settles (RUL104, better and not bigger).
- Silence the echoing fixtures: any other test may print the same, and the row asks for the reader to be right.

Reused from branch `fast-p-ytwruswjbk/plan`: the test cases and the recognition of the `running <n> tests` line. Prior
art: `failing_tests` came with f0a0bc4195 and had no notion of whose line it reads; nothing was removed.

| Risk | Level | What proves it |
|---|---|---|
| A real node failure is dropped | medium | criterion 2; the survey row "inside, with block" |
| A bare real failure inside cargo output is dropped (a torn line there, or a runner that prints no block) | low | 0 seen in the survey; if it was the only name, the red names nothing and still counts against the branch |
| The new verify fixture's own echo pollutes the log of a real verify | low | phase step 4 forbids it to print `test result:` |

Impact-analysis: full posture by `fgos dispatch decide`, but the GitNexus tool is not exposed in this session, so the
trace is `rg failing_tests`: two callers, `red_evidence` in `release.rs` and `run_ladder` in
`domains/coding/rust/src/verify.rs`. The signature does not change, so neither is edited. `docs/platform/run-supervisor/spec.md`
describes the comparison and not how names are read, so it stays true.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| when a `not ok` line in a check's log counts as a failing test | `session-host` | changes the existing function `failing_tests`; no second reader |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Skip a bare not ok line inside cargo output](phase-01-skip-bare-echo.md) | - | `packages/session-host/rust/src/release.rs`, `packages/session-host/rust/tests/release.rs`, `domains/coding/rust/tests/verify.rs`, `changelog.d/261229-1405-verify-ignores-echoed-tap-lines.md` | 1 | draft |

One phase, so there is no integration phase: the pre-land verify runs on the plan branch.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land 261229-1405-verify-ignores-echoed-tap-lines/plan | lead |

### Cleanup
Standing rule. The worktree of the withdrawn plan is not this plan's to remove.

### Beyond the rule
| item | question |
|---|---|
| Narrows the row's first "Done when" sentence: a passing test that starts a whole failing node run (lines with a `---` block) still gives a false red. Seen 0 times in 1,832 logs. | pending |

### Split
One step: one function with its tests, reversible by one revert.

## Owner questions

The approval question of this plan; its id is added when it is answered.

## Reality check

Pending.

## Risks and rollback

The verify that heads run is the activated release's, so the fix takes effect for them with the next release; until then
the echo can still turn a trunk red into `introduced`, this plan's own verify included. If that happens, the lead names
the echoed lines and the log in a coordination-help request and does not land past the red.

Rollback: revert the one land commit. No stored format, config or contract changes.
