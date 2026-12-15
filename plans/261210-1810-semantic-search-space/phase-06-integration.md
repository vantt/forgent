# Phase 6: Integration: merge, remove the last pkm lines, gates, one land

The one serial phase. Every earlier phase merged into the plan's integration branch; nothing of this plan is on main
until this phase lands that branch once.

## Inputs

- The integration branch holding phases 2, 8, 9 (wave 1) and the branches of phases 3, 4 and, unless withdrawn, 7;
  the reports of phases 1 and 5.
- `.fgos/config.yaml` lines 386-392: the regenerate chain (`command-routes.json`, `command-manifest.json`,
  `mutation-census.v1.json`, the authority views).
- `docs/platform/documentation/subcomponents/document-identity/spec.md` lines 686-694: the recall gate runs over the
  maintained documents of commit `977e3f9e` with the two gold files, not over a live `docs/`.

## Footprint

`packages/documentation/rust/Cargo.toml`, `packages/agent-context-engine/rust/Cargo.toml`, `apps/fgos/Cargo.toml`,
`Cargo.lock`, `test/architecture.test.mjs`, `packages/semantic-search/spaces.v1.json`, `apps/fgos/src/main.rs`,
`apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/tests/backlog_add.rs`,
`packages/git/contracts/mutation-census.v1.json`, `packages/host-runtime/contracts/command-routes.json`,
`packages/host-runtime/contracts/command-manifest.json`, `docs/platform/semantic-search/spec.md`,
`plans/261210-1810-semantic-search-space/reports/integration.md`.

## Steps

1. Merge the wave-2 branches into the integration branch in the order 3, 4, 7. A conflict in a file the regenerate
   chain writes is settled by running the chain on the merged tree. Any other conflict is a footprint breach: stop
   and name the phase that wrote outside its footprint.
2. Remove every `pkm-*` dependency and dev-dependency from the documentation and ACE manifests (ACE's `store`
   feature keeps `dep:fgos-semantic-search`, `dep:fgos-yaml-doc`); delete the architecture test's allow-list; remove
   `RowSearch.payload_root` with its literals in `main.rs` and `backlog_add.rs`; reword the `apps/fgos/Cargo.toml`
   comments on lines 42-46 and 65. `Cargo.lock` changes offline here: nothing new is fetched.
3. Copy phase 5's hand-over line into the `rows` space of `spaces.v1.json` (value and source, or keep `provisional`).
4. Run the acceptance commands of criteria 1, 2, 4, 6, 8 and 10 and
   `rg -n 'doc-locate-model-fetch|doc index' core domains src apps packages bin test scripts --glob '!**/history/**'`;
   record every output. The second must show only unrelated "doc index" prose, listed by file in the report.
5. Host step "recall gate" on the integrated tree (plan, Host steps): record top 3 / top 10 for both gold files
   (criterion 3).
6. Host step: `fgos release check --worktree <integration worktree>`.
7. Record the test binary size of `fgos` before (base) and after; write phase 1's first-query times, index size and
   the per-worktree finding into the "Measured" slots of the semantic-search spec (criterion 13).
8. List any criterion not met: `core` ones go to the run-time ask rule; `debt-ok` ones go to the closing report's
   `## Named debt` with their row id. When phase 7 was withdrawn, record criterion 12 as dropped with row
   `p-peokivdmox` and ask the secretary to close the row. Then land the integration branch once.

## Verify

Each alone: `cargo test -p fgos-semantic-search --features index,test-embedder`, `cargo test -p fgos-documentation`,
`cargo test -p fgos-agent-context-engine --features store`, `cargo test -p fgos`; then
`node --test test/architecture.test.mjs` and the release check. Pass: the release check shows no new red against the
branch point; the recall numbers are at or above 91.7% / 95.8% and 67.0% / 92.0%;
`rg -n 'pkm-' --glob 'Cargo.toml' packages apps` names only `packages/semantic-search/rust/Cargo.toml`; the report
holds the output of every acceptance command.

## Rollback

Before the land: fix on the integration branch or drop the failing phase's merge. After: `git revert` of the one land
commit, itself landed through the land door; every index rebuilds at its old path on next use, and a project that
already set `semanticSearch.modelSource` must set `docLocate.modelSource` again (the changelog of the revert says so).
