---
id: p-rdl2guk75f
title: "Pay down existing component-authority debt: 19 unchecked files and 588 layering violations under fgos authority check --all"
status: proposed
priority: P2
area: component-authority
created: 2026-12-10
createdBy: supervisor:fgos-d6e3@fg-server2
---

# Why

fgos authority check --all reports 19 unchecked files (18 in apps/fgos-gateway/web/ plus packages/distribution/rust/src/launcher.sh) and 588 layering violations (424 hexagon/port-wiring, 156 hexagon/order-downward, 8 orchestration-ring/order-downward) with 159 exceptions. Plan 261209-1119-component-authority-every-stage only stops the count rising; nothing reduces it. Found by the independent periodic review on 2026-12-10.

# Done when

Every file under the model is checked, and the violation count has a recorded owner per class with a falling trend, or each remaining violation is a named exception.

# Notes
Re-measured 2026-12-14 on main 01b11ee0af: unchanged, 588 violations (424 hexagon/port-wiring, 156 hexagon/order-downward, 8 orchestration-ring/order-downward), 19 unchecked files, 159 exceptions. The count does not rise, and nothing has lowered it yet.

Supervision queue event d75bc714bfb0d382 (2026-12-10).
