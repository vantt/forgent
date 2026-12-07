---
id: p-47dtc3qfi5
title: "Live check: after the next real release every running head moves onto the new activation (supervision)"
status: proposed
priority: P1
area: supervision
created: 2026-12-01
createdBy: supervisor:fgos-dcuf@fg-server2
---

# Why

Plan 261201-0831-heads-follow-new-release-and-own-login closed with acceptance criterion 8 (debt-ok) unmet: no real release ran before close, so the keeper's release rotation is proven only by tests (keeper.rs, rotate.test.mjs), never live.

# Done when

After the next real `fgos release run`, `fgos session list` shows every running head on the new activationId within one keeper tick plus one turn; or the failure is recorded with its cause.

# Notes

Source: plans/261201-0831-heads-follow-new-release-and-own-login/reports/lead-261201-1057-closing.md (criterion 8 and Findings deferred). Caveat: an idle-mode watcher tick does not tend heads. If it fails, first look at a keeper release order that failed after the ledger recorded it (not retried until the next activation; a dead detached executor raises nothing).

Plan 261205-1653 (2026-12-07): waits for the first real release after this plan.
