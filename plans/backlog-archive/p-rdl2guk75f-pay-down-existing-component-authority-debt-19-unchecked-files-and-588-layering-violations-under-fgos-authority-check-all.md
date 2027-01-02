---
id: p-rdl2guk75f
title: "Pay down existing component-authority debt: 19 unchecked files and 588 layering violations under fgos authority check --all"
status: wontfix
statusC: dropped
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

Owner 2026-12-14 (answer A): the violations in old Node code under src/ (about 268 after a hexagon rule decision, 406 today) are owned by plan 261124-1026-harden-next-round; they fall as Node modules retire, and nobody refactors Node that is due to be deleted (RUL104 (better, not bigger)).
Breakdown 2026-12-14 (read-only triage): infra to kernel 252 (counted under both rules; an open owner question may allow it), use-case to infra 222 (port-wiring), infra to domain 56, kernel to infra 45, ring 8, other 5; 406 Node, 182 Rust. Order to make the count fall: (1) the infra-to-kernel rule decision, (2) model value fixes such as agent-confinement ring none to dispatcher (about 4), (3) Node to plan 261124-1026, (4) a plan for the about 68 Rust ones (mostly event-store and identity files labelled kernel that do I/O). The 19 unchecked files (18 under apps/fgos-gateway/web/, plus packages/distribution/rust/src/launcher.sh) import nothing outside themselves and take a coverage.ignore entry with a reason in layers.yaml.
Re-measured 2026-12-14 on main 01b11ee0af: unchanged, 588 violations (424 hexagon/port-wiring, 156 hexagon/order-downward, 8 orchestration-ring/order-downward), 19 unchecked files, 159 exceptions. The count does not rise, and nothing has lowered it yet.

Supervision queue event d75bc714bfb0d382 (2026-12-10).
