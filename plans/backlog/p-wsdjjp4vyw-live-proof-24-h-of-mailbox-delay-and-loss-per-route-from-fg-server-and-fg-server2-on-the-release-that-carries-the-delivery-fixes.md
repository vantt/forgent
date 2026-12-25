---
id: p-wsdjjp4vyw
title: "Live proof: 24 h of mailbox delay and loss per route from fg-server and fg-server2 on the release that carries the delivery fixes"
status: proposed
area: agent-mailbox
workType: task
discoveredFrom: p-whvn2fgyep
notBefore: 2026-12-27T13:00:00Z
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
