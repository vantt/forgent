---
contract: plan-v1
title: "Close the rows for the mail wake of a hand-opened session and for two Windows engine tests"
lane: fast
status: done
blockedBy: []
source:
  - p-fivi54fxcp
  - p-mem6ldwr2b
footprint:
  - plans/261226-1845-fast-close-mail-wake-and-windows-engine-tests/**
created: 2026-12-26
---

# Close the rows for the mail wake of a hand-opened session and for two Windows engine tests

## Outcome

Both rows are delivered already; this plan records the evidence and closes them. It changes no code.

## Acceptance criteria

1. [core] An idle claude session a person opened by hand is woken by mail. Evidence: commits `6dd0bd344d`, `198b88bfb4`, `eeca2e0967` on main; on 2026-12-26 a send from a second machine woke the session with no key pressed.
2. [core] The two execution engine tests pass on the Windows CI leg. Evidence: commit `c0841da9ad` on main; both report ok in CI run 51930501037 at head `6e95c4e882`.

## Non-goals

- The other failing Windows test of that run, `a_stale_record_with_a_reused_holder_pid_is_empty_at_once`.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record the evidence and close the rows](plan.md) | - | `plans/261226-1845-fast-close-mail-wake-and-windows-engine-tests/**` | 1 | done |

## Owner questions

None.

## Risks and rollback

No code changes. Rollback: revert the commit that records the plan.
