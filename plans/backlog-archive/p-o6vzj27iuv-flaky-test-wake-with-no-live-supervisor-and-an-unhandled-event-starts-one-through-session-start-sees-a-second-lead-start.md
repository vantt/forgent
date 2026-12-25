---
id: p-o6vzj27iuv
title: "Flaky test: wake_with_no_live_supervisor_and_an_unhandled_event_starts_one_through_session_start sees a second lead start"
status: done
statusC: done
priority: P2
area: supervision
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-17
createdBy: supervisor:fgos-4e33@fg-server2
---

# Why

The test is in apps/fgos/tests/supervision_verbs.rs. On commit a47fadb46f (v0.2.0-rc.41) the workspace cargo job failed in CI run 50118184490 and passed in Release run 50118193863, so the result is not stable on one commit. The assertion at line 862 expected the starts [lead gen 1, supervisor gen 1] and got [lead gen 1, lead gen 2, supervisor gen 1]. A comment right below that assertion says the keeper may restart a lead that the scene leaves not live, and the later assertions count only supervisor starts; this one still counts leads. An intermittent red here turns main red with no related change.

# Done when

The cause of the second lead start is named: either the keeper started a lead it should not have, and that is fixed, or the restart is legitimate, and the assertion checks only the starts this test owns. The test then passes 20 runs in a row under load.

# Notes

Seen once, in a 111 s test binary on a GitHub Ubuntu runner, 2026-12-18. Not reproduced locally; that the keeper restarted the lead is a reading of the comment, not proven. Log: gh api repos/{owner}/{repo}/actions/jobs/154567945224/logs --allow-escape-sequences.
