---
id: p-fckq7laghm
title: The pack_release test scene passes FGOS_HEAD_TICKET and FGOS_HEAD_TICKET_PROGRESS on, so a test land can write into a real head ticket
status: proposed
area: coding-pack
workType: bug
discoveredFrom: p-dymwc4gqiv
created: 2026-12-25
createdBy: lead:fgos-nb73@fg-server
---

# Why

Scene::host in apps/fgos/tests/pack_release.rs removes the head's confinement, socket, persona and role variables but not FGOS_HEAD_TICKET and FGOS_HEAD_TICKET_PROGRESS. When the tests run under a head's ticket, a land made by the scene could write its progress into that real ticket file (ticket_progress.rs:23), and its refusal record would name that head (land/refusal.rs:55-59). Found by reading in the review of the FGOS_HEAD_ROLE fix; no failure was seen.

# Done when

The fgos host started by Scene::host inherits neither variable, and the pack_release tests pass with both set in the environment that runs them.

# Notes

packages/execution/engine/src/unit_run/verify.rs:131 already removes the progress variable for the unit verify. Footprint: apps/fgos/tests/pack_release.rs.
