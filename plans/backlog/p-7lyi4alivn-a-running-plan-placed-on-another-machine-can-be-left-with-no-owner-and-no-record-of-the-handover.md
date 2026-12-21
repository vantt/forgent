---
id: p-7lyi4alivn
title: A running plan placed on another machine can be left with no owner and no record of the handover
status: proposed
priority: P1
area: supervision
workType: task
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-x2in@fg-server2
---

# Why

Plans 261213-0816-fast-lane-and-unblocking and 261213-0816-land-and-run-fail-early-visible were running with host fg-server-sqs7es and claim null while the owning machine had stopped working on them. Nothing marked them released or closed, so this machine could start leads on them (the keeper shows them as running elsewhere and does not, but a hand start has no such check once the claim is empty). The first paths land after the move was then refused host-change-refused, because the host the claim carries differs from the host in plan.md, and the spec offers no verb to move the host of a running plan; the fix needed a hand commit pushed from a clean worktree.

# Done when

The machine that stops working on a running plan records a release or a handover through one verb, and a lead start or a paths land on another machine either follows that record or refuses naming it; the host of a running plan can be moved through a supported verb, with the land guard left in place for every other change.

# Notes

Found 2026-12-16 by the supervisor. Related: the host-change guard in packages/supervision/rust/src/land.rs (require_host_unchanged), the Placement rule in docs/platform/supervision/spec.md, and backlog row p-fexngskgm4 opened by a lead the same day for the refusal itself.
