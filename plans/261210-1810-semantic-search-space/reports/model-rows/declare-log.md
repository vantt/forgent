# Phase 8: declare log (2026-12-15, Asia/Saigon)

## How it was run

- Binary: plain `fgos` (the activated release, digest `sha256:f865fa3f…`), cwd = the integration worktree.
- Where it writes: the release prints `using project /home/vantt/projects/forgent` (the question store is read
  there), but every answer carries `root` = the worktree. `source_tree` in `apps/fgos/src/wiring/authority.rs` picks
  the caller's linked worktree, and `authority.modelDir` is `packages/component-authority/model` (not under `.fgos/`),
  so `authority_model_dir::model_dir` joins it to the worktree. Model files and views were written in the worktree
  only. Checked first with the read-only `fgos authority render --check --json` (`root` = worktree).
- The declares waited until `packages/semantic-search/rust/src/`, `packages/semantic-search/spaces.v1.json` (phase 2)
  and `docs/platform/semantic-search/spec.md` (phase 9) existed: declare refuses a row naming a missing path
  (`path-missing: paths "packages/semantic-search/" does not exist in the project`, seen on a probe run that wrote
  nothing).

## Declares, in order (all exit 0, no warnings)

| # | argv | wrote | views re-rendered |
|---|---|---|---|
| 1 | `fgos authority declare --kind component --row …/semantic-search.json --approved-by q-ptc7phxteh` | `components.yaml` (row `semantic-search`) | component-boundary, readme-owner-table, governance-holder-table, system-overview-area-map, system-overview-shared-entities, architecture-map-components |
| 2 | `fgos authority declare --kind contract --row …/semantic-search-spaces.json` | `contracts.yaml` (row `semantic-search-spaces`) | architecture-map-contracts |
| 3 | `fgos authority declare --kind door --row …/search-space-lifecycle.json` | `doors/search-space-lifecycle.yaml` | component-boundary |
| 4 | `fgos authority declare --kind component --update --row …/document-identity-update.json` | `components.yaml` (row `document-identity`) | component-boundary, governance-holder-table, system-overview-shared-entities, architecture-map-components |

Order question from the validation log: the planned order component, contract, door, update held. Declare has no
check on overlapping `owns` text; the only cross-row name check is canonical names and aliases (`name-taken`), so the
new row does not take the alias `pkm adapter` that `document-identity` still held at step 1.

`agent-context-engine`: its row claims nothing about pkm (no alias, no `owns` entry), so there is no fifth row.

`docs/platform/observe/spec.md` and `docs/platform/workflow/spec.md` carry views these rows do not feed; no declare
changed them and `render --check` finds no drift in them.

## Checks

`fgos authority render --check --json`:

```
"root": "/home/vantt/projects/forgent-worktrees/261210-1810-semantic-search-space", "drift": []
```

`fgos authority check --diff e40cf6d761`:

```
authority check diff: ok; 259 violation(s) (0 new, 0 old), 0 problem(s), 2270 covered file(s)
```

`fgos authority locate "pkm" --json` (before: total 0): total 1, the one match is component `semantic-search`;
`document-identity` is not returned.

Diff of this phase: `components.yaml`, `contracts.yaml`, `doors/search-space-lifecycle.yaml`, five view files
(`README.md`, `architecture-map.md`, `component-boundary.md`, `governance.md`, `system-overview/spec.md`) and this
directory.

## For phase 6

- The door row's pattern is the literal `search-spaces`, allowed in `packages/semantic-search/rust/src/**`. The door
  guard in `test/architecture.test.mjs` reports an allowed entry as stale while no file there contains the literal,
  and fails on a hit elsewhere in a scanned code file (`.rs`, `.mjs`, `.sh` under the door roots, tests excluded), for
  example a help text in `src/cli/command-registry.mjs` naming `.fgos/runtime/search-spaces/`. Declare cannot update
  a door row; adjust `doors/search-space-lifecycle.yaml` on the merged tree if either case shows.
- The rows describe the tree at land: `document-identity` no longer names `doc index`, `docLocate` or the pkm
  adapter while phases 3 and 4 have not removed that code yet.
