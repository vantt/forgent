---
id: p-hmx2bqbepf
title: The E3 census door test times out its child process when release checks load the machine
status: proposed
area: event-store
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-vtnj@fg-server
---

# Why

test/event-store/door-fixtures.test.mjs, 'E3 census creates its own repositories and ignores caller repository paths', failed with spawnSync node ETIMEDOUT (45 s) in release run c-2756091-1797942872510 on main 6a5a433809, in the 14:00 release run c-1716149-1797921247906, and at the branch point of release check c-138597-1797938647208. Two leads measured it alone: it passes in 9 to 11 s. Trunk stays red at release and every plan has to explain the same red.

# Done when

The test passes within its limit during a release check on a loaded machine, with the same behaviour still asserted.

# Notes

Raised by the lead of plan 261222-1321-free-agent-slots-per-machine (help event b1d9a6587e4c2b7b). The same release run also saw 'a fallback runs along a chain of three candidates, one pane each' (test/run-supervisor/terminal-fallback.test.mjs) time out at 60 s waiting for the typed brief; seen once here, not confirmed as the same cause. Related: p-fqka5xu435, p-uwktdgeseo.
