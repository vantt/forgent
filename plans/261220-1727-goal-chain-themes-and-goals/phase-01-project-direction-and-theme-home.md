# Phase 01: project-direction component and the strategic theme home

Rows: p-o3dux35b5f (theme home), p-e6l64hhbvn (part). Capability: `docs:write`. Decisions: D1, D2, D4, D5.

## Inputs

- `plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md` §3 points 3, 7, 15, 17 and §4 D1, D2,
  D4, D5 (the owner's words for each theme are in `plans/standing-orders.md`, sections 2026-12-04 to 2026-12-07).
- The model row shape: `packages/component-authority/model/components.yaml` (rows `platform-foundations`,
  `work-item`), `contracts.yaml`; `fgos coding authority declare --help`.
- Convention rule shape: the `backlog-index` rule in `packages/convention/contracts/convention.rules.v1.json` and its
  golden cases in `convention.golden.v1.json`; prior art commit `1a9c612829`.
- `packages/supervision/rust/src/standing_order_source.rs` (what the keeper reads in `plans/standing-orders.md`).
- Mission: `core/instructions/mission-boundary.md`, D-ADR0035 in `docs/platform/platform-foundations.md`. Vision:
  `README.md`, `docs/platform/vision.md`.
- The documentation write door (`fgos doc locate`, admission) per the `documentation-door` rule.

## Footprint

`docs/platform/project-direction/**`, `packages/component-authority/model/components.yaml`,
`packages/component-authority/model/contracts.yaml`, the render targets of `fgos coding authority render`
(`docs/platform/component-boundary.md`, `docs/platform/architecture-map.md`, `docs/platform/README.md`,
`docs/platform/system-overview/spec.md`, `docs/platform/governance.md`, `docs/platform/component-authority/spec.md`),
`packages/convention/contracts/convention.rules.v1.json`, `packages/convention/contracts/convention.golden.v1.json`,
`packages/convention/rust/**` (only if the rule needs code), `plans/strategic-themes.md`, `plans/standing-orders.md`,
`docs/reading-map.md`, `docs/doc-registry.md`, `docs/doc-registry.json`, `changelog.d/261220-1727-strategic-themes-home.md`.

## Steps

1. Add a convention rule `strategic-themes` (kind `strategic-themes`, shape `name-template`, template
   `strategic-themes.md`, root `plans/`, singleton, posture `warn`) beside `backlog-index`, with a golden case. Confirm
   `fgos convention path --kind strategic-themes --slug x` through `npm run fgos:dev --` answers
   `plans/strategic-themes.md`. If the convention crate needs a code change for the new kind, make it with its test.
2. Write `docs/platform/project-direction/contracts/strategic-themes.v1.json`: a JSON schema of the theme list that
   heads the theme file as YAML frontmatter, `strategicThemes: [{id, rank, status: active|paused|retired, review:
   YYYY-MM-DD, title}]`, ids unique, ranks a dense order.
3. Write `plans/strategic-themes.md`: the frontmatter list GA (rank 1) thông + nhanh, GB ổn định, GC tự chủ, GD ranh
   giới component, GF phục vụ project khác, GE đa nền tảng (D2), all `active`, review date one quarter out; then one
   prose section per theme with the owner's words, the date and the source order. No operational order goes in this
   file. Who writes: whichever session the owner is speaking to, only the owner's words, with date and source (D4).
4. In `plans/standing-orders.md`, replace each sentence that states the strategic theme order with a short pointer to
   `plans/strategic-themes.md`, and add one pointer line in the preamble above the first dated section. Add no dated
   section. Check that `newest_steps` answers the same stamp and steps before and after (run the
   `standing_order_source` tests and read the newest section).
5. Write `docs/platform/project-direction/spec.md` (and its area README if the doc checks require one): vision (the
   positioning line and `docs/platform/vision.md`), mission (points to D-ADR0035 and `mission-boundary.md`, no copy),
   strategic themes (shape, order, status, review, who writes, where the content lives per project via `fgos
   convention`), and one sentence that goals belong wholly to `work-item` (`docs/platform/work-state/spec.md`). It
   defines no goal semantics (D5). Admit it through the documentation write door.
6. Declare the component and its contract inside this worktree:
   `fgos coding authority declare --kind component --row <row.json> --approved-by q-yjcuoi2crm` with the row of the
   plan's Authority map, then `fgos coding authority declare --kind contract --row <contract.json>` for
   `project-direction/strategic-themes.v1` (provider `project-direction`, consumer `work-item`). Run
   `fgos coding authority render` and keep the regenerated blocks.
7. Add the area to `docs/reading-map.md`; regenerate the doc registry with the repo's command if the doc checks name it.
8. Write `changelog.d/261220-1727-strategic-themes-home.md`.

## Verify

- `fgos coding authority locate "strategic themes, vision and mission"` returns `project-direction` first;
  `fgos coding authority render --check` is clean; `fgos coding authority check --diff <branch point>` reports no new
  violation.
- `cargo test -p fgos-convention` (or the convention crate's package name) and the `standing_order_source` tests pass.
- `fgos coding test run --base <branch point>` green.

## Rollback

Revert the phase commit.
