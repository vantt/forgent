# Phase 02: Goal and strategic theme through backlog set

Rows: p-e6l64hhbvn. Capability: `code:implement`. Decisions: D6, D7, D8.

## Inputs

- `packages/work-item/rust/src/model/event.rs` (`GoalListSet`), `model/item.rs`, `model/view.rs` (fold),
  `model/stage.rs` (`check_ceiling` as the pattern for a set-time check), `model/refusal.rs`, `query/goals.rs`,
  `query/unblock.rs` (`goal_scope`), `render/item.rs`.
- The wiring set of a set flag, from commit `abf4c8e76e`: `packages/host-runtime/contracts/command-routes.json`
  (`backlog.set`), `command-manifest.json` (`backlog.subcommands.set`), `apps/fgos/src/wiring/portfolio.rs` (flag
  parse, `number("goal-rank")`), `backlog_host.rs`, `backlog_door.rs` (event emission near the `GoalListSet` block),
  `apps/fgos/tests/backlog_door.rs`, the schema test `apps/fgos/tests/backlog_door_schema.rs`.
- Contracts: `packages/work-item/contracts/backlog-door.v1.json`, `work-item-refusals.v1.json`.
- Phase 01's theme list contract `docs/platform/project-direction/contracts/strategic-themes.v1.json` and convention
  kind `strategic-themes`.
- `docs/platform/work-state/spec.md` ("Goals and ceiling"), `core/skills/fgos-secretary/SKILL.md` (the goal list row of
  the life-facts table).

## Footprint

`packages/work-item/rust/**`, `packages/work-item/contracts/backlog-door.v1.json`,
`packages/work-item/contracts/work-item-refusals.v1.json`, `packages/host-runtime/contracts/command-routes.json`,
`packages/host-runtime/contracts/command-manifest.json`, `apps/fgos/src/wiring/backlog_door.rs`,
`apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/src/wiring/strategic_themes.rs`,
`apps/fgos/src/wiring/mod.rs`, `apps/fgos/tests/backlog_door.rs`, `docs/platform/work-state/spec.md`,
`core/skills/fgos-secretary/SKILL.md`, `.agents/skills/**`, `plugins/fgOS/skills/**` (regenerated),
`changelog.d/261220-1728-goal-and-strategic-theme-flags.md`.

## Steps

1. Work-item model: add `strategic_theme: Option<Option<String>>` (`strategicTheme`, serde default, nullable) to
   `GoalListSet` and `strategic_theme: Option<String>` to the item; fold both like `goal_rank`. Render the field in
   the goal item's frontmatter and keep the render round trip.
2. Work-item checks (pure, beside `check_ceiling`): `check_goal_target(view, id)` refuses an id that is not an item of
   `workType: goal` with a new code `not-a-goal` (carries `id`); `check_strategic_theme(id, known_ids)` refuses an id
   not in the list with `strategic-theme-unknown` (carries `strategicTheme`); setting a strategic theme on an item
   that is not a goal is refused `not-a-goal`. Register both codes in `refusal.rs` and `work-item-refusals.v1.json`.
3. `query goals`: each goal row gains `strategicTheme`; the answer adds `withoutStrategicTheme` (goal ids) and
   `strategicThemesWithoutGoal` (active theme ids with no active goal). The query takes the active theme ids as input;
   the crate reads no file.
4. Host wiring: parse `--goal <id>` (an empty value clears) and `--strategic-theme <id>` in `portfolio.rs`, carry
   them through `backlog_host.rs`, and emit them in the one `GoalListSet` event in `backlog_door.rs` after the checks.
   Add `apps/fgos/src/wiring/strategic_themes.rs`: resolve the theme file through the convention door (kind
   `strategic-themes`), parse its frontmatter list per the contract, and hand the ids to the check and to `query goals`.
   A missing or malformed file refuses only a write that names a strategic theme, and `query goals` then reports no
   theme groups with a warning.
5. Add both flags to the route, the manifest and `backlog-door.v1.json` (descriptions and refusals) so the schema test
   passes.
6. Tests, one owning proof each, in the files that own the module: the checks and the fold in
   `packages/work-item/rust/tests/model`; the goal grouping in `packages/work-item/rust/tests/query/goals.rs`; one
   wiring proof in `apps/fgos/tests/backlog_door.rs` (set `--goal` then `query goal` lists the row; set
   `--strategic-theme` with a temp theme file accepts a known id and refuses an unknown one). The ordering of a row
   with `goal` and `ceiling` stays owned by the existing `pull_order` test; do not add a second one.
7. Docs: in `docs/platform/work-state/spec.md` "Goals and ceiling", state the row's `goal` fact and its flag, the
   optional `strategic-theme` fact of a goal and its check, and the two groups of `query goals`; point to
   `docs/platform/project-direction/spec.md` for the theme list. In `core/skills/fgos-secretary/SKILL.md`, extend the
   goal list row with `--strategic-theme` and add the row attach (`fgos backlog set <row> --goal <id> --ceiling
   <stage>`, after the owner approves the list). Run `npm run build:skills`.
8. Write `changelog.d/261220-1728-goal-and-strategic-theme-flags.md`.

## Verify

`cargo test -p fgos-work-item` (the work-item crate's package name), `cargo test -p fgos --test backlog_door --test
backlog_door_schema`, `cargo test -p fgos-supervision --test pull_order`, and `fgos coding test run --base <branch
point>` green. Run impact analysis on `GoalListSet` and `goals` before editing, per the impact-analysis gate.

## Rollback

Revert the phase commit. Events written with the new fields by a test fixture never reach a real store.
