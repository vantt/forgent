---
id: p-fivi54fxcp
title: "An idle claude session on fg-server is not woken by mail: the wake answers unknown"
status: done
statusC: done
area: agent-mailbox
workType: bug
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

On 2026-12-25 a mail with --wake sent on fg-server itself to an idle claude session in herdr answered: it could not be nudged (unknown). The same mail across the two machines did not wake it either, so the cause is not the link or message-bus.

# Done when

A mail with --wake wakes an idle claude session in herdr on fg-server, and a refused wake names which check refused it, also when the mail arrived over message-bus, where the answer is now thrown away.

# Notes

CLI 2.1.358, herdr. The code unknown comes from the pane ownership checks in apps/fgos/src/wiring/mailbox_verbs/typed_wake.rs (cli session missing, different, stale, or another pid or start time). Which check fired is not known. The project entry environment holds PATH and HERDR_SOCKET_PATH.
