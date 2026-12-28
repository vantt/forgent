---
id: p-aleujmzbic
title: "Live proof on fg-server2: after a reboot, owner questions and one land work with no hand repair"
status: proposed
area: event-store
workType: task
notBefore: 2026-12-29T02:00:00Z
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
Checked 2026-12-28 on fg-server2 by head:supervisor-forgent: the machine has been up since 2026-12-22 (boot id e635c519-2d08-4d36-a496-ac7492f86e9c), before 6aeedca93e landed on 2026-12-23, so no reboot has happened with the new code and the proof cannot be taken yet. stat -c %d . is 66308 now, the value to compare after the next reboot. fgos questions works.
Checked again 2026-12-28 13:32 +07 on fg-server2 by head:supervisor-forgent, release 3b0b59ed: same boot id e635c519-2d08-4d36-a496-ac7492f86e9c, up since 2026-12-22 23:56, so there is still no reboot with the new code and the proof cannot be taken. stat -c %d . is 66308, unchanged. fgos questions works. Not met; it waits for the next reboot, not for a date.
