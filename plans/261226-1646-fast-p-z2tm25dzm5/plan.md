---
contract: plan-v1
title: "Trunk red: three apps/fgos tests fail under fgos coding verify because the shared test temp dir makes their paths longer"
lane: fast
status: running
blockedBy: []
base: d04af05eaf1e8ada2098ce016153bba9e115b479
lead: head:lead-forgent-261226-1646-fast-p-98405
host: fg-server2-jdp2bv
source:
  - p-z2tm25dzm5
  - p-phzosj6tal
footprint:
  - plans/261226-1646-fast-p-z2tm25dzm5/**
  - apps/fgos/tests/backlog_add.rs
  - apps/fgos/tests/questions_head.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/mailbox/rust/store/tests/nudge.rs
created: 2026-12-26
---

# Trunk red: three apps/fgos tests fail under fgos coding verify because the shared test temp dir makes their paths longer

## Outcome

Under `fgos coding verify` three tests fail on main, each time and on the retry: shell_metacharacters_in_the_title_reach_the_file_as_text (backlog_add.rs:450, text-over-cap), a_head_sandbox_answers_the_start_ritual_and_the_supervisor_reads_through_the_request_socket (questions_head.rs:647) and old_mail_survives_a_missing_holder_a_busy_record_and_unknown_activity_and_is_retried_next_run (supervision_verbs.rs:1806), the last two with 'path must be shorter than SUN_LEN'. The verify step's TMPDIR is /var/tmp/fgos-v-<uid>/<8 characters>. Commit ffa4dac90e moved the fixtures to fgos_process::test_support::temp_dir(), which adds one more directory of 8 characters. Socket paths are now 111 (questions_head) and 108 (supervision_verbs) characters where 107 fit, and the backlog_add title, which holds the scene path twice, passes 200. Every lead whose change selects the apps/fgos tests gets a red verify it did not cause.

## Acceptance criteria

1. [core] `fgos coding verify` on a change that selects the apps/fgos tests passes these three tests with no test skipped, no assertion weakened and the step TMPDIR unchanged.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-z2tm25dzm5` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-z2tm25dzm5 | `process` | fast lane: modifies existing code in area `process` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-z2tm25dzm5](phase-01-fast-lane.md) | - | `plans/261226-1646-fast-p-z2tm25dzm5/**`, `apps/fgos/tests/backlog_add.rs`, `apps/fgos/tests/questions_head.rs`, `apps/fgos/tests/supervision_verbs.rs`, `packages/mailbox/rust/store/tests/nudge.rs` | 1 | parked |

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
