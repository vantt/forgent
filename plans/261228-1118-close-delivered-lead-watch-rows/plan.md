---
contract: plan-v1
title: "Close the rows delivered by the lead-watch fixes"
lane: fast
status: done
blockedBy: []
source:
  - p-nlwfhlo3cw
  - p-qq62uoftku
  - p-xhz2t5w43a
  - p-lnlk35xagy
  - p-qduhhgkhuq
footprint:
  - plans/261228-1118-close-delivered-lead-watch-rows/**
created: 2026-12-28
---

# Close the rows delivered by the lead-watch fixes

## Outcome

Five rows opened while watching a trial lead are delivered on main; this plan records the evidence and closes them.
It changes no code. Each named proof passed in the `cargo (workspace)` and shard jobs of CI run 52205909243 on main
`5095216e7a` (the one red Linux case of that run is an unrelated terminal-fallback harness flake, `p-khm7gjgbce`).

## Acceptance criteria

1. [core] A settled verify or test ticket wakes the head that asked for it, done or failed (`p-nlwfhlo3cw`).
   Evidence: `626d2197a1`; `packages/run-supervisor/rust/tests/head_ticket_verb.rs`, the wake assertion.
2. [core] A live supervisor that sits idle with queued work is no longer hidden from the replacement rule
   (`p-qq62uoftku`): a settled ticket's log made its activity unknown. Evidence: `e6b69e1a52`; test
   `the_log_a_settled_ticket_leaves_does_not_hide_that_its_head_is_idle`.
3. [core] Widen judges a plan by its recorded status, so it no longer waits for a checkpoint (`p-xhz2t5w43a`).
   Evidence: `bfad9410ce`; test `a_widen_is_judged_by_the_recorded_status_when_the_file_still_says_draft`.
4. [core] A unit or branch verify takes a build seat instead of the machine-wide full-suite lock, and a queued one
   names the holders (`p-lnlk35xagy`). Evidence: `4e50ad2a61`; `domains/coding/rust/tests/test_run.rs`.
5. [core] An ordered stop is recorded as parked and a release does not rotate a lead whose running plans are all
   parked (`p-qduhhgkhuq`). Evidence: `3b2f9f249a`; test
   `a_lead_counts_as_parked_only_when_none_of_its_running_plans_has_work_left`.

## Non-goals

These rows stay open because their fix covers only part of what they ask:

- `p-thflaymhb5`: a provider error is no longer a pass, but no proof that a sync left unresolved answers a failure.
- `p-7u5fqv45y5`: a head shows what it waits on and for how long, not how far the worker got.
- `p-lbzwbntg36`: an idle lead is mailed; a repeated API error is not raised to the supervisor with its reason.
- `p-e3arjew7jh`: only a hidden file rewritten with the same bytes is handled.
- `p-ly3lpnt4xk`: the pre-land verify is still long.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record the evidence and close the rows](plan.md) | - | `plans/261228-1118-close-delivered-lead-watch-rows/**` | 1 | done |

## Owner questions

None.

## Risks and rollback

No code changes. Rollback: revert the commit that records the plan.
