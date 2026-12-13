---
id: p-ppvhyiiwsq
title: A unit whose executor fails to start (infra-exec-failed) fails over to the next pool member instead of failing the unit
status: done
priority: P2
area: runner
created: 2026-12-01
createdBy: supervisor:fgos-2hrw@fg-server2
---

# Why

On 2026-12-01 three gemini units failed in about 5s because agy rejected the configured model id; bind() did not try the next member of the pool, so two leads each had to re-run their units by hand on claude. A start failure says nothing about the task, so a retry on another member is safe and saves a lead round.

# Done when

A unit whose chosen executor fails before the worker starts (infra-exec-failed, model rejected, binary missing) is re-bound to the next pool member in the same run; the run record names both attempts; a test proves it with a member that fails to start.

# Notes

Evidence: .fgos/assignments/unit-run-1796089247561-cd97a91d, unit-run-1796089270646-e5a0d2e1; help events e85d4869b256f10d and 41353ec44c0baa1f. Root cause of these failures (stale gemini model id) is owner question q-fdps63kch4 and backlog p-vxklimatrs.

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 92a43ab255: an executor that fails to start (provider-spawn-error, no receipt) walks to the next pool member in the same run, both attempts recorded; proof tests/unit_run.rs.
