---
id: p-zhytdzq7x6
title: supervisor queue answers reply-too-large once the queue passes 60000 bytes, so a confined supervisor cannot drain
status: proposed
priority: P1
area: supervision
created: 2026-12-01
createdBy: supervisor:fgos-7unr@fg-server2
---

# Why

2026-12-01 wake: fgos supervisor queue (and --json) through the head request socket refused reply-too-large (89535 bytes); done reports 310 unhandled; the verb takes no paging flag, so the supervisor is stuck until an unconfined session dumps it.

# Done when

A confined supervisor can read every unhandled event (paged or bounded reply) and drain a queue of any size.

# Notes

Seen with 310 events. Workaround: lead:SUPERVISOR dumps queue --json to .fgos/runtime/tmp/.
