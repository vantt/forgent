---
id: p-ajqubrukxl
title: "Live proof: after the release that carries it, the keeper starts discovery of committed items by itself, never more than two at once"
status: proposed
area: supervision
workType: task
discoveredFrom: p-6iycmpub6m
waitingOn: owner:supervisor
created: 2026-12-23
createdBy: lead:fgos-xjje@fg-server2
---

# Why

Acceptance criterion 10 of plan 261222-1720 can only be proven on an activated release; the code landed as 56d8655a1f.

# Done when

Within 24 hours after a release that contains 56d8655a1f is activated, at least one item moved from item:init to a discussion with no hand start, no more than two discoveries ran at once, and fgos config check was run outside a sandbox on that release.

# Notes

Owner: supervisor. Due 24 hours after that release is activated; the instant is set when it is. Closing report: plans/261222-1720-keeper-opens-the-discover-case/reports/closing.md
