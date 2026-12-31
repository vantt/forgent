---
id: p-wsdjjp4vyw
title: "Live proof: 24 h of mailbox delay and loss per route from fg-server and fg-server2 on the release that carries the delivery fixes"
status: proposed
area: agent-mailbox
workType: task
dependsOn:
  - p-xetrmaxtj4
discoveredFrom: p-whvn2fgyep
notBefore: 2026-12-31T13:00:00Z
waitingOn: owner:supervisor
created: 2026-12-25
createdBy: lead:fgos-pmkl@fg-server2
---

# Why

Plan 261225-1225-mailbox-delivery-latency-and-loss is on main (1c598cf863). Its criterion 9 is [core][live-proof: supervisor]: only an activated release on both machines shows whether the scheduled cross-machine sync brings receipts back, and what the idle nudges come to. Before the fix, 11 mails to another machine had no receipt and one mail without a wake waited 11.8 h.

# Done when

24 h after the release carrying 1c598cf863 is active on both fg-server and fg-server2, `fgos mailbox status --json` is read on each machine and its numbers per route (woken, wakeDropped, notWoken, inbound), the send-to-receipt delay of mail to other machines and the kept idle nudge results are reported to the owner beside the table Numbers before any change of that plan.

# Notes

Owner of the proof: supervisor. The due instant set on this row assumes the release is activated within a day of the land; if it is activated later, move it to 24 h after activation. receiptLatencyMs covers only sends of the last 24 h, so read it at the end of the window.

Reading 1, fg-server2, 2026-12-29 20:01 (+07), `fgos mailbox status --json`; the fix has been active here since 2026-12-25 21:01. Not met yet:

| Route | Mails | p50 / p95 / max | Not delivered |
|---|---|---|---|
| woken | 203 | 4.4 s / 44 s / 4.0 h | 10 waiting, 12 expired |
| wake dropped by a quota | 25 | 12 s / 44 s / 45 s | 0 |
| no wake asked | 37 | 2.7 min / 75 min / 92 min | 2 waiting, 1 expired |
| from another machine | 0 | - | - |
| to another machine | 3 (sent 19:21 to 19:32) | no receipt for any | 3 waiting |

The 12 waiting mails belong to two sessions that never drained. No idle nudge result is kept: `idle-nudges.json` holds one entry from 2026-12-24, without a result. fg-server was not read. It refuses its own mail to fg-server2 (p-xetrmaxtj4), so the cross-machine part is measured again after that fix is active on both machines; whether that refusal also explains the missing receipts is not proven. If the release comes later than 2026-12-30 20:00 (+07), move the due instant to 24 h after it.
