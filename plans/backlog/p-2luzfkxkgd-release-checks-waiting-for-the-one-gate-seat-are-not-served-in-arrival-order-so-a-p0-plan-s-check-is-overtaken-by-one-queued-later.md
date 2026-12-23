---
id: p-2luzfkxkgd
title: Release checks waiting for the one gate seat are not served in arrival order, so a P0 plan's check is overtaken by one queued later
status: proposed
area: supervision
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-zynu@fg-server2
---

# Why

take_gate in packages/run-supervisor/rust/src/head_request.rs says a check waits in line, but every waiting check polls the seat every 25 ms with no order among them, so whichever polls first after a release wins. Seen on fg-server2 on 2026-12-23: check c-624704-1798010594121 of the P0 plan 261223-0017 started at 14:23, check c-34186-1798013706456 of plan 261223-0703 started at 15:15, and when the seat was freed at 16:48 the later one took it. The P0 check was still waiting after 3 hours with its code finished. Nothing bounds how often a check can be overtaken.

# Done when

When several release checks wait for the gate seat, a freed seat goes to the live check that has waited longest; a marker left by a dead waiter never holds the line; a release run still yields to any waiting check; one owning test in packages/run-supervisor/rust/tests/head_request.rs proves it.

# Notes

Follows p-lyyymkebsf, which made only a release run yield to a waiting check. The waiting markers already exist, but refreshing one rewrites its since value, so arrival time would have to be kept apart from freshness. Whether plan priority should also order the line is not decided here.
