# Phase 4: Record contracts v2

Status: ready. Capability: code:implement. Decisions: D9-D20, D24, D27, D28, D35; A5, A6, A8; D2 of ds-aj3jnoasai.

## Inputs
- `plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md` §6 (the record, write door, status design 3.1-3.9) and D27.
- `packages/portfolio/contracts/*.v1.json`; `packages/component-authority/model/contracts.yaml` rows `portfolio/*`.
- The question store's contracts (`packages/questions/contracts/`) as the shape to follow for event payloads and refusals.

## Footprint
- `packages/work-item/contracts/**`, `packages/portfolio/**` (removed), `packages/component-authority/model/contracts.yaml`,
  `packages/component-authority/model/components.yaml` (the `paths` entry only, see "Carried from wave 1")

## Carried from wave 1 (lead decisions, 2026-12-09)
- Phase 3 already created `packages/work-item/contracts/work-item-vocabulary.v2.json` holding only `rootStages`;
  `src/workflow/definition.mjs` reads it at load and `package.json` `files` ships it. Step 1 extends that file; it
  keeps `rootStages` and its shape.
- Register that vocabulary (and every new contract of this phase) in `contracts.yaml`, provider `work-item`.
- Phase 1 left `packages/work-item/` out of the `work-item` row's `paths` because the directory did not exist and
  the doc check refuses a dead backticked path; add it here, then run `fgos authority render` so the rendered views
  carry it.

## Steps
1. Extend `work-item-vocabulary.v2.json`: layer-a statuses with their one category, the root stage list (present), item levels (A5), the transition table of §6 3.9 as data (from, to, condition: holder-only, reason-required, person-only, after-last-stage).
2. Write `backlog-item.schema.v2.json`: authored fields (title, Why, Done when, Notes) versus rendered fields (status, stage, `workType`, links, goal, `ceiling`, priority) marked store-owned and never hand-written except through the reverse load.
3. Write `work-item-events.v1.json`: one event kind per fact family (created, status set, stage/step set, layer-c set, link added/removed, goal list set, ceiling set, imported), each carrying writer identity, base version, idempotency key.
4. Write `work-item-refusals.v1.json`: reason codes (`stale-base-version`, `replayed-key`, `transition-not-allowed`, `unknown-item`, `unknown-layer-c`, `stage-not-derivable`, `cycle`, `hand-written-stage`, `both-sides-changed`).
5. Move `discussion.schema.v1.json` unchanged to the new folder; delete `packages/portfolio/` (no runtime reader, checked by `rg` on 2026-12-05).
6. (D2) Artifact facts: add to the vocabulary the plan statuses (`draft`, `ready`, `running`, `done`, `withdrawn`), the phase-row statuses (the same plus `parked` with reason and lifter) and the discussion statuses, each addressed as `plan:<dir>`, `plan:<dir>#phase-<id>` or `discussion:<ds-id>`; add event kinds `artifact status set`, `artifact claim set` (`lead`/`planner`, `host`, `base`) and `artifact claim released`; add refusals `held-other-machine`, `held-claimed`, `claim-not-held`. Add to the item schema the rendered plan and discussion frontmatter fields as store-owned.
7. Repoint the `portfolio/*` rows in `contracts.yaml` to `work-item/*` paths, provider `work-item`.

## Verify
Every new JSON file parses and validates against draft 2020-12 (`node -e` with the repo's schema validator); `node --test test/architecture.test.mjs` passes; `rg -n "packages/portfolio"` outside `plans/` finds nothing.

## Rollback
`git revert` the phase commit.
