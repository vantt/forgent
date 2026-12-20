---
id: p-ab53wmeaho
title: Plans view headName differs from the plan lead role, so a supervisor restart duplicates the lead
status: done
statusC: done
priority: P2
area: supervision
parent: p-fs3fn3enlo
created: 2026-12-09
createdBy: supervisor:fgos-l5yx@fg-server2
---

# Why

On 2026-12-09, fgos supervisor plans --json gave headName forgent-261209-0854-land-a-1d8f4 for plan 261209-0854-land-and-disk-reliability, whose lead field is head:lead-forgent-261209-0854-land-and. A stop under that headName answered not-live, and the start that followed created a second live lead for the same plan.

# Done when

The plans view headName is derived from the plan lead field when one is recorded, or session start lead refuses a second live lead for a plan that already has one.

# Notes

Evidence: plans/reports/supervisor-261209-1906-wake-drain.md (local, not landed).
