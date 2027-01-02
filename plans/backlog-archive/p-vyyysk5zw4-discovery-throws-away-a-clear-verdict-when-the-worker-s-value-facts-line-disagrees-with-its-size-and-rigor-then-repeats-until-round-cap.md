---
id: p-vyyysk5zw4
title: Discovery throws away a clear verdict when the worker's value-facts line disagrees with its size and rigor, then repeats until round-cap
status: done
statusC: done
area: supervision
workType: task
ceiling: execute
intent: plan
created: 2026-12-24
createdBy: supervisor:fgos-tytb@fg-server2
---

# Why

On fg-server2, 2026-12-23 19:23 to 2026-12-24 00:13, six coding/discover runs on two rows passed with verdict clear and none was recorded. Each ended `discovery-unfinished: the value-facts line (effort=S risk=medium) does not match size light and rigor high` (.fgos/runtime/keeper/runs.log; cases wf-run-1798053831530-0c1d7f8b and wf-run-1798064787427-4f3b44d7). The check is value_facts_of in apps/fgos/src/wiring/item_discovery.rs. The size-to-effort and rigor-to-risk mapping is in core/skills/_shared/value-facts.md; one worker reported that it could not read its task spec and skill (permission denied). The worker states the same judgement twice, a mismatch leaves the case open, and the next start repeats the run without telling the worker what was wrong. The row then stops at round-cap although its judgement is finished.

# Done when

A clear verdict whose size and rigor are valid is recorded on its first run, or its worker is told the mismatch and corrects it inside the same run; a test in the owning discovery module covers a line that disagrees with size and rigor. A discovery worker can read the task spec and skill its assignment names.

# Notes

Found by the supervisor on event 1f4945bb4f42e8e9 (p-fkbm6ao62y, round-cap). Related: p-bwliiimpm7, whose live proof of effort and risk from a discover run cannot pass while this stands.
