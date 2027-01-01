---
id: p-3u6qyjvsji
title: A chore for a session on one machine is queued only on the plan's claim machine, whose supervisor cannot do it
status: proposed
area: supervision
workType: task
created: 2026-12-30
createdBy: supervisor:fgos-ecx3@fg-server2
---

# Why

On 2026-12-30 at 13:32 a coordination-chore asked for head:lead-forgent-261229-2303-faster-81801 to be stopped on fg-server. Its ref was the plan, and the plan had just been handed to fg-server2, so the event was queued on fg-server2 (event ed27ea4a0420fde2). The supervisor there cannot stop a session on fg-server. Worse, the event's nextCommand names a role that a different, rightful lead held on fg-server2 at that moment: running it as written would have stopped the wrong lead.

# Done when

A chore about a session on a named machine reaches the supervisor of that machine even when its ref is a plan claimed elsewhere, and session stop run from such an event cannot stop a same-named head on another machine. A test covers a plan handed from machine A to machine B with a lead of the same role name on both.

# Notes

Rule today: supervision spec PS-8, ownerMachine follows the claim's current host. Not tried: raising the chore on the first machine with a head: ref, which by the same rule should stay there. fgos mailbox send to claude-k232@fg-server, by handle and by full session id, answered unknown-name with no candidates, although fgos identity resolve named that session as the remote holder of the role; the cause was not checked. Related: p-e5vp5rab62 (an answered question queued on the wrong machine).
