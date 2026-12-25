---
id: p-zudfbjlg6h
title: A wake line typed but not submitted leaves an idle head stuck, and session type refuses to submit it
status: proposed
area: session-host
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-4tw2@fg-server
---

# Why

On 2026-12-25 the wake line for a settled run stayed as an unsubmitted draft in the composer of the idle lead of plan 261224-0746. The lead never read that its run had timed out. `fgos session type` refused `composer-not-empty` although the draft was fgOS own wake line, so the supervisor stopped the lead; the restart was refused `lane-pool-full` and the plan was left without a lead.

# Done when

When the composer of an idle head holds exactly the fgOS wake line, a documented door submits it, or the wake is confirmed as submitted or reported as failed. A draft with any other text is still never submitted or changed. A test proves both cases.

# Notes

Friction signature: settle-mail-does-not-wake-idle-head. Phase 6 of plan 261225-1225-mailbox-delivery-latency-and-loss shortens the wake line and does not name this case.
