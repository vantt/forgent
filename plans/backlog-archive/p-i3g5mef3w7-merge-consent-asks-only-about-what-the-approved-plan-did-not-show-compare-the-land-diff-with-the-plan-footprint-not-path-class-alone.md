---
id: p-i3g5mef3w7
title: "Merge consent asks only about what the approved plan did not show: compare the land diff with the plan footprint, not path class alone"
status: done
statusC: done
priority: P1
area: human-gate
workType: task
dependsOn:
  - p-pdnsgsjkl7
parent: p-nbgjswut6j
created: 2026-12-18
createdBy: agent:claude-c4po@fg-server
---

# Why

fgos land asks merge consent at the start of every attempt (docs/platform/human-gate/spec.md sections 5 and 8). Decide for a merge looks at the real diff alone and asks when any path is in a high riskPaths class. Measured 2026-12-18: 20 of the last 80 non-merge commits are high (25 percent). The 28 triggering files cluster in packages/execution (8), packages/*/contracts (12 across packages), packages/git, core/config-schema and .github/workflows. A ready plan already runs unattended and its footprint was approved before ready, so a diff inside that footprint asks the owner again about what was approved. The Iron Law adds a second refusal on the same iron-law class (packages/execution, apps/fgos/src/main.rs), cleared only by --acknowledge-iron-law.

# Done when

A land whose diff lies inside the footprint of the plan it carries, with no path outside it, no deleted tracked file and no outside-reach, is granted by policy (human-gate.auto) and asks nothing; a path outside the footprint, or a class the plan did not name, still asks. Land gains no step and no command runner. The share of lands that ask is measured again on the next 80 commits and recorded. The Iron Law refusal is read on the same pass and either folded into the same decision or kept with a stated reason.

# Notes

Touches the trust boundary of the grant (a new way for a grant to be issued): needs an owner decision before ready (Beyond the rule). Option B, lowering contracts or execution from high to medium in .fgos/config.yaml riskPaths, is a config-only stop-gap that weakens protection for those paths and is not the plan. Footprint overlap: packages/human-gate and apps/fgos/src/wiring/human_gate.rs against plans 261217-2113 and the p-qshb4uhujq plan. Keep the plan draft.
