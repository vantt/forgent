---
id: p-qwkcyaplwe
title: The idle-nudge event names a head with a suffix, so the supervisor it wakes cannot type into that head
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-fs3fn3enlo
created: 2026-12-15
createdBy: supervisor:fgos-ryzw@fg-server2
---

# Why

On 2026-12-15 the watcher raised needs-judgement for an idle head with unread mail, with ref head:secretary-miu:idle-nudge. session type head:secretary-miu answered target-not-stuck, because names_session finds no open event whose subject is that session. mailbox send --wake added no wake either (an earlier nudge was still unread). The event brings the supervisor on site but leaves it no door to act, so an idle head can keep mail unread until its next turn.

# Done when

An open idle-nudge event for a head lets session type reach that head, and a test shows an event for another head still does not.

# Notes

Code: names_session and raise_tending_failure in apps/fgos/src/wiring/supervision.rs. Related: p-7r4yxkqx3e (untested CLI version blocks the wake).
