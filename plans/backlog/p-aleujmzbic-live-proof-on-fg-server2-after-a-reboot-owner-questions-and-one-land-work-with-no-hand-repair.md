---
id: p-aleujmzbic
title: "Live proof on fg-server2: after a reboot, owner questions and one land work with no hand repair"
status: proposed
area: event-store
workType: task
notBefore: 2026-12-27T03:00:00Z
waitingOn: owner:supervisor
created: 2026-12-23
createdBy: supervisor:fgos-tzo5@fg-server2
---

# Why

Criterion 7 of plan 261223-0017-reboot-keeps-repository-identity (landed as 6aeedca93e) can only be proven on an activated release. The tests simulate a changed device number; no real reboot has been observed with the new code.

# Done when

On fg-server2, with the release that carries 6aeedca93e active, `fgos questions` and one land work with no hand repair, and `stat -c %d .` is recorded so the reader can see whether the device number changed. If it did not change, the result says so and does not claim the renumbering case.

# Notes

Owner of the proof: lead:SUPERVISOR. Due 24 hours after that release is activated, or at the first reboot of fg-server2 after it. Source: plans/261223-0017-reboot-keeps-repository-identity/reports/lead-261223-2013-reboot-identity-closing.md
