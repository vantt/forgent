---
id: p-7svdtjfsij
title: A confined head's private /tmp lives in RAM and the agent CLI's task outputs fill it (13 GB in one lead), exhausting host memory
status: proposed
priority: P1
area: runner
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-13
createdBy: agent:claude-ejwo@fg-server
---

# Why

On 2026-12-13 host memory ran out (about 1 GB of 30 GB available, swap full, Shmem 19.9 GB) while two lead heads ran the speed plans 261213-0816-fast-lane-and-unblocking and 261213-0816-land-and-run-fail-early-visible. Each confined head runs under bwrap with a private --tmpfs /tmp; the agent CLI's own tool-output directory (/tmp/claude-1000) inside it is never cleaned and reached 13 GB in one sandbox and 2.6 GB in the other (du on /proc/<pid>/root/tmp). Workers then timed out in cold cargo compiles, land and resource-check gates hit ETIMEDOUT, and one lead's request socket died. Sleeping both leads freed about 15 GB at once. Friction class confined-tmpfs-fills-ram. Changing what the sandbox mounts is a trust-boundary change and needs the owner's choice.

# Done when

A confined head's /tmp (or at least the agent CLI's temp directory) no longer grows host RAM without bound: it is bound to disk under the assignment directory or size-capped, and the agent CLI's finished task outputs are cleaned on rotation; a lead running for 8 hours keeps its sandbox /tmp under a stated cap, measured with du on /proc/<pid>/root/tmp.

# Notes

Source: plans/reports/audit-261213-0036-coding-domain-speed-audit.md (follow-up found while running plan 261213-0816-stop-self-congestion). Candidate home: a new phase of 261213-0816-stop-self-congestion once the owner chooses.
