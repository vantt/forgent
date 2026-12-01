---
contract: plan-v1
title: "Component authority, later part: decision kinds retired and the layerings rendered into the architecture prose"
description: "Phases 10 and 8 of plan 261127-1247, moved out unchanged on 2026-12-01 because the order of all work (D4 of ds-mqxkeqf44j) runs them after lane 2A: the model stops carrying decision kinds (CAS-D25), and architecture-map renders the four layerings with the prose corrected (CAS-D8, CAS-D26)."
status: draft
priority: P3
blockedBy:
  - 261127-1247-component-authority-layerings
source:
  - plans/261127-1247-component-authority-layerings/plan.md
  - plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - p-adv35azsca
created: 2026-12-01
---

# Component authority, later part: decision kinds retired and the layerings rendered into the architecture prose

Phases 10 and 8 of `261127-1247-component-authority-layerings`, moved here unchanged on 2026-12-01, with their
acceptance criteria (there 6, 15, 16). The order of all work (discussion `ds-mqxkeqf44j` D4, step 5) puts "decision
kinds retired" and the architecture docs rewrite after the tiers. Lane 2A runs only phases 1-7 and the "every item
names its component" addition. This plan stays `draft` until its turn in that order. Its phases were written to run
after 1247's phase 2. When it is taken up, a planner re-reads them against the model as 1247 left it, writes the
footprint, base and Unattended run section, and only then sets it `ready`.

## Outcome

The model has no decision kinds. Each live component row is a decision scope whose narrative home is its `spec` or
its `decisions` field. The governance holder table, `fgos decision-index` and the plan contract check read scopes
from component rows, and design principle 7 says "each component does one job" (CAS-D25). `architecture-map.md`
renders the four layerings from `layers.yaml` in the CAS-D26 (2) layout, and the prose that used the old words uses
the new vocabulary (CAS-D8, CAS-D26 (2)(4)).

## Acceptance criteria

1. [core] `docs/platform/component-boundary.md` §4 (module = packaging unit, CAS-D1),
   `docs/platform/architecture-map.md` §3 (layering definitions rendered from the model) and
   `docs/platform/vision.md` §6 Known gaps use the new vocabulary; the Work/Domain order gap is closed;
   `fgos authority render --check` reports no drift. (was 6)
2. [core] `decision-kinds.yaml`, the `DecisionKind` type and `--kind decision-kind` are gone; every live row has a
   narrative home (`decisions`, default its `spec`); the governance holder table and `fgos decision-index` read
   scopes from component rows, and an old scope id (`architecture-map`, the nine kind ids and their aliases) resolves
   to its successor; design principle 7 reads "Each component does one job, and no second component does a similar
   job"; no `enduser-docs-authoring` or `enduser-docs-index` row, and `fgos authority locate` of either returns
   `learning-docs-registry`. Checked by `cargo test -p component-authority`,
   `node --test test/report/decision-index.test.mjs test/scripts/plan-contract-check.test.mjs` and the `rg` of phase
   10. (was 15)
3. [core] `architecture-map.md` carries one rendered section per layering from `layers.yaml` in the CAS-D26 (2)
   layout (heading = the question, meaning paragraph, Mermaid diagram from the value order, values with meaning and
   two or three representative components, a "distinct from" line, rules as sentences) between markers that
   `fgos authority render --check` guards; a render unit test proves it. (was 16; the `summary` part stays in 1247)
4. [core] `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
   <integration worktree>`).

## Non-goals

- Everything lane 2A delivers in `261127-1247` (layerings as data, rule kinds, row cleanup, summaries, item areas).
- The rest of CAS-D26 (backlog row p-xtgvunuvxy).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Rendered view `architecture-map-layerings` | component-authority | New view in `render.rs` `view_definitions`, same marker contract. |
| Component field `decisions` (narrative home) | component-authority | survivor: component rows as decision scopes; retired: `decision-kinds.yaml`, `DecisionKind`, `--kind decision-kind`, the `decisionKinds` reads in `src/report/decision-index.mjs` and `scripts/plan-contract-check.mjs` (CAS-D25). |
| Principle 7 wording | agent-context-engine | Rules belong to ACE (CAS-D25 (2)); edits the existing unit `core/instructions/design-principles.md`; rendered copies regenerate. |
| Rows merged into survivors | component-authority | survivor: learning-docs-registry; retired: rows `enduser-docs-authoring`, `enduser-docs-index` (CAS-D25). |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 10 | [Decision kinds retired, four owners](phase-10-decision-kinds-retired.md) | - | packages/component-authority/model/, packages/component-authority/contracts/model.v1.json, packages/component-authority/rust/src/, packages/component-authority/rust/tests/, apps/fgos/src/wiring/authority.rs, apps/fgos/tests/authority.rs, src/report/decision-index.mjs, test/report/decision-index.test.mjs, scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, test/architecture.test.mjs, core/instructions/design-principles.md, core/instructions/ready-plan-runs-unattended.md, core/skills/_shared/plan-contract.md, core/skills/fgos-shaping/SKILL.md, domains/coding/skills/fgos-coding-implement/SKILL.md, AGENTS.md, .fgos/instructions/effective/rules.json, .agents/skills/, plugins/fgOS/skills/, docs/decisions/index.md, docs/platform/component-boundary.md, docs/platform/architecture-map.md, docs/platform/README.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, docs/platform/observe/spec.md, docs/platform/workflow/spec.md | 1 | draft |
| 8 | [Rendered definitions and prose](phase-08-rendered-definitions-and-prose.md) | 10 | packages/component-authority/rust/src/render.rs, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/vision.md, docs/reading-map.md | 2 | draft |
| 12 | [Integrate](phase-12-integrate.md) | 10, 8 | plans/261201-1206-component-authority-decision-kinds-and-rendered-prose/reports/** | 3 | draft |

Serial: both phases write `architecture-map.md` and `component-boundary.md`. The phase files still say they run after
`261127-1247`'s phase 2; the re-read when this plan is taken up adjusts their inputs to the model 1247 left.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Serial phases in one release; written again when the plan is taken up.

## Owner questions

None.

## Risks and rollback

- **The phases go stale while they wait.** They were written against the model of 2026-11-28. The re-read before
  `ready` is required, not optional.
- **Rollback.** Each phase is one branch; revert its merge commit.
