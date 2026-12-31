---
id: p-txsawippcp
title: The fast lane takes a bug whose cause nobody has proven, past the investigate step
status: proposed
area: supervision
workType: task
created: 2026-12-31
createdBy: shaper:fgos-m2lu@fg-server
---

# Why

The coding route table sends a bug at item:init to coding/investigate, because a bug is planned only once its cause is proven. `fgos supervisor fast-lane <row>` renders a plan straight from the row: no check of the work type or of a proven cause was found in packages/supervision/rust/src/fast_lane.rs or in the door's refusals (supervision spec, Fast lane), and the secretary's route table does not mention bugs. So a bug can skip investigation and get a fix for its symptom. Found while answering the owner about p-d7sfq3qsvm; read from code and docs, not run.

# Done when

The fast-lane door refuses a row of work type bug that has no proven cause, with a refusal that names the investigate step; the same row is accepted once a settled discussion with a rooted cause names it as source; a row of another work type is unchanged; the secretary and supervisor instructions say the same. Tests cover the three cases.

# Notes

Owner agreed on 2026-12-31 to open this row, to be discussed later. Cost to weigh: an obvious bug then takes one more machine pass. Open point for the design: ask the Workflow router, which the door already uses for the lead's persona, rather than add a second rule in the door.
