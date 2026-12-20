---
contract: plan-v1
title: "Goal chain: strategic themes get a home in a new project-direction component, goals carry an optional strategic theme, rows attach to a goal through the backlog door"
status: draft
priority: P1
blockedBy: []
base: a07bdb62228fd801cbca5d2773b578d62751b7f3
footprint:
  - plans/261220-1727-goal-chain-themes-and-goals/**
  - docs/platform/project-direction/**
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/README.md
  - docs/platform/system-overview/spec.md
  - docs/platform/governance.md
  - docs/platform/component-authority/spec.md
  - packages/convention/contracts/convention.rules.v1.json
  - packages/convention/contracts/convention.golden.v1.json
  - packages/convention/rust/**
  - plans/strategic-themes.md
  - plans/standing-orders.md
  - docs/reading-map.md
  - docs/doc-registry.md
  - docs/doc-registry.json
  - packages/work-item/rust/**
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/work-item/contracts/work-item-refusals.v1.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/strategic_themes.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/tests/backlog_door.rs
  - docs/platform/work-state/spec.md
  - core/skills/fgos-secretary/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/packaging-distribution/**
  - docs/platform/vision.md
  - docs/platform/agent-coordination/history/documentation-migration/source-inventory.md
  - core/instructions/install-setup-doctor-gate.md
  - AGENTS.md
  - .fgos/instructions/effective/rules.json
  - changelog.d/**
source:
  - plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md
  - p-e6l64hhbvn
  - p-o3dux35b5f
  - p-6ghv7ioeae
  - p-rmyasec76q
  - p-28dd950c
keepOpen:
  - p-e6l64hhbvn
  - p-rmyasec76q
created: 2026-12-20
---

# Goal chain: strategic themes, goals and the rows that serve them

Written from the settled discussion `ds-paus4buons` (D1-D11, settled 2026-12-20, round 24). Bound row
`p-e6l64hhbvn`. Every design choice below cites the discussion decision it follows; none is reopened here.

Facts checked on main at `a07bdb6222`:

- The goal event already carries the row's goal: `GoalListSet` in `packages/work-item/rust/src/model/event.rs` has
  `goal: Option<Option<String>>`, and the item view folds it (`model/item.rs`). The door never writes it:
  `apps/fgos/src/wiring/backlog_door.rs` emits `GoalListSet` with `goal: None`, and the `set` route in
  `packages/host-runtime/contracts/command-routes.json` has no `goal` flag. Only `import` from frontmatter sets it.
- `query goal <id>` (`goal_scope` in `packages/work-item/rust/src/query/unblock.rs`) already answers the rows whose
  `goal` is the id plus their `dependsOn` closure; `query goals` (`query/goals.rs`) lists goals by `goalRank` with no
  strategic theme. `pull_order` already orders by the row's `goal` (owning test
  `after_the_goal_less_slot_goals_go_in_owner_order_and_unblockers_lead_inside_a_goal` in
  `packages/supervision/rust/tests/pull_order.rs`) and checks each row's `ceiling`. Neither changes (D7, D8).
- Set-time validation lives in the work-item crate (`check_ceiling` in `model/stage.rs`, codes in
  `model/refusal.rs`, contract `packages/work-item/contracts/work-item-refusals.v1.json`); a new set flag's wiring set
  is the one of commit `abf4c8e76e` (route, manifest, `portfolio.rs` parse, `backlog_host.rs`, `backlog_door.rs`,
  `apps/fgos/tests/backlog_door.rs`), checked by `apps/fgos/tests/backlog_door_schema.rs`.
- No component owns strategic themes, vision or mission: `fgos coding authority locate "strategic themes, vision and
  mission of the project"` returns only weak matches (config, identity, supervision). The owner approved a new core
  component `project-direction` (q-yjcuoi2crm = A, D5).
- `fgos convention path --kind backlog-index` resolves a fixed project file (`plans/backlog.md`) from a data-only
  name-template rule in `packages/convention/contracts/convention.rules.v1.json`; the strategic theme file gets a rule
  of the same shape (D4, hand-off constraint "path from `fgos convention`").
- `plans/standing-orders.md` is read by the keeper (`packages/supervision/rust/src/standing_order_source.rs`, newest
  dated section's numbered steps only); the strategic theme order sits in the 2026-12-04 to 2026-12-07 sections.
- `docs/platform/vision.md` is the platform vision; `docs/platform/packaging-distribution/vision.md` uses the same word
  for one component's direction (row `p-6ghv7ioeae`), referenced from nine files.

Prior art: the old `goalTier` (nested goals with `targets`) was removed by D-ADR0095 / `ds-3in4yb5thk` D5; this plan
keeps goals flat (D3) and reuses the existing goal facts and queries. `git log -S'strategicTheme'` finds nothing: no
earlier strategic theme field existed.

## Outcome

The chain vision -> mission -> strategic theme -> goal -> work item is joined by machine-readable facts. A new core
component `project-direction` owns vision, mission and the ordered strategic themes, whose list sits at the head of one
prose file resolved by `fgos convention`. A goal may name one strategic theme, which must be on that list. Each row
names its goal through `fgos backlog set <row> --goal <id>`. A review report proposes exactly one outcome for every
open row, for the owner to approve batch by batch, and the secretary records the first goal with its 26 rows on the
activated release, so the next work is chosen by goals the owner ranks instead of by age.

## Acceptance criteria

1. [core] `fgos coding authority locate "strategic themes, vision and mission"` returns `project-direction` first;
   `docs/platform/project-direction/spec.md` exists and points goals to `work-item`; `fgos coding authority render
   --check` is clean (phase 01; D5).
2. [core] `fgos convention path --kind strategic-themes --slug x` answers the fgOS strategic theme file; that file
   lists GA, GB, GC, GD, GF, GE in that order at its head with id, rank, status and review date; `plans/standing-orders.md`
   no longer states the strategic theme order and points to the file (phase 01; D2, D4).
3. [core] `fgos backlog set <goal> --strategic-theme <id>` accepts an id on the list, refuses an unknown one with
   `strategic-theme-unknown`, refuses a non-goal item, and a goal with no strategic theme is accepted; `fgos backlog
   query goals` names each goal's strategic theme and lists goals with no strategic theme and active strategic themes
   with no active goal. Owning tests in `packages/work-item/rust/tests`, one wiring proof in
   `apps/fgos/tests/backlog_door.rs` (phase 02; D6).
4. [core] `fgos backlog set <row> --goal <id>` records the row's goal, `--goal ""` clears it, and an id that is not a
   `workType: goal` item is refused; a row with `goal` and `ceiling` is ordered under that goal by the existing owning
   test in `packages/supervision/rust/tests/pull_order.rs` (phase 02; D7, D8).
5. [core] `reports/backlog-review-*.md` in this plan directory covers 100% of open rows, gives each exactly one
   outcome (existing goal, new candidate goal, strategic theme when no goal, or `wontfix`/merge), contains all 26 rows
   of goal 1, and no event was written to the store by the review (phase 03; D9).
6. [core][live-proof: secretary] On an activated release carrying phase 02, goal 1 "vòng đời seat và account ổn
   định" is recorded (Done-when of D10, strategic theme GB), its 26 rows carry `goal` and a `ceiling`, and
   `fgos backlog query goal <id>` lists all 26 (A5; D10).
7. [debt-ok] The word "vision" names only the product and platform vision (`p-6ghv7ioeae`, phase 04); stale row
   `p-7fdjwopmmw` is closed and step 3 of the 2026-12-04 12:20 order is corrected in the owner's words
   (`p-rmyasec76q`, secretary host step); `p-28dd950c` closes with this plan, since several active goals by rank
   already exist (A6).

## Non-goals

- Combining criteria into one value order, and the role of P1-P3 (`ds-sknrxghtdg`; D11).
- The typed edge graph from pkm (`ds-h3mryszto4`); the review only reuses its clusters as input.
- Choosing a machine for an item across its phases (`p-6l2wynngvu`; D11).
- A strategic theme as a `pull_order` key, or a machine check that goal ranks follow the theme order (D6).
- Nested goals, attaching rows automatically by component, or tagging rows by hand outside the review report (D3, D7).
- A strategic theme fact on a row that is not a goal (D9: a row's theme derives from its goal).
- Fixing the rows of goal 1 themselves; that is the goal's work once recorded.
- A new verb or a new store (hand-off constraint, L10).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Component owning vision, mission, strategic themes and their order | declare: component project-direction | approved q-yjcuoi2crm (D5); stack=T0-native, hexagon=kernel, orchestration-ring=none, domain-scope=core; paths: docs/platform/project-direction/, plans/strategic-themes.md; mustNotOwn: goal records and the backlog door (work-item), pull order (supervision) |
| Strategic theme list format (head of the theme file) | declare: contract project-direction-strategic-themes-v1 | model id `project-direction/strategic-themes.v1` (the plan check accepts only `[a-z0-9-]` in a declare id); provider project-direction, consumer work-item; file docs/platform/project-direction/contracts/strategic-themes.v1.json |
| Convention rule resolving the strategic theme file | convention | data rule beside `backlog-index`; survivor: convention.rules.v1 |
| `--strategic-theme` on `fgos backlog set`, `strategic-theme-unknown`, goals grouped by theme | work-item | extends `GoalListSet` and `query goals`; no new verb (L10) |
| `--goal` on `fgos backlog set`, refusal of a non-goal target | work-item | the event field exists; survivor: GoalListSet.goal; retired: nothing |
| Reader of the strategic theme list in the host wiring | work-item | adapter in apps/fgos wiring; passes the known ids to the work-item check, which stays pure |
| Backlog review report (analysis, no code) | work-item | a report in this plan directory; writes no store |
| Rename of the component direction document | packaging-distribution | docs only; survivor: docs/platform/packaging-distribution/roadmap.md; retired: docs/platform/packaging-distribution/vision.md |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 01 | [project-direction component and the strategic theme home](phase-01-project-direction-and-theme-home.md) | - | docs/platform/project-direction/**, packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, docs/platform/component-boundary.md, docs/platform/architecture-map.md, docs/platform/README.md, docs/platform/system-overview/spec.md, docs/platform/governance.md, docs/platform/component-authority/spec.md, packages/convention/contracts/convention.rules.v1.json, packages/convention/contracts/convention.golden.v1.json, packages/convention/rust/**, plans/strategic-themes.md, plans/standing-orders.md, docs/reading-map.md, docs/doc-registry.md, docs/doc-registry.json, changelog.d/261220-1727-strategic-themes-home.md | draft |
| 02 | [Goal and strategic theme through backlog set](phase-02-goal-and-strategic-theme-flags.md) | 01 | packages/work-item/rust/**, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/contracts/work-item-refusals.v1.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/strategic_themes.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/tests/backlog_door.rs, docs/platform/work-state/spec.md, core/skills/fgos-secretary/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, changelog.d/261220-1728-goal-and-strategic-theme-flags.md | draft |
| 03 | [Backlog review: one outcome per open row](phase-03-backlog-review.md) | - | plans/261220-1727-goal-chain-themes-and-goals/reports/backlog-review-261220-1727.md | draft |
| 04 | [The word vision names only the product vision](phase-04-vision-naming.md) | 01 | docs/platform/packaging-distribution/**, docs/platform/vision.md, docs/platform/agent-coordination/history/documentation-migration/source-inventory.md, core/instructions/install-setup-doctor-gate.md, AGENTS.md, .fgos/instructions/effective/rules.json, docs/reading-map.md | draft |
| 05 | [Integration: combined gate](phase-05-integration.md) | 01, 02, 03, 04 | plans/261220-1727-goal-chain-themes-and-goals/reports/integration-261220-1727.md | draft |

Waves come from `fgos resource-check --plan`: 01 and 03 start at once; 02 and 04 follow 01 (02 reads the theme
contract and convention rule 01 adds; 04 shares `docs/reading-map.md` with 01) and run in parallel with each other;
05 closes. Capabilities: 01, 03 and 04 `docs:write`; 02 `code:implement`; 05 `code:test`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land --branch goal-chain-themes-and-goals/plan | lead |
| record goal 1 after the release carrying phase 02 (criterion 6) | fgos backlog add --input <goal 1 json>, then fgos backlog set <goal> --work-type goal --goal-rank <n> --reviewed <date> --active --strategic-theme GB | secretary |
| attach the 26 rows of goal 1 with a ceiling each (criterion 6) | fgos backlog set <row> --goal <goal id> --ceiling <stage> | secretary |
| close stale row p-7fdjwopmmw and correct step 3 of the 2026-12-04 12:20 order (criterion 7) | fgos backlog set p-7fdjwopmmw --status wontfix --reason "delivered by 0cc9002e66", then fgos land --paths plans/standing-orders.md | secretary |

The declare of phase 01 (`fgos coding authority declare ... --approved-by q-yjcuoi2crm`) writes only model files in
the phase worktree and runs inside that phase's unit, not as a head verb.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New component `project-direction` (phase 01) | q-yjcuoi2crm |

### Split

Parallel by file boundary in three waves with one land at the end; no staged release, since the change is additive
(two flags, one optional fact, docs and data) and is undone by reverting the one land commit.

## Owner questions

None open. The one item beyond the rule, the new component, is answered by q-yjcuoi2crm = A. Every other choice is
settled by D1-D11.

## Outstanding questions

None

## Risks and rollback

- Phase 01 edits `plans/standing-orders.md`, which the keeper reads: it removes only strategic theme order text and
  adds the pointer above the first dated section, never a new dated section, so the newest dated steps the keeper
  reads stay the same. Proof point at validating: `standing_order_source` tests and a read of the newest section before
  and after.
- Phase 02 adds two optional fields to an existing event; an old reader ignores them (serde default), and events
  written before keep folding. Proof point: the fold replay test in `packages/work-item/rust/tests/model`.
- The theme file is read at set time: if it is missing or malformed, `--strategic-theme` is refused by name and every
  other flag still works; the door never fails a write that does not name a theme.
- Phase 04 renames a document referenced by an always-loaded instruction; the rendered `AGENTS.md` and effective rules
  are regenerated, never hand-edited.
- Rollback: the plan lands as one merge of its plan branch; revert that commit. The live steps (goal 1, row attach)
  are store events written after release; they are undone by `fgos backlog set <row> --goal ""` and setting the goal
  inactive.
