---
id: p-siwamt2owf
title: A head renamed mid-flight cannot ack or cancel the owner questions it asked under its old role
status: proposed
priority: P2
area: supervision
created: 2026-12-04
createdBy: supervisor:fgos-tthy@fg-server2
---

# Why

On 2026-12-04 the shaper of ds-3in4yb5thk was renamed from head:shaper-backlog-to-ready-pipeline to head:shaper-work-item-record. Its open questions q-6gwdfa3xdi, q-eyyviqs2e6 and q-5rhicf7jzj keep the old role as asker, so the question store refuses the renamed head's ack and cancel with not-asker (may_close in packages/questions/rust/src/usecase.rs matches the asker's session or head role only). A question-answered successor would also be started under the old, retired name. Today a supervisor or secretary must cancel by hand, and an ack has no route at all.

# Done when

Renaming a head session carries its open questions to the new role (or the store resolves the renamed role as the asker), so the renamed head can ack and cancel them and a question-answered successor starts under the new name; the case is proven in packages/questions/rust/tests/store_usecases.rs.

# Notes

Found from supervisor help event f1465d8879e0c901 (2026-12-04). The rename was done by the secretary together with the discussion directory and branch (recorded in the discussion ds-3in4yb5thk-work-item-record).
