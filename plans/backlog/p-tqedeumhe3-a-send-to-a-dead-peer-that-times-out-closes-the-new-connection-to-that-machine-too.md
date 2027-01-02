---
id: p-tqedeumhe3
title: A send to a dead peer that times out closes the new connection to that machine too
status: proposed
area: message-bus
workType: bug
created: 2026-12-31
createdBy: agent:claude-h3l2@fg-server2
---

# Why

In packages/machine-link/rust/src/connect.rs a send that times out after 2 s closes every connection to the machine, so the link drops for about 0.5 s and compares again.

# Done when

Only the connection the send used is closed.

# Notes

Found while shortening the slowest Rust tests on 2026-12-31; not reproduced outside the test machines.
