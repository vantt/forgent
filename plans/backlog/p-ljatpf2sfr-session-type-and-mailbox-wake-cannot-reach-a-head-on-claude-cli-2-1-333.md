---
id: p-ljatpf2sfr
title: session type and mailbox wake cannot reach a head on Claude CLI 2.1.333
status: proposed
priority: P1
area: session-host
created: 2026-12-01
createdBy: supervisor:fgos-qbua@fg-server2
---

# Why

On 2026-12-01 the supervisor could not unstick an idle lead: session type refused with code unknown ('nothing was typed') on an empty composer, and mailbox --wake answered version-not-tested. The only way left was stop and restart, which loses the lead's context.

# Done when

session type submits a line into an idle Claude 2.1.333 pane, or mailbox --wake nudges it, proven against a live pane.

# Notes

Evidence: plans/reports/supervisor-261201-1401-wake-drain.md; lead head:lead-forgent-261201-1157-one-re-296e7 (old holder claude-rzov@fg-server2).
