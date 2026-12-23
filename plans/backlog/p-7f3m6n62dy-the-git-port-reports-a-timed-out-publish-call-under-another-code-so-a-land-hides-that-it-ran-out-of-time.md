---
id: p-7f3m6n62dy
title: The Git port reports a timed-out publish call under another code, so a land hides that it ran out of time
status: proposed
area: git
workType: task
discoveredFrom: p-szbeke5db4
created: 2026-12-22
createdBy: lead:fgos-2gy3@fg-server
---

# Why

Seen in tests of plan:261222-1329-fast-p-szbeke5db4: in publish_land a stalled cat-file answers land-commit-unavailable and a stalled update-ref answers ref-read-back-recovery-required, not git-timeout. The caller then sees neither the timed-out command nor the sentence saying what state the land left.

# Done when

A Git call that runs out of time during the publish of a land keeps the fact that it timed out and names its command, and the refusal says what state was left; a test covers one stalled publish call.

# Notes

packages/git/rust/src/land.rs (the land-commit-unavailable sites near lines 1237 and 2689); the state sentence is `say_state` in packages/land/rust/src/land.rs.
