---
id: p-siwamt2owf
title: A head renamed mid-flight cannot ack or cancel the owner questions it asked under its old role
status: wontfix
statusC: dropped
priority: P2
area: supervision
parent: p-u6geosaqa2
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-04
createdBy: supervisor:fgos-tthy@fg-server2
---

# Why

On 2026-12-04 the shaper of ds-3in4yb5thk was renamed from head:shaper-backlog-to-ready-pipeline to head:shaper-work-item-record. Its open questions q-6gwdfa3xdi, q-eyyviqs2e6 and q-5rhicf7jzj keep the old role as asker, so the question store refuses the renamed head's ack and cancel with not-asker (may_close in packages/questions/rust/src/usecase.rs matches the asker's session or head role only). A question-answered successor would also be started under the old, retired name. Today a supervisor or secretary must cancel by hand, and an ack has no route at all.

# Done when

Renaming a head session carries its open questions to the new role (or the store resolves the renamed role as the asker), so the renamed head can ack and cancel them and a question-answered successor starts under the new name; the case is proven in packages/questions/rust/tests/store_usecases.rs.

# Notes

Found from supervisor help event f1465d8879e0c901 (2026-12-04). The rename was done by the secretary together with the discussion directory and branch (recorded in the discussion ds-3in4yb5thk-work-item-record).

2026-12-05, plan 261204-2320 phase 10: nothing was built, because no record maps an old head role to a new one, so there is nothing to resolve through. Checked: `Asker` (`packages/questions/rust/src/record.rs:59-75`) holds `session_id`, `handle`, `roles`, `persona`, `pane` and `machine` fixed at ask time with no predecessor or continuation field; identity session records move roles between sessions (`--take`, `bind_agent_session`, rotation) but never rename a role; `session restore role` re-registers the same name after rotation; and no head-rename verb exists, so the 2026-12-04 rename was simply a new session under a new name. `may_close` (`usecase.rs:163`) therefore cannot match the renamed head, and `successor()` through `StoreAskers` (`apps/fgos/src/wiring/supervision.rs:1459`) names the successor from the old asker role.

The owner options are in `plans/261204-2320-stabilize-land-heads-units/reports/phase-10-renamed-head-closes-its-questions.md`: A, a rename verb writing an alias record that `may_close` and `StoreAskers` resolve through; B, rewriting open questions' asker roles with a re-asker event; C, no mechanism, with the secretary or supervisor cancelling under the old name and the question re-asked. Each of A and B is a new mechanism, which RUL104 (better, not bigger: no new mechanism without the owner's choice) reserves for the owner, so the choice is the owner's. Default if the owner does not choose: C, since renames are rare (one in the record). The owner question was asked through the secretary (mail `499be8ffba6336ef`). Phase 10 made no code or test change, so acceptance criterion 10 of the plan is `debt-ok` and this row stays open.
