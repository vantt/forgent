---
id: p-drgduss52o
title: "apps/fgos head_session test for a row the owner wants discussed is red on main: intent-owner-only"
status: proposed
area: work-item
workType: bug
created: 2026-12-30
createdBy: agent:claude-h3l2@fg-server2
---

# Why

head_relay::the_keeper_records_that_a_row_the_owner_wants_discussed_needs_a_shaper_and_no_discovery fails at apps/fgos/tests/head_session.rs:687 on main (5bba78c4b1) on fg-server2: `backlog set p-aaaaaaaaaa --intent discuss` is refused intent-owner-only. It also fails with an empty environment. Every verify that picks this test carries the red.

# Done when

The test is green on main, or its expectation is changed with the reason, without weakening what it proves about who may set an intent.

# Notes

Found by the pre-land verify of plans/261229-2303-faster-verify-by-better-test-selection on 2026-12-30. Proposed owner: head:supervisor-forgent.
