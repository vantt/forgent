---
id: p-sg3u44e2wh
title: Two discoveries started in one keeper wake fetch the trunk at once and one gives up with resource-busy
status: proposed
area: supervision
workType: task
created: 2026-12-31
createdBy: lead:fgos-nnab@fg-server
---

# Why

One supervisor wake starts up to maxDiscoveries `workflow start --item` processes side by side. Each fetches the trunk's remote-tracking ref (head_claim.rs origin_discussions, branch_refresh.rs fetch_trunk). The Git door lets one live writer hold that ref and answers the other `resource-busy` (packages/git/rust/src/refs.rs), and no caller tries again, so that discovery ends with `discovery-origin-unreadable: resource-busy`, opens no case and gives its claim back. Read from the source, not yet reproduced alone: the keeper still counts the start, so the row also holds a discovery place until the overdue window ends. The test max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest (apps/fgos/tests/supervision_verbs.rs) is red from it on a loaded host.

# Done when

Two discoveries started in one wake both open their case while they fetch the same trunk, proven by a test that makes the two fetches overlap; a fetch that stays busy past a short bound still fails by name.

# Notes

Found 2027-01-01 in the host verify of plan 261231-1228-backlog-view-off-main (ticket c-153500-1798744392599, two reds in a row, load 9 to 35). Source reading by unit-run-1798748269311-c624ea9e: no commit of that plan changes the fetch. The branch point had no Rust result, because the verify was stopped for disk space, so trunk is not yet measured. Smallest fix seen: a short bounded retry on resource-busy in fetch_trunk.
