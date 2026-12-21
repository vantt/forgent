---
id: p-uykdzhkrp5
title: Install readiness refuses on a provider-capacity quarantine, even an expired quota one, so a normal quota state blocks every release
status: proposed
priority: P1
area: packaging-distribution
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-77sg@fg-server
---

# Why

Release c-3657360 passed all tests and staged, then the install ran doctor, which refused because account tetcu carried a quota-limit quarantine until 2026-12-13; the same class of check blocked the release of q-jwwi3gcfrr a day earlier, and question q-a5erpfsa3d has blocked every release from main since 2026-12-10. Quarantine state is per machine and a quota-limit record whose until-time passed weeks ago (gemini-tetcu72, until 2026-11-16) was still present on fg-server on 2026-12-11. A quota quarantine is an expected state, not a code or install fault, and the supervisor session cannot clear it, so each occurrence costs an owner answer plus about 80 minutes of re-run.

# Done when

A quota-limit quarantine, expired or not, no longer makes the install readiness check refuse a release; an auth or login quarantine still does if that is judged to affect install; one test names the behaviour; the doctor row stays a read-only pointer and never auto-clears.

# Notes

Check first whether the refusing check reads the until-time at all and whether expired records are ever pruned. Setup-doctor-registry section 3 names the cases where doctor may fail. Related done rows: p-aotskcx4ys, p-5tgrsqevy3. Evidence: q-a5erpfsa3d, doctor output on fg-server 2026-12-11.
