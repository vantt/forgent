---
contract: plan-v1
title: "The pre-land verify reads fixture output such as `not ok 1 - alpha` as failing tests, so a trunk red is reported as introduced by the branch"
lane: fast
status: running
blockedBy: []
source:
  - p-ytwruswjbk
  - p-dsitfzygc6
  - p-hhhbys4pzz
keepOpen:
  - p-ytwruswjbk
footprint:
  - plans/261229-1325-fast-p-ytwruswjbk/**
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/release.rs
  - apps/fgos/tests/questions_hook.rs
  - changelog.d/261229-1335-verify-ignores-echoed-tap-lines.md
created: 2026-12-29
lead: head:lead-forgent-261229-1325-fast-p-ytwr
host: fg-server2-jdp2bv
---

# The pre-land verify reads fixture output such as `not ok 1 - alpha` as failing tests, so a trunk red is reported as introduced by the branch

## Outcome

On 2026-12-26 `fgos coding verify` of plan 261226-1418-fast-p-fxdafj2z5u (ticket c-58185-1798273409543) answered origin introduced with five failing names. Three are the known trunk red of p-z2tm25dzm5. The other two, alpha and beta, are not tests: the lead traced them to lines echoed by fixtures of domains/coding/rust/tests/verify.rs, whose target passed. The rerun at the branch point does not show those names, so the whole red counts against the branch and its lead cannot land.

## Acceptance criteria

1. [core] A verify whose only real failures also fail at the branch point answers trunk red even when a passing test prints a `not ok N - name` line in its output. A failing node test is still named. The owning test of failing_tests covers both cases.
2. [core] `fgos coding verify --worktree` on a change that selects `apps/fgos/tests/questions_hook.rs` and
   `apps/fgos/tests/mailbox_routes.rs` passes their socket tests, with no test skipped and the step TMPDIR unchanged
   (`p-dsitfzygc6`, `p-hhhbys4pzz`: the socket paths pass the system limit).
3. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for the three source rows (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-ytwruswjbk | `session-host` | fast lane: modifies existing code in area `session-host` |
| shorter socket paths in two test files | `questions`, `agent-mailbox` | test files only; added by the owner's request (chat, 2026-12-29) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-ytwruswjbk](phase-01-fast-lane.md) | - | `plans/261229-1325-fast-p-ytwruswjbk/**`, `packages/session-host/rust/src/release.rs`, `packages/session-host/rust/tests/release.rs`, `apps/fgos/tests/questions_hook.rs`, `changelog.d/261229-1335-verify-ignores-echoed-tap-lines.md` | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the plan branch after the review and the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
