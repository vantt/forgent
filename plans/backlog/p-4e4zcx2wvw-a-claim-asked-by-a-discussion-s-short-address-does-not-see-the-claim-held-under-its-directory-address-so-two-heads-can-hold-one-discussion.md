---
id: p-4e4zcx2wvw
title: A claim asked by a discussion's short address does not see the claim held under its directory address, so two heads can hold one discussion
status: proposed
area: work-item
workType: bug
created: 2026-12-29
createdBy: lead:fgos-rgyy@fg-server2
---

# Why

A discussion can be claimed under two ref names: the short address discussion:ds-<id> and the directory address with its topic. When the directory address is claimed, the door also looks at the short ref. The other direction is missing: a call that arrives with the short address, on a machine whose record is stale and cannot resolve it to the directory address, looks only at the short ref, finds nothing and creates a second claim. Two heads on two machines could then hold the same discussion. Found by reading in a review on 2026-12-29; not reproduced by a test, and not seen live.

# Done when

A claim asked under either address of a discussion is refused, naming the holder, when origin holds a claim under the other address, also on a machine whose record does not know the directory address. A two-machine test in apps/fgos/tests holds it in both directions.

# Notes

apps/fgos/src/wiring/backlog_door.rs: short_form, GitClaims::standing and GitClaims::create, since commit 39c895ae07. One claim ref per discussion id, instead of one per address, looks like the direct way; not checked against claims already on origin. Neighbour: p-x2itynuoew (the same two addresses, for the --base version).
