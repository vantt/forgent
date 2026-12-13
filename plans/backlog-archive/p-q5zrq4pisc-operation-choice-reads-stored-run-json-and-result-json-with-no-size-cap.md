---
id: p-q5zrq4pisc
title: Operation choice reads stored run.json and result.json with no size cap
status: done
priority: P2
area: runner
created: 2026-12-04
createdBy: supervisor:fgos-jzu4@fg-server2
---

# Why

src/runner/operation-choice.mjs (about lines 196 and 198) reads each run's run.json and result.json whole with fs.readFileSync before JSON.parse. A stored result is written by a worker, so an oversized or hostile file is read fully into memory on every operation choice over that assignment. Found by tier 8 (plan 261204-0825-tier-8-delivery closing report, Debt and notes).

# Done when

Both reads go through a bounded read (a byte cap, refusing or skipping an over-cap file the same way an unreadable one is skipped), and the owning test of operation choice proves an over-cap result.json is skipped without aborting the other runs.

# Notes

Source: plans/261204-0825-tier-8-delivery/reports/lead-261204-1947-tier-8-closing-report.md. Reuse an existing capped-read helper if one exists rather than adding a new one.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 9eb6adb7bd.
