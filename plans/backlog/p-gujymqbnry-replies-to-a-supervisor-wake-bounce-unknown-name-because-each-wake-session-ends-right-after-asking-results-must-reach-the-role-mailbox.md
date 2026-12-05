---
id: p-gujymqbnry
title: Replies to a supervisor wake bounce unknown-name because each wake session ends right after asking; results must reach the role mailbox
status: done
priority: P1
area: supervision
created: 2026-12-04
createdBy: secretary:fgos-nryq@fg-server2
---

# Why

A supervisor wake session asks its question by mail and ends. The reply is addressed to that session's name, which no longer exists, so it bounces unknown-name. Seen about 8 times on 2026-12-04 and 2026-12-05. The answer never reaches anyone and the asker has to re-ask or poll.

# Done when

A reply to a supervisor wake lands in the mailbox of the role (head:supervisor-forgent), not of the ended session, and is read by whichever supervisor session is alive next. One test owns the reply-after-session-ended case.

# Notes

Owner order 2026-12-05, relayed by lead:SUPERVISOR; goes into the small stabilization plan after 261204-2320.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 5a2766ac8f.
