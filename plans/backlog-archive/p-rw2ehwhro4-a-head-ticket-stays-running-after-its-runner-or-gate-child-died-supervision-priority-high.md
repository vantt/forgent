---
id: p-rw2ehwhro4
title: A head ticket stays running after its runner or gate child died (supervision, priority high)
status: done
statusC: done
priority: P1
area: supervision
parent: p-fs3fn3enlo
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
---

# Why

c-13588 kept pid 3578128 that no longer exists; c-36363 showed running for 4 hours. A lead waits on a ticket that can never settle.

# Done when

A ticket whose runner process or gate child is gone is closed failed by the supervisor tick.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
