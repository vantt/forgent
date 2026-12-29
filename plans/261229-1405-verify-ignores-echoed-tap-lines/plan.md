---
contract: plan-v1
title: "The pre-land verify stops naming a bare `not ok` line that a passing Rust test's child printed as a failing test"
status: ready
blockedBy: []
source:
  - p-ytwruswjbk
footprint:
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/release.rs
  - domains/coding/rust/tests/verify.rs
  - changelog.d/261229-1405-verify-ignores-echoed-tap-lines.md
  - plans/261229-1405-verify-ignores-echoed-tap-lines/**
created: 2026-12-29
lead: lead
host: fg-server2-jdp2bv
---

# The pre-land verify stops naming an echoed `not ok` line as a failing test

Mode: small (1 flag: existing covered behavior). No smaller lane: the fast lane was tried and withdrawn
(`plans/261229-1325-fast-p-ytwruswjbk/reports/lead-261229-1359-fast-lane-escalated.md`), because two fix rounds each
left a way to hide a real failure.

## Outcome

A check that is red only because of trunk is answered as trunk red, also when a passing Rust test's child process printed
a line such as `not ok 1 - alpha` into the check's log. A node failure whose `---` block
follows on the next line is never dropped. What is left errs towards a false red, which costs a look, except in the one
rare case the Risks table and the Reality check name: a real failure line separated from its block.

## Acceptance criteria

1. [core] `failing_tests` does not name a `not ok N - name` line that stands between a `running <n> test(s)` line and the
   next `test result:` line and whose next line, trimmed, is not `---`; it still names a failing node test, before, after and inside such output. The owning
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
- A raw `not ok` line printed by a child of a passing node test: still counted. `scripts/run-tests.mjs` runs node
  isolated, which prefixes such output with `#`, so it does not occur here. See Beyond the rule.
- The socket-path reds `p-dsitfzygc6` and `p-hhhbys4pzz`: the lead of the withdrawn fast plan lands them.
- The 600 s hang of `test/plugins/terminal-skill-attach.test.mjs` that the row's notes mention.
- The `test <name> ... FAILED` lines, the cap on names, and `mark_origins`.

## Approach

`failing_tests` (`packages/session-host/rust/src/release.rs`) keeps one flag: inside cargo output, set by a
`running <n> test(s)` line and cleared by a `test result:` line. A `not ok` line is skipped only when the flag is set
**and** the next line, trimmed (node indents it), is not `---`. The names are read line by line, and `has_unnamed_failure` shares that reading to count them against node's summaries (see the risks).

Why it is enough. The branch-point rerun is narrowed to the failing names, so the passing test that echoes does not run
there and its echo is missing, which is what turned the red into `introduced`. Dropping the echo on the branch side
removes the difference.

Evidence, measured on 2026-12-29 over 1,832 logs under `.fgos/runtime` on fg-server2:

| `not ok` line | followed by `---` | bare |
|---|---|---|
| inside cargo output | 0 | 115 (92 `alpha`, 23 `beta`, all echoes) |
| outside | 3,081 (1 excused by `# TODO`/`# SKIP`) | 1 (a real failure whose line was cut by another writer; still counted) |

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
| A real failure inside cargo output loses its name because another writer put a line between it and its `---` (node writes the two separately), the line was cut, or its runner prints no block. Reproduced with real node and cargo output writing one log: 3 of 11 failures lost. The name is still lost, but under node it can no longer read as trunk red: `has_unnamed_failure` answers true when node's `# fail` and `# cancelled` summaries count more failures than were named (all runs in the log together, suites not counted), so the red is incomplete and counts against the branch. Still open: a runner that prints no such summary; a surplus of named lines (a child run's blocks echoed without its summary) that offsets the lost one | low | the owning test `a_not_ok_line_lost_from_its_block_...`; a replay of 205 kept logs with a red node summary on fg-server2 flags only the recorded interleaved log by this rule |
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
| Narrows the row's first "Done when" sentence: a passing test that starts a whole failing node run (lines with a `---` block) still gives a false red. Seen 0 times in 1,832 logs. | q-lsdmjlyrak |
| Same sentence: a bare echo that follows a nested binary's own `test result:` line, before the outer binary ends, still gives a false red. Seen 0 times. | q-lsdmjlyrak |
| Same sentence: a raw `not ok` line of a passing node test's child still gives a false red where node runs without isolation. Does not occur in this repository. | q-lsdmjlyrak |

### Split
One step: one function with its tests, reversible by one revert.

## Owner questions

- `q-lsdmjlyrak` (answered `Approve`, 2026-12-29): approve the plan, its three remaining false-red cases and its run frame.

## Reality check

Reader: a fresh agent started by the planner on 2026-12-29; it did not write the plan and got only the plan directory.
Worst case: a new real failure stands inside cargo output, separated from its `---` line, while a known trunk failure is named in the same check. The new name is dropped and the check answers trunk red, so a branch could land with it; the release's own full run still sees the failure. Built by hand, found in none of 1,832 logs.
Not checked: no cargo test was run and the Rust change does not exist yet; the split write was not seen in a real log; the test selector was not run to confirm which packages the phase's verify builds.

| finding | disposition |
|---|---|
| F1: the worst case was understated: a real failure split from its block is hidden when a known failure is also named, and `release.parallelChecks` makes that likelier | accepted: Outcome, Risks and the worst case above now say so |
| F2: a child's `running 1 test` in a node error text sets the flag inside a pure node run; only a cut line is lost | accepted: covered by the same risk row, and phase step 1 has the case |
| F3: a dead cargo binary leaves the flag set, so a later runner that prints no block loses names | accepted: named in the same risk row; node is not affected |
| F4: node indents the `---` line, so the comparison must trim | accepted: Approach, criterion 1 and the fixtures of phase step 1 say so |
| F5: criterion 1 promised more than the Approach does after a nested `test result:` | accepted: criterion 1 reworded; the limit is under Beyond the rule |
| F6: the raw line of a node test's child narrows the row too | accepted: added to Beyond the rule |
| F7: the phase's affected-test command may not link `apps/fgos` in a confined seat (`p-3p4v2masrz`) | accepted: the phase names the workaround and what to do when it fails |
| F8: phase step 6 named no executor | accepted: the lead does it; without access it becomes named debt (criterion 4 is debt-ok) |

## Risks and rollback

The verify that heads run is the activated release's, so the fix takes effect for them with the next release; until then
the echo can still turn a trunk red into `introduced`, this plan's own verify included. If that happens, the lead names
the echoed lines and the log in a coordination-help request and does not land past the red.

Rollback: revert the one land commit. No stored format, config or contract changes.
