---
id: p-hi447c2jbi
title: fgos can-i answers allow for a land by branch name from an observer or coach, although the relay refuses it
status: proposed
area: session-host
workType: bug
discoveredFrom: p-xtoff5w3za
created: 2026-12-30
createdBy: lead:fgos-a5kw@fg-server
---

# Why

The observer and coach rows allow `land` with refuseFlags --branch, --squash, --target and --footprint. `fgos can-i land <branch>` with the branch as a plain word matches the row and answers allow, while the head relay turns it into a branch land and refuses it. A plan check or a head that trusts can-i plans a step that cannot run. Nothing is let through: the refusal holds.

# Done when

can-i and the relay give the same answer for a land named by a positional branch, for a persona whose row refuses --branch, and one test holds the two together.

# Notes

Found by a review of plan 261229-1144-on-demand-observer. Start: route and decide in packages/session-host/rust/src/permissions.rs, and packages/run-supervisor/rust/src/head_relay.rs.
