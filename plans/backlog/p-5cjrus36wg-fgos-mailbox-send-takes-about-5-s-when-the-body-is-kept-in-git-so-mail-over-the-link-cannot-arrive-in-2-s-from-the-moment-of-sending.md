---
id: p-5cjrus36wg
title: fgos mailbox send takes about 5 s when the body is kept in git, so mail over the link cannot arrive in 2 s from the moment of sending
status: proposed
area: agent-mailbox
workType: task
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

With mailbox.remote.bodyRef on, send pushes the body to origin before it records the mail; one traced send took about 8 s and over 100 git processes. Measured on 2026-12-25 on a release build: median 5.3 s from send, 0.6 s from hand-off to the bus.

# Done when

A mail sent with bodyRef on is in the peer mailbox and answered within 2 s of the send command (p99 on one machine), with git still holding the body.

# Notes

Owner chose on 2026-12-25 to ship message-bus level 1 with the 2 s bound measured from hand-off to the bus, and to fix send separately.
