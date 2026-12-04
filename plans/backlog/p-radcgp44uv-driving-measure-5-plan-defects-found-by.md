---
id: p-radcgp44uv
title: Driving measure 5 (plan defects found by validation) has no source (observe, coding driving; priority low; the owner chose one row per unmeasured driving measure)
status: done
priority: P3
area: coding-domain
created: 2026-11-21
---

# Why

The definition `m5-plan-defects.query.json` requires `fgos.plan.defect.found`, which no producer emits, so the measure answers `unmeasured`. The plan validation step finds defects but leaves no record of them.

# Done when

The plan validation step declares `fgos.plan.defect.found` where it is used and writes one record per defect through the write door, ref'd to the plan; the m5 definition answers rows on a fixture plan; no Observe source file changes.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done 2026-12-04 by plan `plans/261204-0552-tier-7-domain` phase 1, commit `94000bec41`: `fgos.plan.defect.found` declared in the coding domain kinds file; `fgos-coding-validating` names the `fgos metrics record` call; the test asserts m5 rows on the fixture plan; no Observe source changed. The first live run that writes records is named debt in the plan closing report.
