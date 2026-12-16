---
contract: plan-v1
title: "Search space: one semantic-search component is the only door to pkm"
status: running
priority: P1
blockedBy: []
created: 2026-12-10
source:
  - plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md
  - p-peokivdmox
keepOpen:
  - p-peokivdmox
footprint:
  - plans/261210-1810-semantic-search-space/**
  - packages/semantic-search/**
  - Cargo.toml
  - Cargo.lock
  - package.json
  - .github/cargo-deny.toml
  - test/architecture.test.mjs
  - test/rust-host/release-tree.test.mjs
  - test/rust-host/command-routes.test.mjs
  - test/rust-host/fixtures/store-declaration-vectors.json
  - test/rust-host/fgctl-init-fixture.mjs
  - docs/platform/semantic-search/**
  - docs/platform/documentation/**
  - docs/platform/packaging-distribution/**
  - docs/platform/agent-context-engine/spec.md
  - docs/platform/component-authority/spec.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/system-overview/spec.md
  - docs/platform/README.md
  - docs/platform/governance.md
  - docs/platform/observe/spec.md
  - docs/platform/workflow/spec.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - packages/component-authority/model/**
  - packages/component-authority/rust/**
  - packages/documentation/rust/**
  - packages/documentation/third-party/**
  - packages/agent-context-engine/rust/**
  - packages/agent-context-engine/contracts/refusals.v1.json
  - packages/agent-context-engine/pkm/**
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/git/contracts/mutation-census.v1.json
  - packages/config/rust/src/bundle.rs
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - apps/fgos/Cargo.toml
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/invocation_doors.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/search_space.rs
  - apps/fgos/src/wiring/doc_locate.rs
  - apps/fgos/src/wiring/doctor/**
  - apps/fgos/src/wiring/context_engine.rs
  - apps/fgos/src/wiring/context_engine/**
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/authority.rs
  - apps/fgos/tests/**
  - src/cli/command-registry.mjs
  - bin/fgos.mjs
  - core/config-standard/docLocate.yaml
  - core/config-schema/docLocate.schema.yaml
  - core/config-standard/semanticSearch.yaml
  - core/config-schema/semanticSearch.schema.yaml
  - core/skills/_shared/write-door.md
  - changelog.d/261210-semantic-search-space.md
  - changelog.d/261210-authority-locate-by-meaning.md
  - packages/host-runtime/rust/src/catalog.rs
  - test/cli/subcommand-flag-drift.test.mjs
  - test/rust-host/vectors/envelope/version.json
  - .agents/skills/_shared/write-door.md
  - plugins/fgOS/skills/_shared/write-door.md
  - test/setup/instruction-projections.test.mjs
  - test/setup/skill-wrappers.test.mjs
  - docs/reading-map.md
lead: head:lead-forgent-261210-1810-semant-17c47
host: fg-server2-jdp2bv
base: e1da73d680f262974d010c77d5930047d3ac7751
---

# Search space: one semantic-search component is the only door to pkm

Answers the settled discussion `ds-gp3bqjquhs` (owner direction C, 2026-12-10). Row `p-peokivdmox` is the first
consumer judged on this base; it stays its own row and is phase 7, which runs only when phase 1 measures a gain
(SS-D2, SS-D6).

**Owner order 2026-12-16: land this plan** (recorded at `supervisor.maxLeads` in `.fgos/config.yaml`). It replaces the
owner order of 2026-12-10 that kept the plan `draft` until the owner had reviewed it. All nine phases were built on the
branch `plan/semantic-search-space` on the owner's other server; phase 6 lands them from `semantic-search-space/land`.

Prior art (discussion F13): `5aa1ac01b2` added row search, `bd54bb0168` kept closed rows out of it; no "space" or
registry concept ever existed and was removed. Reused: the shared model dir and the doctor model fetch, the "one pin,
every crate" rule, ACE's `store` feature gate as the pattern for the pkm feature, and `nearest_rows`' "ask by note, not
by text". Missing today: a place that declares an index's purpose, corpus and threshold; a test that keeps pkm in one
crate; a recall measure for authority rows; a measured rows threshold.

## Outcome

A new T0-native component `semantic-search` (SS-D3) is the only crate that links pkm and opens an index database. It
owns one declaration file of search spaces (SS-D1); each space is declared once with `id`, `owner`, `question`,
`door`, `corpus`, `threshold` (with its measure source or `provisional`, SS-D9), `worker` and `worker_idle` (SS-D8),
and its index path is derived from its id under `.fgos/runtime/search-spaces/<id>/`. The space file is the one source
of a threshold; the profile pkm reads gets the number from it. A query takes exactly one space
id and no function searches several (SS-D4). `fgos doc locate`, the rules check and the backlog near-duplicate check
call it; their copied pkm glue is gone. One lifecycle door `fgos search-space status|stop|reset|run [--space <id>]`
replaces `fgos doc index` and lists the space catalogue when no space is named (SS-D5, SS-D7). Indexes are still
checked only when someone asks (SS-D8). The rows space has its own threshold. A measured report says whether
authority locate by meaning is worth doing; if it is, phase 7 adds the `authority` space on pkm's per-entry units and
search at granularity `unit`. The pkm pin is `v0.9.0` (the first tag with both), raised once for every crate in
phase 2 and held by semantic-search alone when the plan closes. The whole plan reaches main in one land: phases merge
into one integration branch and phase 6 lands it.

## Acceptance criteria

Marks are the shaper's proposal from the owner's answers (discussion §7); the owner may change them while reviewing
this draft.

1. [core] Only `packages/semantic-search/rust/Cargo.toml` names a `pkm-*` dependency (dev-dependencies included), and
   only that crate holds an index path; `node --test test/architecture.test.mjs` passes and goes red when a `pkm-*`
   dependency is added to another crate's `Cargo.toml` (phase 2 step 8 proves the red).
2. [core] `rg -n 'SearchOptions|SessionConfig|wait_ready|BUILD_WAIT|SEARCH_WAIT' packages/documentation packages/agent-context-engine apps/fgos/src`
   returns nothing; documentation and ACE call `semantic-search` (phases 3, 4).
3. [core] `fgos doc locate --eval <gold file>`, run for `locate-gold-vi-en.yaml` and `locate-gold-short.yaml` over the
   pinned corpus (the maintained documents of commit `977e3f9e`), reports 91.7% / 95.8% and 67.0% / 92.0% at top 3 / 10 (or
   higher), recorded in `reports/integration.md`.
4. [core] `packages/semantic-search/spaces.v1.json` declares `doc-locate`, `rules` and `rows` with every field above;
   no caller passes an index path (`rg -n 'search-spaces|graph_db|search_db' packages/documentation packages/agent-context-engine apps/fgos/src` returns nothing).
5. [core] The query API takes one `SpaceId`; the crate has no function taking several (reviewed in phase 2, test
   `a query names exactly one space`).
6. [core] `fgos search-space` serves `status|stop|reset|run --space <id>` and lists the catalogue (id, question, door,
   index state) with no `--space`; `fgos doc index` answers unknown verb; doctor carries one pointer row
   `semantic-search-index` for every space and no `doc-locate-*` row; one fragment
   `changelog.d/261210-semantic-search-space.md`.
7. [core] `nearest_rows` reads the rows space's own threshold (`provisional` 0.93) and no rules profile; its test
   proves a rows threshold different from the rules one is the one applied.
8. [core] No daemon, standing watcher or warm-up is added; the pkm tag is `v0.9.0` and is written in one manifest
   (`rg -n 'tag = "v0\.' --glob 'Cargo.toml' packages apps` names only `packages/semantic-search/rust/Cargo.toml`,
   every line `v0.9.0`).
9. [core] `reports/measure-authority-recall.md` shows text vs hybrid top-3 / top-10 side by side and concludes keep
   or drop `p-peokivdmox`.
10. [core] `docs/platform/semantic-search/spec.md` exists with a "Lịch sử quyết định" section carrying SS-D1 to SS-D9;
    the documentation (document-identity) and ACE specs name `semantic-search` as their search door
    (`rg -n 'semantic-search' docs/platform/documentation/subcomponents/document-identity/spec.md docs/platform/agent-context-engine/spec.md`,
    recorded by phase 6); the model row `document-identity` no longer owns the pkm link, `doc index` or `docLocate`.
11. [debt-ok] The rows threshold is measured on the real backlog and replaces `provisional` (phase 5).
12. [debt-ok] The `authority` space exists and `fgos authority locate` ranks component rows by meaning, contract and
    door rows by text as today (phase 7; needs a positive
    phase 1 measure; pkm `v0.9.0` answers `reports/pkm-request-record-units.md`). On a negative measure the criterion
    is recorded as dropped with row `p-peokivdmox`.
13. [debt-ok] First-query time and "does each worktree build its own index" are measured and written into the
    semantic-search spec (phase 1 measures, phase 6 writes).

## Non-goals

- A query over several spaces or any merged score across spaces (SS-D4).
- A standing daemon or watcher, or warming an index after land (SS-D8).
- Generating Markdown notes or one file per row from YAML; any change inside pkm (per-entry units and
  unit-granularity search shipped in pkm `v0.9.0`, SS-D6).
- Widening row `p-peokivdmox`, or any change to authority locate's text ranking before phase 7.
- Migration code that moves old index databases: indexes are views (L3); each space rebuilds once at its new path,
  and the changelog fragment tells users which old `.fgos/runtime` directories they may delete.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| component `semantic-search`: the only crate linking pkm and opening index databases | declare: component semantic-search | no row owns it (locate 2026-12-10 returned only unrelated rows); stack=T0-native, hexagon=kernel, orchestration-ring=none, domain-scope=platform; approved by q-ptc7phxteh |
| space declaration file `packages/semantic-search/spaces.v1.json` | declare: contract semantic-search-spaces | code contract of the component, not a user config key (SS-D1) |
| lifecycle verb `fgos search-space status/stop/reset/run` | declare: door search-space-lifecycle | survivor: search-space-lifecycle; retired: `fgos doc index` in apps/fgos/src/wiring/doc_locate.rs and src/cli/command-registry.mjs |
| doctor pointer row `semantic-search-index` and model rows | doctor-readiness-registry | survivor: semantic-search-index, semantic-search-model, semantic-search-model-fetch; retired: doc-locate-index, doc-locate-model, doc-locate-model-fetch in packages/distribution/contracts/doctor-registry.v1.json |
| config key `semanticSearch.modelSource` | declare: component semantic-search | survivor: semanticSearch.modelSource; retired: core/config-standard/docLocate.yaml (docLocate.modelSource) |
| `fgos doc locate` served by space `doc-locate` | documentation | survivor: semantic-search glue; retired: packages/documentation/rust/src/pkm.rs pkm session and wait glue |
| rules check and row near-duplicate served by spaces `rules`, `rows` | agent-context-engine | survivor: semantic-search glue; retired: packages/agent-context-engine/rust/src/store.rs pkm options, BUILD_WAIT/SEARCH_WAIT, rules-profile threshold borrowed by nearest_rows |
| authority locate by meaning (space `authority`) | component-authority | phase 7 only; component-authority gains a pure rank merge for component rows and links neither pkm nor semantic-search; the host queries the space |
| model row `document-identity` gives up the pkm link, `fgos doc index`, the index worker, `.fgos/runtime/doc-locate/` and the `docLocate` namespace | documentation | phase 8, `fgos authority declare --kind component --update`; survivor: row semantic-search |
| pkm's licence copies `packages/semantic-search/third-party/pkm/` | declare: component semantic-search | survivor: packages/semantic-search/third-party/pkm; retired: packages/documentation/third-party/pkm and packages/documentation/rust/tests/third_party.rs |

The component, contract and door rows and the `document-identity` update are phase 8, four declares listed under Host
steps. The seven platform views a declare re-renders are generated files: no phase edits them by hand.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure authority recall and first-query time](phase-01-measure-authority-recall.md) | - | plans/261210-1810-semantic-search-space/reports/measure-authority-recall.md, plans/261210-1810-semantic-search-space/reports/authority-gold.json | 1 | draft |
| 2 | [semantic-search crate, the pkm pin at v0.9.0, and every shared manifest](phase-02-semantic-search-crate.md) | - | packages/semantic-search/rust/**, packages/semantic-search/spaces.v1.json, packages/semantic-search/third-party/**, Cargo.toml, Cargo.lock, package.json, .github/cargo-deny.toml, apps/fgos/Cargo.toml, apps/fgos/src/main.rs, apps/fgos/tests/backlog_add.rs, packages/documentation/rust/Cargo.toml, packages/documentation/rust/src/pkm.rs, packages/documentation/rust/src/profile.rs, packages/documentation/rust/tests/third_party.rs, packages/documentation/third-party/**, packages/agent-context-engine/rust/Cargo.toml, packages/agent-context-engine/rust/src/store.rs, packages/component-authority/model/layers.yaml, test/architecture.test.mjs, test/rust-host/release-tree.test.mjs, plans/261210-1810-semantic-search-space/reports/pin-v0.9.0.md | 1 | draft |
| 8 | [Component model rows for semantic-search](phase-08-model-rows.md) | - | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, packages/component-authority/model/doors/**, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/system-overview/spec.md, docs/platform/README.md, docs/platform/governance.md, docs/platform/observe/spec.md, docs/platform/workflow/spec.md, plans/261210-1810-semantic-search-space/reports/model-rows/** | 1 | draft |
| 9 | [semantic-search spec](phase-09-semantic-search-spec.md) | - | docs/platform/semantic-search/** | 1 | draft |
| 3 | [doc locate on space doc-locate, lifecycle door, doctor rows, model key](phase-03-documentation-and-lifecycle-door.md) | 2 | packages/documentation/rust/src/**, packages/documentation/rust/tests/**, apps/fgos/src/wiring/doc_locate.rs, apps/fgos/src/wiring/search_space.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/doctor/**, apps/fgos/src/routing.rs, apps/fgos/src/main.rs, apps/fgos/src/cli_projector.rs, apps/fgos/src/invocation_doors.rs, apps/fgos/tests/doc_locate.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, src/cli/command-registry.mjs, bin/fgos.mjs, test/rust-host/fixtures/store-declaration-vectors.json, test/rust-host/command-routes.test.mjs, core/config-standard/docLocate.yaml, core/config-schema/docLocate.schema.yaml, core/config-standard/semanticSearch.yaml, core/config-schema/semanticSearch.schema.yaml, packages/config/rust/src/bundle.rs, packages/config/contracts/fixtures/repo-differences.v1.json, test/rust-host/fgctl-init-fixture.mjs, core/skills/_shared/write-door.md, docs/platform/documentation/**, docs/platform/packaging-distribution/**, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, changelog.d/261210-semantic-search-space.md | 2 | draft |
| 4 | [Rules and rows on spaces rules and rows; rows own threshold](phase-04-context-engine-spaces.md) | 2 | packages/agent-context-engine/rust/src/**, packages/agent-context-engine/rust/tests/**, packages/agent-context-engine/contracts/refusals.v1.json, packages/agent-context-engine/pkm/**, apps/fgos/src/wiring/context_engine.rs, apps/fgos/src/wiring/context_engine/**, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/context_engine.rs, apps/fgos/tests/backlog_add.rs, docs/platform/agent-context-engine/spec.md | 2 | draft |
| 5 | [Measure the rows threshold on the real backlog](phase-05-rows-threshold-measure.md) | 2 | plans/261210-1810-semantic-search-space/reports/measure-rows-threshold.md, plans/261210-1810-semantic-search-space/reports/rows-pairs.json | 2 | draft |
| 7 | [Space authority: authority locate finds components by meaning](phase-07-authority-space.md) | 1, 2, 9 | packages/semantic-search/spaces.v1.json, packages/semantic-search/packs/**, packages/semantic-search/rust/**, packages/component-authority/rust/**, apps/fgos/src/wiring/authority.rs, docs/platform/component-authority/spec.md, docs/platform/semantic-search/spec.md, changelog.d/261210-authority-locate-by-meaning.md, plans/261210-1810-semantic-search-space/reports/authority-space.md | 2 | draft |
| 6 | [Integration: merge, remove the last pkm lines, gates, one land](phase-06-integration.md) | 1, 3, 4, 5, 7, 8, 9 | packages/documentation/rust/Cargo.toml, packages/agent-context-engine/rust/Cargo.toml, apps/fgos/Cargo.toml, Cargo.lock, test/architecture.test.mjs, packages/semantic-search/spaces.v1.json, apps/fgos/src/main.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_add.rs, packages/git/contracts/mutation-census.v1.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, docs/platform/semantic-search/spec.md, plans/261210-1810-semantic-search-space/reports/integration.md, `packages/host-runtime/rust/src/catalog.rs`, `test/cli/subcommand-flag-drift.test.mjs`, `test/rust-host/vectors/envelope/version.json`, `.agents/skills/_shared/write-door.md`, `plugins/fgOS/skills/_shared/write-door.md`, `test/setup/instruction-projections.test.mjs`, `test/setup/skill-wrappers.test.mjs`, `docs/reading-map.md` | 3 | draft |

Three waves instead of six (redrawn 2026-12-15): four phases at once in wave 1 (1, 2, 8, 9), four in wave 2 (3, 4,
5, 7), then the one serial integration phase. Every phase is `draft` until the host step "pin and cache" has run:
confined units build offline and the `v0.9.0` commit is not in this machine's cargo cache yet.

**One integration branch, one land.** Each phase works in its own worktree and merges into the plan's integration
branch; main receives the plan once, when phase 6 lands that branch. Main therefore never holds a half-moved state
(a verb without its doctor row, a fix id one side has renamed), and the plan is reverted as one commit.

What makes wave 2 parallel:

- `Cargo.lock`, `apps/fgos/Cargo.toml`, the two consumer manifests and `package.json` have one writer per wave:
  phase 2 raises the pin and adds the `fgos-semantic-search` dependency (and the `test-embedder` dev-dependency)
  everywhere, phase 6 removes the consumers' then-unused `pkm-*` lines. In between, phases 3 and 4 remove every use
  of pkm from code and prove it with `rg`. `land.regenerate` does not rebuild `Cargo.lock`, so it is never left to a
  merge.
- `test/architecture.test.mjs`: phase 2 lands the test with a two-manifest allow-list, phase 6 deletes the list.
- The crate: phases 3 and 4 consume it as phase 2 left it. Phase 2 carries a table of what each consumer does around
  pkm today (profile and pack files, the rows mirror, the worker, the model, the rule graph), with a test per row,
  and freezes the embedder type the host names. Phase 7 is the only wave-2 writer of the crate and only adds to it.
  A gap found by phase 3 or 4 goes to the lead, who lands one fix on the integration branch; the others rebase.
- `apps/fgos/src/main.rs` belongs to phase 3 in wave 2; phase 4 leaves the `RowSearch` shape alone and phase 6
  removes its dead field. The doctor fix id is renamed by phase 3 in the registry and by phase 4 where ACE names it;
  phase 6 proves no old id is left.
- Files the regenerate chain writes (`command-routes.json`, `command-manifest.json`, `mutation-census.v1.json`, the
  authority views) may differ between branches; phase 6 runs the chain on the merged tree.
- `spaces.v1.json`: phase 7 adds the `authority` space; phase 5 hands its threshold to phase 6 in its report.
- Phase 4 needs no `WorkerLauncher` (thread spaces). Phase 5 scores pairs with its own read-only harness over the
  crate. Phase 7 needs the crate, the spec file and a "keep" from phase 1; on "drop" the lead sets it `withdrawn`
  and phase 6 runs without it.

Phase 5 is `debt-ok` (criterion 11); phase 7 is `debt-ok` (criterion 12) and conditional on phase 1.
`node scripts/plan-contract-check.mjs --plan plans/261210-1810-semantic-search-space` and
`fgos resource-check --plan plans/261210-1810-semantic-search-space` are the judges of waves and overlap.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pin and cache, before wave 1: outside confinement, on the integration branch, set the three pkm tags to `v0.9.0`, resolve and commit `Cargo.lock`, run `cargo fetch --locked`, and build the pkm binary for phase 1 with `cargo install --git https://github.com/vantt/pkm --rev 8a4cefd18a6cdcdf75db0d297ed5aff53d2786ac --locked pkm --root .fgos/runtime/tmp/authority-recall/pkm-bin` | fgos supervisor raise --kind coordination-help --ref plan:261210-1810-semantic-search-space --reason "unconfined: pin pkm v0.9.0, commit Cargo.lock, cargo fetch, build pkm binary (plan Host steps row 1)" | lead |
| declare the component (phase 8) | fgos authority declare --kind component --row plans/261210-1810-semantic-search-space/reports/model-rows/semantic-search.json --approved-by q-ptc7phxteh | supervisor |
| declare the contract (phase 8) | fgos authority declare --kind contract --row plans/261210-1810-semantic-search-space/reports/model-rows/semantic-search-spaces.json | supervisor |
| declare the door (phase 8) | fgos authority declare --kind door --row plans/261210-1810-semantic-search-space/reports/model-rows/search-space-lifecycle.json | supervisor |
| update row `document-identity` (phase 8) | fgos authority declare --kind component --update --row plans/261210-1810-semantic-search-space/reports/model-rows/document-identity-update.json | supervisor |
| footprint referee against other plans | fgos resource-check --portfolio --plan plans/261210-1810-semantic-search-space | supervisor |
| recall gate, twice (end of wave 1 on the pin alone; phase 6 on the integrated tree): outside confinement, in a scratch project holding the documents of commit `977e3f9e`, build the index (about 20 minutes, longer than a unit's 15-minute limit) and run `npm run fgos:dev -- doc locate --eval <gold>` for `locate-gold-vi-en.yaml` and `locate-gold-short.yaml` | fgos supervisor raise --kind coordination-help --ref plan:261210-1810-semantic-search-space --reason "unconfined: doc locate recall gate on the pinned corpus (plan Host steps row 7)" | lead |
| closing gate on the integration branch (phase 6) | fgos release check --worktree <integration worktree> | lead |

The lead has no table row for `authority declare` or `resource-check` (`packages/session-host/contracts/head-permissions.v1.json`
lines 46-62), so those rows name the supervisor, asked through `coordination-help`. `fgos can-i` could not be consulted
on the activated release (it answers `operation 'can-i.decide' not found in catalog`); the validator checks the rows
against the table file.

### Cleanup
Standing rule, plus: the integration branch and the phase worktrees go through `fgos worktree remove --delivered-to`
after the land. The old index directories (`.fgos/runtime/doc-locate/`, `.fgos/runtime/context-engine/rules.db`,
`search.db`, `rows/`) in the main checkout and the scratch directories under `.fgos/runtime/tmp/` are left for the
owner per the changelog; nobody deletes them by hand (destructive-cleanup rule).

### Beyond the rule
| item | question |
|---|---|
| New component `semantic-search` (`fgos authority declare`) | q-ptc7phxteh (answered A in the store 2026-12-10) |
| Space declaration lives with semantic-search, not in component-authority or config-standard | q-lt67lzxqcw (answered 2026-12-11 in the store: option C plus text, see Owner questions) |
| semantic-search owns the lifecycle of every index; `fgos doc index` removed | q-mblyimhf4s (answered A in the store 2026-12-10) |

### Split
One big step, not staged releases: phases run in parallel waves on one integration branch and main receives a single
land. The pin is raised first so a recall change has one cause. No shim and no second code path: between wave 2 and
phase 6 the consumers carry `pkm-*` manifest lines their code no longer uses, on the integration branch only. The
reverse path is one `git revert` of the land commit; every index is a rebuildable view (L3), and the one piece of
outside state, a project that has set the new config key, is named in phase 6's rollback.

## Owner questions

The store (checked 2026-12-11) holds `answered` for all six: q-ptc7phxteh, q-yi4a7tdsmv, q-3pvpogzsq3, q-mblyimhf4s
and q-gz42sjjjhf (option A), and q-lt67lzxqcw (option C with text: the declaration is a file beside the crate, a code
contract, not config-standard or component-authority, SS-D1). Read the text, not the letter: option C's label says
"const table in Rust", but the answer's text and SS-D1 fix a data file `spaces.v1.json`.

2026-12-14, owner in the head session's chat, direction A: pkm v0.8.0 reads a YAML file as one note, so a root list
of rows cannot be ranked per row. The space `authority` does not split the file and fgOS does not embed rows itself;
pkm was asked to grow its existing concepts. Request: `reports/pkm-request-record-units.md`; advice:
`reports/advice-pkm-record-units.md`.

2026-12-15, owner in the planning session: pin the newest pkm tag that supports per-entry units (`v0.9.0`, commit
`8a4cefd1`, released 2026-12-14; it answers all three asks of the request), and redraw the phases so as many as
possible run at once. Phase 7 is no longer parked on pkm. This changes `[core]` criterion 8, which read "the pin does
not change outside the authority task", and the discussion still carries that wording (DISCUSSION.md constraint line
and SS-D6): the plan follows the owner's 2026-12-15 order. The order was given in chat and has no `q-` id; the owner
sets this plan `ready` personally (order of 2026-12-10), which is where it is confirmed.

Decided by the planner on 2026-12-15 inside that order, reported here, not asked:

- The whole plan lands once from an integration branch (no half-moved state on main, one revert).
- `docLocate.modelSource` becomes `semanticSearch.modelSource` as planned; an old key that is still set is refused by
  name, never silently replaced by the default source.
- The `authority` space keeps a `thread` worker and waits with a bound on first build, as the `rules` space does; it
  covers component rows only.
- No fallback is pre-approved for a recall drop at `v0.9.0`: that is a deviation on a `core` criterion and goes to
  the run-time ask rule.

## Risks and rollback

- **The pin crosses two pkm releases** (`v0.8.0`, `v0.9.0`): neutral note-selection rule, profile-declared edges and
  system pages, YAML/JSON notes (off unless `vault.formats` names them), `templates/**` no longer skipped by default.
  One known compile break (`model::ensure`). ONNX Runtime and the search schema version are the same at both tags.
  Proof point: the recall gate runs on the pin alone at the end of wave 1, before any glue moves. Only the `debt-ok`
  phase 7 needs `v0.9.0`; a failed gate stops the `core` path until the owner answers.
- **doc locate recall regresses when its glue moves** (F11). Proof point: phase 3's test that the options handed to
  the space equal today's, and the recall gate in phase 6.
- **A wave-2 phase needs a crate change.** Proof point: phase 2's table has a test per row. Fallback: the lead lands
  one fix on the integration branch and the waiting phases rebase.
- **One crate serves both worker kinds** (U7): the space's `worker` field selects `external` (spawned through the
  host's port) or `thread`; the crate never spawns a process. A thread space is only usable by a caller that waits.
- **Machine load in wave 2**: four worktrees, each of which builds its own doc-locate index when an agent runs
  `fgos doc locate` there, plus four cargo builds linking ONNX Runtime. The release gate alone has peaked at 12 GB.
  The recall gate is therefore never run inside wave 2, and wave-2 units do not run `fgos doc locate`.
- **Rebuild cost on first query after upgrade**: doc-locate takes about 20 minutes on the fgOS corpus, rules about
  5 s. Accepted instead of migration code (Non-goals); the changelog says so. A worker of the old release exits by
  itself after its idle time.
- **Model source is a project-scoped key that steers a machine-wide download** (it is today, under the old name).
  Out of scope here; proposed as its own row (see Red Team Review, finding 19).
- **Plan `261215-1236-coding-pack-and-authority`** (draft) renames `fgos authority` and moves
  `packages/component-authority/rust/` into the pack binary `fgos-coding`; it also edits `portfolio.rs`. Order (owner,
  2026-12-15): this plan lands first, the coding pack moves authority afterwards. That plan then carries what phase 7
  adds (the rank merge and the host's query of space `authority`) and decides whether `fgos-coding` links
  `fgos-semantic-search/index` itself.
- **Rollback**: before the land, drop a phase's merge from the integration branch (3, 4 and 7 do not build on each
  other; dropping 2 drops everything). After the land, one `git revert` of the land commit, itself landed through
  the land door.

## Outstanding questions

None. The order against `261215-1236-coding-pack-and-authority` is settled (owner, 2026-12-15): this plan first.

## Red Team Review

### Session — 2026-12-15
**Reviewers:** four, each with repository evidence: assumptions, failure modes, security, scope and contracts.
**Findings:** 37 raised, 21 after merging duplicates (20 accepted, 1 rejected as outside this plan and proposed as a row).
**Severity breakdown:** 3 Critical, 12 High, 6 Medium.

| # | Finding | Severity | Disposition | Applied to |
|---|---------|----------|-------------|------------|
| 1 | Confined units build offline and the `v0.9.0` commit is not in the cargo cache; a unit cannot raise the pin or build the pkm binary | Critical | Accept | Host step "pin and cache"; phases 1 and 2; every phase back to `draft` |
| 2 | The recall gate runs over a pinned corpus and two gold files, not a worktree's live `docs/`; as written it failed on first run | Critical | Accept | Criterion 3; host step "recall gate"; phases 2 and 6 |
| 3 | `open` had no place for what consumers hand in and write beside the index (profile, packs, model directory, embedder, rows mirror, worker log) | Critical | Accept | Phase 2 table and steps 4-5 (two corpus kinds, explicit inputs) |
| 4 | The pkm surface table missed calls made through `search::`, `model::` and `Session` methods; no worker-run entry; `model::ensure` lost a parameter | High | Accept | Phase 2 table rebuilt from calls; `run_worker` added |
| 5 | Phases 3 and 4 both needed `main.rs`; `backlog_add.rs` was in no footprint | High | Accept | Phase 2 step 6 freezes the embedder type; phase 4 owns `backlog_add.rs`; phase 6 removes the dead field |
| 6 | The doctor fix id renamed by phase 3 is a constant in phase 4's files; phase 3's `rg` gate could not pass | High | Accept | Phase 4 step 4; phase 3 Verify scoped to its footprint; phase 6 step 4 |
| 7 | `document-identity` kept owning what the plan moves; seven generated views were outside every footprint and three were hand-edited | High | Accept | New phase 8; four declare host steps; hand edits removed |
| 8 | `package.json` ships the licence directory and was in no footprint; `layers.yaml` names it too | High | Accept | Phase 2 step 3 and footprint |
| 9 | Removing the consumers' `pkm-core` dev-dependency silently disables the fake embedder; a combined test run hides it | High | Accept | Phase 2 step 8 (dev-dependency on all three); per-package runs in phases 2 and 6 |
| 10 | The new verb was not routable: `command-routes.json`, the store-declaration vector and the event-store-child declaration were missing | High | Accept | Phase 3 inputs, footprint and step 3 |
| 11 | The config key move dropped a user's model mirror and fell back to a public download | High | Accept | Phase 3 step 5 (refuse by name, never default) |
| 12 | A thread worker that never waits never finishes an index in a one-shot call | High | Accept | Phase 7 step 4 (bounded wait, test of the second call) |
| 13 | Locate ranks components, contracts and doors; the design covered one kind and would push the others down | High | Accept | Phase 7 steps 2-3; criterion 12; gold set in phase 1 |
| 14 | Two stories for wave 2 (per-phase lands or one merge); partial states and reverts were not as claimed | High | Accept | One integration branch, one land (Phases, Split, every Rollback) |
| 15 | Host steps had no argv for two declares, no executor for the eval, and argvs the lead's table does not allow | High | Accept | Host steps table |
| 16 | Phase 2 was nine steps on the critical path | Medium | Accept | Split into phases 2, 8, 9 in the same wave |
| 17 | Harvested sentences and backlog text spliced into shell commands | Medium | Accept | Phases 1, 5, 7 (JSON file, one argv element) |
| 18 | `reset`, `run` and the rows mirror delete loop were unspecified; a threshold had two sources | Medium | Accept | Phase 2 steps 4-5; phase 3 step 3; phase 4 step 3 |
| 19 | The model source key is project-scoped yet steers a machine-wide download | Medium | Reject here | Existing behaviour under the old name; making it global-only is a trust-boundary change and its own row |
| 20 | The lock was checked by tag string only; `cargo deny` config outside the footprint; the authority corpus was a whole directory | Medium | Accept | Phase 2 Verify and step 8; phase 7 step 2 |
| 21 | Stale text after the redraw; criterion 10 had no command; phase 7 had no "drop" path; the architecture test could not see features; the "quiet window" has no mechanism | Medium | Accept | Criteria 1 and 10; phase 1 step 7; phase 2 step 8; raise removed |

Questions the reviewers raised and how they were settled (planner, inside the owner's 2026-12-15 order): one land
from an integration branch; the config key moves and the old one is refused by name; the `authority` space keeps a
thread worker with a bounded wait; the granularity field and unit ids are built in phase 7, not before the measure.
The order against plan `261215-1236-coding-pack-and-authority` was settled by the owner the same day: this plan first.

### Whole-Plan Consistency Sweep
Re-read `plan.md` and the nine phase files after the edits. Searched for the superseded terms: the old tag outside
"from `v0.7.1`" history, "parked", "quiet window", "step 6 proves", per-phase land wording, `npm test` and
`cargo test --workspace` inside a phase, and the removed per-phase recall eval in phase 3. None is left as a live
instruction. `plan-contract-check` answers `ok` with no warning; `fgos resource-check --plan` accepts 9 units in
waves 1: 1, 2, 8, 9; 2: 3, 4, 5, 7; 3: 6; `--portfolio` accepts with 0 findings.

## Validation Log

### Session 1 — 2026-12-15
**Tier:** Full (9 phases). The red-team reviewers carried the four verification roles, so their evidence is the
verification pass; no owner interview was held, because every open point had one supported answer (listed under Owner
questions) except the plan order above.

### Verification Results
- Claims checked: about 70 (file paths, line numbers, symbols, commands, row ids, pkm `v0.9.0` API and decisions).
- Verified: about 60 | Failed: 9 | Unverified: 2
- Failures, all corrected in the phase files: command-registry line (2718 → 2843-2878); ACE spec lines (46 → 49; no
  pin line exists, 134 names the fix); component-authority spec "line 222 intent" (removed); the reader search for
  the licence path missed `package.json`; phase 3's `rg` gate was not satisfiable; the recall gate needs gold files
  and the pinned corpus; `fgos can-i` is not served by the activated release; `components.yaml` has 52 rows, not 51;
  the surface table built by regex was incomplete.
- Unverified: whether the two glue files compile at `v0.9.0` beyond the one known break (phase 2 step 1 proves it);
  whether `fgos authority declare` refuses a new row whose `owns` overlaps `document-identity` before that row is
  updated (phase 8 runs the update last and records the answer; if refused, the order becomes update first).

### Recommendation
Revise no further; not ready to cook until the owner sets `ready` and the plan order is settled. The first action of
a run is the host step "pin and cache".
