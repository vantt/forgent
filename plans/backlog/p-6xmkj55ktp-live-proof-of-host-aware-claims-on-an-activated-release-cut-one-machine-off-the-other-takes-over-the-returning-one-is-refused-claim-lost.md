---
id: p-6xmkj55ktp
title: "Live proof of host-aware claims on an activated release: cut one machine off, the other takes over, the returning one is refused claim-lost"
status: proposed
area: supervision
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Criterion 10 of plan 261221-1051-host-aware-claims is provable only on the activated release across two real machines (fg-server and fg-server2): presence staleness on the observer's clock, the takeover in the watcher tick and the claim-lost fence on land cannot be shown by unit or two-fixture tests alone. Per the ready-plan law this live-proof criterion never holds the plan; it is one named follow-up with an owner.

# Done when

On an activated release carrying the plan, on fg-server and fg-server2: one machine is cut off from origin while it holds a running plan, the other takes the claim over after supervisor.claimTakeoverAfterSec (watcher raises one claim-taken-over line), and the cut-off machine, once back, is refused claim-lost on fgos land with its branch and worktree intact. The run is recorded in plans/261221-1051-host-aware-claims/reports/live-proof.md. Owner: supervisor.

# Notes

Source: plan 261221-1051-host-aware-claims, closing report, criterion 10 [core][live-proof: supervisor].
