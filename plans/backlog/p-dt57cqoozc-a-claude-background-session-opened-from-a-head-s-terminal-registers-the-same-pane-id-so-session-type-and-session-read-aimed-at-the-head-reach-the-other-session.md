---
id: p-dt57cqoozc
title: A Claude background session opened from a head's terminal registers the same pane id, so session type and session read aimed at the head reach the other session
status: proposed
area: identity
workType: bug
created: 2026-12-30
createdBy: supervisor:fgos-3ia2@fg-server2
---

# Why

On fg-server2, 2026-12-30, two live sessions are registered on herdr pane w6:p45Z: claude-xkmn (pid 26261, role lead:SUPERVISOR) and claude-o66y (pid 1417434, a Claude background session, `claude bg-spare`, no role). `fgos session type lead:SUPERVISOR` answered submitted for claude-xkmn, but the line was handled by claude-o66y, which found its own inbox empty and said so by mail (cf001f4330b4868b). Mail to lead:SUPERVISOR is recorded for claude-xkmn; the send of f9ec336e290c7bd3 answered that an earlier nudge is still unread and added no wake. A live proof (p-dra7cdpg2c) has waited on such mail since 2026-12-28, and a supervisor that types into a stuck head can instruct a session it did not name.

# Done when

With a head and a background session of the same terminal both live, `fgos session type <head>` and `fgos session read <head>` either reach the session that holds the named role or refuse, naming the other session on that pane; a test covers two live sessions registered on one pane id.

# Notes

Seen by head:supervisor-forgent. Not proven: how the background session came by the pane id (likely inherited from the environment of the terminal that started it; reading its environment was refused), and whether claude-xkmn takes any turn while the pane shows the other session. Related friction signatures: mailbox-recipient-never-drains, mailbox-wake-typed-inbox-empty, mailbox-unread-nudge-blocks-later-wake. Related row: p-ncbcwj56cz (two sessions for one role).
