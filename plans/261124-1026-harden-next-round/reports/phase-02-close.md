# Phase 2 close: T8 supervision (2026-12-14)

Layer T8 is the `supervision` component (`components.yaml`, `stack: T8-delivery`). Its last Node file is gone.

## Before / after (measured on the branch)

| Measure | `base` (`74d843425c`) | after phase 2 |
|---|---|---|
| Node files of `supervision` under `src/` | 1 (`src/portfolio/plan-sections.mjs`, 82 lines) | 0 |
| `supervision` model paths under `src/` | `src/portfolio/` | none |
| Routes, door rows, doctor rows of the layer on the bridge | 0 | 0 |
| Repo script `scripts/plan-contract-check.mjs` | 816 lines + 82 imported | 896 lines, no `src/portfolio` import |

Net: `src` −82, `scripts` +80 (the module inlined into its only importer, minus its header). Rust and tests: 0.
Decision D-R13 (`reports/phase-00-recount.md` §6): the plan contract check stays a repo script; other projects do
not ship it (`core/skills/_shared/plan-contract.md`).

## Findings

- No High-or-above finding in the layer. C5 (stale T8 tier name) was already fixed (`phase-00-recount.md` §1).
- The check still imports `src/config/yaml.mjs` and `src/native/host-bin.mjs`; those go with their owners (5o, D-R10),
  which rewrite this script's YAML and host path.

## Proof

- `test/scripts/plan-contract-check.test.mjs` (owning proof of the section reader, unchanged): 62/62 pass (run-one).
- `node scripts/plan-contract-check.mjs --plan plans/261124-1026-harden-next-round`: ok.
- `cargo test -p fgos-supervision --test portfolio_verdict`: 10 passed.
- `test/architecture.test.mjs`: 86/86 pass; `fgos authority check --all`: ok, 0 problems.

## Deviation

Phase 1a was to drop `src/portfolio/` from the model; `fgos authority check --all` refuses a tracked file no
component owns, so the path is dropped here, in the commit that deletes the file (`components.yaml` one line).
`packages/git/contracts/mutation-census.v1.json` regenerated for the deleted file and the edited script.

T8 is closed.
