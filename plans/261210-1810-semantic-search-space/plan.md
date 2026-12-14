---
contract: plan-v1
title: "Search space: one semantic-search component is the only door to pkm"
status: draft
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
  - test/architecture.test.mjs
  - docs/platform/semantic-search/**
  - packages/component-authority/model/components.yaml
  - packages/component-authority/rust/**
  - apps/fgos/Cargo.toml
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/search_space.rs
  - apps/fgos/src/wiring/doc_locate.rs
  - apps/fgos/src/wiring/doctor/**
  - apps/fgos/src/wiring/context_engine.rs
  - apps/fgos/src/wiring/context_engine/**
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/authority.rs
  - apps/fgos/tests/**
  - packages/documentation/rust/**
  - packages/agent-context-engine/rust/**
  - packages/agent-context-engine/contracts/refusals.v1.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/config/rust/src/bundle.rs
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - src/cli/command-registry.mjs
  - bin/fgos.mjs
  - test/rust-host/fgctl-init-fixture.mjs
  - core/config-standard/docLocate.yaml
  - core/config-schema/docLocate.schema.yaml
  - core/config-standard/semanticSearch.yaml
  - core/config-schema/semanticSearch.schema.yaml
  - core/skills/_shared/write-door.md
  - docs/platform/documentation/**
  - docs/platform/agent-context-engine/spec.md
  - docs/platform/component-authority/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/platform/packaging-distribution/contracts/repository-runtime-layout.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - changelog.d/261210-semantic-search-space.md
  - changelog.d/261210-authority-locate-by-meaning.md
---

# Search space: one semantic-search component is the only door to pkm

Answers the settled discussion `ds-gp3bqjquhs` (owner direction C, 2026-12-10). Row `p-peokivdmox` is the first
consumer judged on this base; it stays its own row and is the last, parked phase (SS-D2, SS-D6).

**Owner order 2026-12-10: this plan stays `draft`.** The planner does not set `ready`; the owner does, after reviewing
the draft; every owner question is now answered in the store (see Owner questions).

Prior art (discussion F13): `5aa1ac01b2` added row search, `bd54bb0168` kept closed rows out of it; no "space" or
registry concept ever existed and was removed. Reused: the shared model dir and the doctor model fetch, the "one pin,
every crate" rule, ACE's `store` feature gate as the pattern for the pkm feature, and `nearest_rows`' "ask by note, not
by text". Missing today: a place that declares an index's purpose, corpus and threshold; a test that keeps pkm in one
crate; a recall measure for authority rows; a measured rows threshold.

## Outcome

A new T0-native component `semantic-search` (SS-D3) is the only crate that links pkm and opens an index database. It
owns one declaration file of search spaces (SS-D1); each space is declared once with `id`, `owner`, `question`,
`door`, `corpus`, `threshold` (with its measure source or `provisional`, SS-D9), `worker` and `worker_idle` (SS-D8),
and its index path is derived from its id under `.fgos/runtime/search-spaces/<id>/`. A query takes exactly one space
id and no function searches several (SS-D4). `fgos doc locate`, the rules check and the backlog near-duplicate check
call it; their copied pkm glue is gone. One lifecycle door `fgos search-space status|stop|reset|run [--space <id>]`
replaces `fgos doc index` and lists the space catalogue when no space is named (SS-D5, SS-D7). Indexes are still
checked only when someone asks (SS-D8). The rows space has its own threshold. A measured report says whether
authority locate by meaning is worth doing; if it is and pkm ships per-entry units with search at granularity `unit`,
the parked last phase adds the `authority` space.

## Acceptance criteria

Marks are the shaper's proposal from the owner's answers (discussion §7); the owner may change them while reviewing
this draft.

1. [core] Only `packages/semantic-search/rust/Cargo.toml` names a `pkm-*` dependency (dev-dependencies included), and
   only that crate holds an index path; `node --test test/architecture.test.mjs` passes and goes red when a `pkm-*`
   dependency is added to another crate's `Cargo.toml` (phase 2 step 6 proves the red).
2. [core] `rg -n 'SearchOptions|SessionConfig|wait_ready|BUILD_WAIT|SEARCH_WAIT' packages/documentation packages/agent-context-engine apps/fgos/src`
   returns nothing; documentation and ACE call `semantic-search` (phases 3, 4).
3. [core] `fgos doc locate --eval` on the pinned corpus reports 91.7% / 95.8% and 67.0% / 92.0% at top 3 / 10 (or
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
8. [core] No daemon, standing watcher or warm-up is added; the pkm tag stays `v0.7.1` outside phase 7
   (`rg -n 'tag = "v0.7.1"' packages/semantic-search/rust/Cargo.toml`).
9. [core] `reports/measure-authority-recall.md` shows text vs hybrid top-3 / top-10 side by side and concludes keep
   or drop `p-peokivdmox`.
10. [core] `docs/platform/semantic-search/spec.md` exists with a "Lịch sử quyết định" section carrying SS-D1 to SS-D9;
    the documentation (document-identity) and ACE specs name `semantic-search` as their search door.
11. [debt-ok] The rows threshold is measured on the real backlog and replaces `provisional` (phase 5).
12. [debt-ok] The `authority` space exists and `fgos authority locate` ranks by meaning (phase 7; needs a positive
    measure and a pkm release with per-entry units and search at granularity `unit`,
    `reports/pkm-request-record-units.md`).
13. [debt-ok] First-query time and "does each worktree build its own index" are measured and written into the
    semantic-search spec (phase 1 measures, phase 6 writes).

## Non-goals

- A query over several spaces or any merged score across spaces (SS-D4).
- A standing daemon or watcher, or warming an index after land (SS-D8).
- Generating Markdown notes or one file per row from YAML; per-entry units and unit-granularity search inside pkm
  (that is the pkm repo's work, requested in `reports/pkm-request-record-units.md`, SS-D6).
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
| authority locate by meaning (space `authority`) | component-authority | phase 7 only; consumer of semantic-search |

The two `declare: contract` / `declare: door` rows are written in phase 2 with the component; the lead may fold them
into the component row's `owns` if `fgos authority declare` refuses a contract with no second consumer, and records
which in the phase report.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure authority recall, first-query time and per-worktree index](phase-01-measure-authority-recall.md) | - | plans/261210-1810-semantic-search-space/reports/measure-authority-recall.md | 1 | ready |
| 2 | [semantic-search component, crate, space file and architecture test](phase-02-semantic-search-crate.md) | - | packages/semantic-search/**, Cargo.toml, test/architecture.test.mjs, plans/261210-1810-semantic-search-space/reports/semantic-search-row.json, docs/platform/semantic-search/**, packages/component-authority/model/components.yaml | 1 | draft |
| 3 | [doc locate on space doc-locate, lifecycle door, doctor rows, model key](phase-03-documentation-and-lifecycle-door.md) | 2 | packages/documentation/rust/**, apps/fgos/src/wiring/doc_locate.rs, apps/fgos/src/wiring/search_space.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/doctor/**, apps/fgos/tests/doc_locate.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/host-runtime/contracts/command-manifest.json, src/cli/command-registry.mjs, bin/fgos.mjs, core/config-standard/docLocate.yaml, core/config-schema/docLocate.schema.yaml, core/config-standard/semanticSearch.yaml, core/config-schema/semanticSearch.schema.yaml, packages/config/rust/src/bundle.rs, packages/config/contracts/fixtures/repo-differences.v1.json, test/rust-host/fgctl-init-fixture.mjs, core/skills/_shared/write-door.md, docs/platform/documentation/**, docs/platform/packaging-distribution/spec.md, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, docs/platform/packaging-distribution/contracts/repository-runtime-layout.md, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, changelog.d/261210-semantic-search-space.md, apps/fgos/Cargo.toml, Cargo.lock | 2 | draft |
| 4 | [Rules and rows on spaces rules and rows; rows own threshold](phase-04-context-engine-spaces.md) | 3 | packages/agent-context-engine/rust/**, packages/agent-context-engine/contracts/refusals.v1.json, apps/fgos/src/wiring/context_engine.rs, apps/fgos/src/wiring/context_engine/**, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/context_engine.rs, docs/platform/agent-context-engine/spec.md, apps/fgos/Cargo.toml, Cargo.lock | 3 | draft |
| 5 | [Measure the rows threshold on the real backlog](phase-05-rows-threshold-measure.md) | 4 | packages/semantic-search/spaces.v1.json, plans/261210-1810-semantic-search-space/reports/measure-rows-threshold.md | 4 | draft |
| 6 | [Integration: full gate, recall gate, spec numbers](phase-06-integration.md) | 1, 3, 4, 5 | plans/261210-1810-semantic-search-space/reports/integration.md, docs/platform/semantic-search/spec.md | 5 | draft |
| 7 | [Space authority: authority locate by meaning](phase-07-authority-space.md) | 1, 6 | packages/semantic-search/**, packages/component-authority/rust/**, apps/fgos/src/wiring/authority.rs, apps/fgos/Cargo.toml, Cargo.lock, docs/platform/component-authority/spec.md, docs/platform/semantic-search/spec.md, changelog.d/261210-authority-locate-by-meaning.md, plans/261210-1810-semantic-search-space/reports/authority-space.md | 6 | parked |

Phase 1 is `ready`: it needs no owner answer and writes only its report. Phase 2 no longer waits on an owner answer (`q-ptc7phxteh` is recorded); 3 to 6 follow it. Phases 3 and 4 are serial, not parallel: both rewrite
`Cargo.lock` and `apps/fgos/Cargo.toml` (removing a consumer's `pkm-*` lines), which `land.regenerate` does not
rebuild, so one writer per wave. Phase 5 is `debt-ok` (criterion 11) and phase 7 is `debt-ok` (criterion 12).
`node scripts/plan-contract-check.mjs --plan plans/261210-1810-semantic-search-space` and
`fgos resource-check --plan plans/261210-1810-semantic-search-space` are the judges of waves and overlap.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| declare the component, contract and door rows (phase 2) | fgos authority declare --kind component --row plans/261210-1810-semantic-search-space/reports/semantic-search-row.json --approved-by q-ptc7phxteh | lead |
| footprint referee against other plans | fgos resource-check --portfolio --plan plans/261210-1810-semantic-search-space | lead |
| full gate on the integrated tree (phase 6) | fgos release check --worktree <integration worktree> | lead |
| ask for a quiet machine for the 9-19 minute doc-locate rebuild and recall eval (phase 6) | fgos supervisor raise --kind coordination-help --ref plan:261210-1810-semantic-search-space --reason "quiet window: doc-locate index rebuild plus fgos doc locate --eval" | lead |

### Cleanup
Standing rule. The old index directories (`.fgos/runtime/doc-locate/`, `.fgos/runtime/context-engine/rules.db`,
`search.db`, `rows/`) in the main checkout are left for the owner per the changelog; nobody deletes them by hand
(destructive-cleanup rule).

### Beyond the rule
| item | question |
|---|---|
| New component `semantic-search` (`fgos authority declare`) | q-ptc7phxteh (answered A in the store 2026-12-10) |
| Space declaration lives with semantic-search, not in component-authority or config-standard | q-lt67lzxqcw (answered 2026-12-11 in the store: option C plus text, see Owner questions) |
| semantic-search owns the lifecycle of every index; `fgos doc index` removed | q-mblyimhf4s (answered A in the store 2026-12-10) |

### Split
Wave split by layer and hot file: the measure runs beside the crate, then the two consumers move one after the other
because both rewrite `Cargo.lock`; each phase lands whole with no shim, since every index is a rebuildable view (L3)
and the revert of a phase is its own commit.

## Owner questions

No new question. The store (checked 2026-12-11) holds `answered` for all six: q-ptc7phxteh, q-yi4a7tdsmv,
q-3pvpogzsq3, q-mblyimhf4s and q-gz42sjjjhf (option A), and q-lt67lzxqcw (option C with text: the declaration is a
file beside the crate, a code contract, not config-standard or component-authority, SS-D1). Read the text, not the
letter: option C's label says "const table in Rust", but the answer's text and SS-D1 fix a data file
`spaces.v1.json`. `authority declare` is no longer blocked.

2026-12-14, owner in the head session's chat, direction A: pkm v0.8.0 reads a YAML file as one note, so a root list
of 51 rows cannot be ranked per row. The space `authority` does not split the file and fgOS does not embed rows
itself; pkm is asked to grow its existing concepts (a span per list entry, `units` per entry declared on the type,
search at granularity `unit`). Request: `reports/pkm-request-record-units.md`; independent advice and its evidence:
`reports/advice-pkm-record-units.md`. SS-D6 is reworded to match; phase 7 stays parked on that pkm release.

## Risks and rollback

- **doc locate recall regresses** when its pkm glue moves (F11). Proof point: phase 3 runs `fgos doc locate --eval`
  before landing and phase 6 again on the integrated tree; the moved code keeps the same `SearchOptions` values
  (logged in the phase report). A drop below the pinned numbers fails the phase.
- **One crate serves both worker kinds** (U7): the space's `worker` field selects `External` (spawned through the
  existing process door by the host, passed in as a port) or `Thread`; semantic-search never spawns a process itself
  (principle 2, T0 knows no host). Proof point: phase 2's unit tests for both kinds with the test embedder.
- **Rebuild cost on first query after upgrade**: doc-locate takes 9-19 minutes on the fgOS corpus, rules about 5 s.
  Accepted instead of migration code (Non-goals); the changelog says so.
- **Test binary size** (F10): the pkm closure moves, it is not added; phase 6 records the test binary size before and
  after.
- **Overlap with other plans**: `Cargo.lock`, `Cargo.toml`, `src/cli/command-registry.mjs` and the doctor registry
  are shared files; the portfolio referee reports overlaps, met at land.
- **Rollback**: each phase is one landed branch; revert it with `git revert <land commit>`. Reverting phase 3 or 4
  alone restores that consumer's own glue; reverting phase 2 needs 3 to 7 reverted first. A reverted space rebuilds
  its old index on next use (views only).

## Outstanding questions

None
