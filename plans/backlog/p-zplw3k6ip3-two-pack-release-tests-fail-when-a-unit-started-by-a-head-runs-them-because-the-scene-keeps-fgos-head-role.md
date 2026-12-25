---
id: p-zplw3k6ip3
title: Two pack_release tests fail when a unit started by a head runs them, because the scene keeps FGOS_HEAD_ROLE
status: proposed
area: work-item
workType: bug
discoveredFrom: p-32aibvgmma
mergedInto: p-dymwc4gqiv
created: 2026-12-25
createdBy: lead:fgos-nb34@fg-server2
---

# Why

The unit verify `fgos coding test run` of a head's run is red on two tests of apps/fgos/tests/pack_release.rs that the change under test did not cause: a_plan_the_coding_pack_fails_is_refused_ready_naming_five_errors_and_writes_no_event and a_phase_address_set_ready_asks_no_pack_and_a_release_without_the_pack_says_it_checked_nothing. Both answer end-state-not-approved. It happened in both writing units of plan 261225-2026 (unit-run-1798208098613-1bba6bff and unit-run-1798211074562-add7e366), while all pack_release tests passed in the coding verify of the same first commit on the host (ticket c-4500-1798209204554). A red unit verify makes a lead prove by hand that the red is not its own.

# Done when

The pack_release tests pass with FGOS_HEAD_ROLE set to a head role in the environment that runs them, with no test skipped and the approval guard of backlog_host.rs unchanged.

# Notes

Read in the source, not tried: the scene's host call removes FGOS_CONFINED, FGOS_HEAD_REQUEST_SOCKET and FGOS_HEAD_PERSONA (pack_release.rs:185-187) but not FGOS_HEAD_ROLE, and backlog_host.rs:342-347 asks for the owner's approval when the persona is unresolved and FGOS_HEAD_ROLE is set. Likely fix: remove that variable in the scene too, and look for the same gap in the other test scenes.
