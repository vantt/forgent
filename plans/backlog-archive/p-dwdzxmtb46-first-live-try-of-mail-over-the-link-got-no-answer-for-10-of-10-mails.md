---
id: p-dwdzxmtb46
title: First live try of mail over the link got no answer for 10 of 10 mails
status: wontfix
statusC: dropped
area: agent-mailbox
workType: bug
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

On 2026-12-25, fg-server2 sent 10 mails to shell-p3zl@fg-server: the link was up and status arrived, but no answer came back over the link (linkReceipts unanswered 10).

# Done when

The cause is read from message-bus.log on fg-server and fixed, and mails from fg-server2 to fg-server are answered over the link.

# Notes

The receiver writes the reason it cannot take a mail only on its own machine; the sender shows nothing.
