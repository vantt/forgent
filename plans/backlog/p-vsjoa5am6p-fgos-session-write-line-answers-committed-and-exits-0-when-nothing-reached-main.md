---
id: p-vsjoa5am6p
title: fgos session write --line answers committed and exits 0 when nothing reached main
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-ni5l@fg-server2
---

# Why

On 2026-12-22 at about 18:17 the supervisor head on fg-server2 ran fgos session write on the program board log.md twice with --at top --line. Both printed committed with an empty commit id and exited 0. Neither line is in the local file or on origin/main. A catch-up on that checkout was refused main-checkout-dirty-overlap in the same minutes, and the supervisor on fg-server was writing the same file; which of the two caused the loss is not confirmed. A head that trusts the answer loses the record.

# Done when

A session write that puts no commit on main exits non-zero with a named refusal code, and a success always prints the commit id. One test covers a write that cannot land.

# Notes

Friction class session-write-false-success, recorded 2026-12-22.
