---
id: p-bvzs5q2oen
title: Two supervision_verbs tests fail inside a head sandbox because they lack the confined skip their neighbours have
status: proposed
area: process
workType: task
discoveredFrom: p-z2tm25dzm5
created: 2026-12-26
createdBy: lead:fgos-7xkr@fg-server2
---

# Why

In a confined head, mail_wakes_and_session_type_reach_a_hand_opened_pane_only_while_the_cli_runs_in_it and max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest_and_zero_starts_none (apps/fgos/tests/supervision_verbs.rs) fail with request-socket-unavailable, with a short and with a long TMPDIR alike. They run `supervisor raise` and `supervisor wake`, which a confined process may only ask through its socket. 42 places in the same file return early when fgos_identity::confined_by_os() is true; these two do not. A lead that runs the file in its worktree gets a red it did not cause and has to prove that each time.

# Done when

Run inside a head sandbox, the supervision_verbs test binary reports no failure from these two tests, and outside a sandbox both still run in full with no assertion changed.

# Notes

Measured 2026-12-26 on branch fast-p-z2tm25dzm5/plan: 88 passed, 2 failed in a lead's sandbox; both fail the same way run alone with TMPDIR=/tmp.
