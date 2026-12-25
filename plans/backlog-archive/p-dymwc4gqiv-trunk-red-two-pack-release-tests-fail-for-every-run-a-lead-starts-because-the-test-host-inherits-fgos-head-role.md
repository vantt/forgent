---
id: p-dymwc4gqiv
title: "Trunk red: two pack_release tests fail for every run a lead starts, because the test host inherits FGOS_HEAD_ROLE"
status: done
statusC: done
area: coding-pack
workType: bug
created: 2026-12-25
createdBy: supervisor:fgos-behk@fg-server
---

# Why

Reported 2026-12-25 11:13Z by the lead of plan 261225-1142-land-check-judges-content-and-branch-changes. In apps/fgos/tests/pack_release.rs the tests pack_release::a_plan_the_coding_pack_fails_... and pack_release::a_phase_address_set_ready_... fail with end-state-not-approved whenever FGOS_HEAD_ROLE is set. Scene::host clears FGOS_CONFINED, FGOS_HEAD_REQUEST_SOCKET and FGOS_HEAD_PERSONA but not FGOS_HEAD_ROLE, which a runner inherits from the lead that started it. The lead reports that with only FGOS_HEAD_ROLE unset both pass and with it set both fail; the supervisor confirmed the missing env_remove in the file on main, and did not rerun the tests. The effect: cargo test --workspace is red in every unit a lead starts, so no writing unit or workflow gate of a plan that runs it can pass.

# Done when

Scene::host in apps/fgos/tests/pack_release.rs also removes FGOS_HEAD_ROLE (as head_relay.rs and outside_text.rs already do), and the pack_release tests pass both with FGOS_HEAD_ROLE set to a lead role and with it unset. The approval rule in production code is unchanged and no assertion is weakened.

# Notes

Fix: add .env_remove("FGOS_HEAD_ROLE") beside .env_remove("FGOS_HEAD_PERSONA") in Scene::host. Footprint: apps/fgos/tests/pack_release.rs only. Blocks phase 1 of plan 261225-1142-land-check-judges-content-and-branch-changes, whose lead waits for a mail that the fix is on main. Supervision event 8171dd2c3cb40bae.
