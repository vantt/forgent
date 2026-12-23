---
id: p-xqje7x5kg3
title: Keeper wakes the supervisor for optional steps of a running workflow case that its live lead is driving
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-gfuj@fg-server
---

# Why

On 2026-12-22 06:28:26Z the keeper raised four needs-judgement events with reason needs-missing for validate-plan, scout-blast-radius and resolve-question of two coding/deliver runs (wf-run-1797920764850-eb5bd70b and wf-run-1797920769646-31ac7100). Both runs belong to plan 261222-1138-value-facts-intake-discover, whose lead was live and dispatched validate-plan itself within 50 seconds. The supervisor had nothing to supply. This differs from p-4oqzqvx4nl and p-vpaiwcp6fh, which cover runs of plans that are already closed.

# Done when

An eligible step of an open case that its lead chooses to run carries a need or a hold reason, so the keeper raises no needs-missing event while that lead is live. A test at the record producer covers a role-only coding/deliver step.

# Notes

Cause read in code: records_of_case in packages/workflow/rust/src/records.rs fills needs only from a unit capability; the coding/deliver operations in domains/coding/workflows/deliver.yaml name a role and no capability, and the record gets no hold. keeper.rs decide() then raises needs-missing. Events 19fc8ba2c35720f7, 47bb80158c8671f8, 62f71b109354322c, a1763346150033bc. p-4oqzqvx4nl and p-vpaiwcp6fh describe one same defect twice.
