---
id: p-nnb5zlde5n
title: Test two_concurrent_lands_into_one_target_serialize is flaky under load
status: proposed
priority: P2
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-10
createdBy: agent:claude-jpko@fg-server2
---

# Why

Under a loaded machine the second land returned resource-busy (RemoteFetch held by a live writer) instead of land-slot-already-held and failed the land gate once; the rerun passed.

# Done when

The test accepts only the documented refusal, or the land maps the fetch contention to land-slot-already-held; ten reruns under load stay green.

# Notes

found during the rc.21 release, 2026-12-11
