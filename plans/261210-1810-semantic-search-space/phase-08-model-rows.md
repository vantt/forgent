# Phase 8: Component model rows for semantic-search

Decisions honored: SS-D3, SS-D7; principle 7 (one authority).

Runs in wave 1 beside phases 1, 2 and 9. Split out of phase 2 on 2026-12-15 so the crate phase stays one leader's
work. q-ptc7phxteh is recorded as answered, so the declare may run.

## Inputs

- `packages/component-authority/model/components.yaml`: row `yaml-document` (a T0-native kernel row, the shape to
  copy) and row `document-identity` (lines 1231-1252: aliases `doc index`, `docLocate`, `pkm adapter`; owns the pkm
  adapter and `third-party/pkm`, the `fgos doc index` sub-verbs, the index worker process, `.fgos/runtime/doc-locate/`
  and the `docLocate` config namespace). Check the agent-context-engine row for the same kind of claim.
- `packages/component-authority/rust/src/render.rs` lines 893-899: a declare re-renders seven view files in the same
  call. They are generated; never edit them by hand.
- `fgos authority declare --help` (kinds `component`, `door`, `contract`; `--update` for an existing component row).

## Footprint

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/contracts.yaml`,
`packages/component-authority/model/doors/**` (not `layers.yaml`: phase 2 writes it in the same wave),
`docs/platform/architecture-map.md`, `docs/platform/component-boundary.md`,
`docs/platform/system-overview/spec.md`, `docs/platform/README.md`, `docs/platform/governance.md`,
`docs/platform/observe/spec.md`, `docs/platform/workflow/spec.md` (the seven rendered views),
`plans/261210-1810-semantic-search-space/reports/model-rows/**`.

## Steps

1. Write the row files under `reports/model-rows/`: component `semantic-search` (stack T0-native, hexagon kernel,
   ring none, paths `packages/semantic-search/`; owns pkm linking, index databases under
   `.fgos/runtime/search-spaces/`, space declarations, index lifecycle, the model check and fetch, pkm's licence
   copies; mustNotOwn: what a consumer's door ranks or filters, process spawning), contract
   `semantic-search-spaces`, door `search-space-lifecycle`, and the update of `document-identity` that removes every
   alias and `owns` entry listed in Inputs and names `semantic-search` as its search door. Add an update for the
   agent-context-engine row if it claims pkm.
2. The rows describe the tree as it is when the plan lands (one land, phase 6). Ask the supervisor to run the four
   declares of the plan's Host steps in this phase's worktree, in the order component, contract, door, update.
3. Run `fgos authority render --check` and `fgos authority check --diff <branch point>` and record both outputs.

## Verify

Pass: the four declares wrote their rows, `render --check` reports no drift, `fgos authority locate "pkm"` names
`semantic-search` and not `document-identity` as the owner of the pkm link, and the diff holds only the model files
and the seven views.

## Rollback

Drop this branch from the integration branch; the model is files, so the rows leave with it.
