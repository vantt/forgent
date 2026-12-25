---
id: p-aizfbdnvfc
title: A machine on an older release reads the presence of an upgraded machine as never published, because a new signed field breaks its signature check
status: proposed
area: identity
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-dzuj@fg-server
---

# Why

On 2026-12-25 at 03:51 on fg-server, eleven holder-presence-unknown events said fg-server-sqs7es never published a presence. Its presence ref on origin was at seq 737, published at 03:46. The release activated on fg-server at about 03:45 publishes a new signed field, freeLeads (commit b160f53f57). The PresenceRecord of an older release has no such field, drops it on reading and rebuilds the signed bytes without it, so the signature no longer matches. The presence of fg-server2 carried no freeLeads at that time, which fits an older release there. While two machines run different releases, a real loss of the upgraded machine is not detected and its claims are never taken over, and its supervisor gets one false event per claim.

# Done when

A reader verifies the signature over the record as published, so a record with a field the reader does not know is still judged fresh or stale, proven by a test at the owner of the presence record. A record that is present but fails verification is reported with its own reason, not as never published.

# Notes

Read from the code and the two refs, not reproduced; the release active on fg-server2 was not read. Supervision events 44a0340447b32f54 and ten more of the same kind. Until this is fixed, releasing the same version on both machines ends the condition. Related: p-psb6nbdcin, p-rccrkimgdd.
