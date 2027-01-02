---
id: p-tzqdqzj2eg
title: A failed git fetch of a mailbox body ref stalls mailbox sync for about 60 s
status: proposed
area: message-bus
workType: bug
created: 2026-12-31
createdBy: agent:claude-h3l2@fg-server2
---

# Why

fetch_family in packages/git/rust/src/remote.rs answers Ok(false), meaning a mirror moved, when the git fetch itself failed; transfer in apps/fgos/src/wiring/mailbox_body.rs then retries for the whole lock wait and spawns hundreds of git processes.

# Done when

A failed fetch is reported as an error at once, told apart from a mirror that moved.

# Notes

Found while shortening the slowest Rust tests on 2026-12-31; not reproduced outside the test machines.
