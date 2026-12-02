---
contract: plan-v1
title: "Component authority, later part: decision kinds retired and the layerings rendered into the architecture prose"
description: "Phases 10 and 8 of plan 261127-1247, moved out unchanged on 2026-12-01 because the order of all work (D4 of ds-mqxkeqf44j) runs them after lane 2A: the model stops carrying decision kinds (CAS-D25), and architecture-map renders the four layerings with the prose corrected (CAS-D8, CAS-D26)."
status: running
priority: P3
blockedBy: []
base: bdaf1da4da64ec885cf927b39993a4cc2992cf06
source:
  - plans/261127-1247-component-authority-layerings/plan.md
  - plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - p-adv35azsca
created: 2026-12-01
footprint:
  - plans/261201-1206-component-authority-decision-kinds-and-rendered-prose/**
  - packages/component-authority/model/**
  - packages/component-authority/contracts/model.v1.json
  - packages/component-authority/rust/src/**
  - packages/component-authority/rust/tests/**
  - apps/fgos/src/wiring/authority.rs
  - apps/fgos/tests/authority.rs
  - src/report/decision-index.mjs
  - test/report/decision-index.test.mjs
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - test/architecture.test.mjs
  - core/instructions/design-principles.md
  - core/instructions/ready-plan-runs-unattended.md
  - core/skills/_shared/plan-contract.md
  - core/skills/fgos-shaping/SKILL.md
  - domains/coding/skills/fgos-coding-implement/SKILL.md
  - docs/decisions/index.md
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/README.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/workflow/spec.md
  - docs/platform/vision.md
  - docs/reading-map.md
  - src/cli/command-registry.mjs
  - docs/platform/component-authority/spec.md
lead: head:lead-forgent-261201-1206-compon-c3d1e
host: fg-server2-jdp2bv
---

# Component authority, later part: decision kinds retired and the layerings rendered into the architecture prose

Phases 10 and 8 of `261127-1247-component-authority-layerings`, moved here unchanged on 2026-12-01, with their
acceptance criteria (there 6, 15, 16). The order of all work (discussion `ds-mqxkeqf44j` D4, step 5) puts "decision
kinds retired" and the architecture docs rewrite after the tiers. Lane 2A runs only phases 1-7 and the "every item
names its component" addition. **Re-read 2026-12-02, after `261127-1247` closed** (its closing report `reports/closing.md`, integrated tree
`10721a9372`). The phases still match the model 1247 left: `decision-kinds.yaml` still holds the 9 rows, both
`enduser-docs-*` rows and `learning-docs-registry` exist, `DecisionKind` is still in `model.rs`, `declare.rs`,
`locate.rs`, `render.rs` and `lib.rs`, `--kind decision-kind` is still in the wiring, `plan-contract-check.mjs` still
lists `decision-kind` in `DECLARE_KINDS` and reads `decisionKinds`, and `architecture-map.md` §3 is still the hand
text (1247 rendered only the component and contract registries). What changed: the crate is `fgos-component-authority`
(the verify commands said `component-authority`); line numbers moved (refreshed in the phase files); and the land now
regenerates `AGENTS.md`, `.fgos/instructions/effective/rules.json`, `.agents/skills/`, `.claude/skills/` and
`plugins/fgOS/skills/` itself (`.fgos/config.yaml` `land.regenerate`), so no phase owns those files. `blockedBy` is
cleared because 1247 is `done`.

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
   `learning-docs-registry`. Checked by `cargo test -p fgos-component-authority`,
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
| 10 | [Decision kinds retired, four owners](phase-10-decision-kinds-retired.md) | - | packages/component-authority/model/**, packages/component-authority/contracts/model.v1.json, packages/component-authority/rust/src/**, packages/component-authority/rust/tests/**, apps/fgos/src/wiring/authority.rs, apps/fgos/tests/authority.rs, src/report/decision-index.mjs, test/report/decision-index.test.mjs, scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, test/architecture.test.mjs, core/instructions/design-principles.md, core/instructions/ready-plan-runs-unattended.md, core/skills/_shared/plan-contract.md, core/skills/fgos-shaping/SKILL.md, domains/coding/skills/fgos-coding-implement/SKILL.md, docs/decisions/index.md, docs/platform/governance.md, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/README.md, docs/platform/system-overview/spec.md, docs/platform/observe/spec.md, docs/platform/workflow/spec.md, `src/cli/command-registry.mjs`, `docs/platform/component-authority/spec.md` | 1 | parked |
| 8 | [Rendered definitions and prose](phase-08-rendered-definitions-and-prose.md) | 10 | packages/component-authority/rust/src/render.rs, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/vision.md, docs/reading-map.md | 2 | draft |
| 12 | [Integrate](phase-12-integrate.md) | 10, 8 | plans/261201-1206-component-authority-decision-kinds-and-rendered-prose/reports/** | 3 | draft |

Serial: phase 8 renders from the model phase 10 changes, and both write `render.rs` and the rendered docs, so 8
runs in the wave after 10. Rendered blocks are regenerated with `fgos authority render`, never hand-edited. The land
rebuilds the generated projections (`AGENTS.md`, `rules.json`, `.agents/skills/`, `.claude/skills/`,
`plugins/fgOS/skills/`) through `land.regenerate`, so no phase owns them. Capabilities: phases 10 and 8 `code:implement`, phase 12 `code:test`.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261201-1206-component-authority-decision-kinds-and-rendered-prose`
and `fgos resource-check --plan plans/261201-1206-component-authority-decision-kinds-and-rendered-prose`.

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

Serial phases in one release: 10 changes the model and its readers, 8 renders the prose from it. Each is one branch,
reversible by reverting its merge; neither writes state outside the repository. An old scope id keeps resolving
through component aliases, so a reader that still names a decision kind finds its successor.

## Owner questions

None.

## Risks and rollback

- **The phases went stale while they waited.** Re-read on 2026-12-02 against main `a5070c19aa` (see above); line
  numbers in the phase files are hints, and the lead greps the symbol.
- **An old scope id stops resolving.** Phase 10 moves every kind id and alias onto its owner component's `aliases`
  and checks it by diffing the scope column of `docs/decisions/index.md` before and after.
- **Rollback.** Each phase is one branch; revert its merge commit.
