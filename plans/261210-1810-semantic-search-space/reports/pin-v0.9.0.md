# Phase 2 report: pkm pinned at v0.9.0, crate fgos-semantic-search

Date: 2026-12-15. Branch `plan/semantic-search-space`. Pin: pkm `v0.9.0`, commit
`8a4cefd18a6cdcdf75db0d297ed5aff53d2786ac` (was `v0.7.1`).

## 1. What stopped compiling at the new tag

One call site, in `packages/documentation/rust/src/pkm.rs`: `pkm_lifecycle::install::model::ensure` takes five
parameters (the legacy-cache argument is gone) and `model::Progress::Imported` no longer exists. Fixed alone in
commit `519bdd47ac`. Nothing else in the two glue files or the host needed a change to compile.

## 2. Behaviour changes read from pkm's decisions, v0.8.0 and v0.9.0

Read from the pkm sources and decision records at the pinned commit. "Affects" names the fgOS space it can reach.

| # | Change | Since | Affects |
|---|---|---|---|
| 1 | Neutral note selection: search no longer skips `templates/`, `_ohs/` or `*.canvas` by name; every hidden directory is skipped; the selector version is 6, so each search index reconciles once (no rebuild) | v0.8.0 | doc-locate: a `docs/**/templates/` folder is now indexed. Recall gate decides. |
| 2 | Scope `Vault` now applies the profile's `vault.exclude` to the search index (before: only to the graph and to locate) | v0.8.0 | doc-locate: the session now asks the search with the profile's excludes (`history/`, `proposals/`, `distillery/`) as its scope, where before they were filtered only at answer time. Ranking inside the remaining set can shift. Read from source, not measured; the recall gate decides. |
| 3 | The worker process (`run_worker`) resolves its scope from the corpus's own default profile (`<corpus>/.pkm/profile.yaml`), not from the profile of the session that asks | v0.8.0 | doc-locate: `docs/` has no such file, so the worker embeds the whole tree minus ignored files, while the session (row 2) asks with the rendered profile's scope. Whether the two selections meeting on one index costs a reconcile on each side is not measured here; the crate's test shows the worker and a session reaching ready together and excluded documents never being candidates. Recorded in the rustdoc of `run_worker`. The recall gate and the first-index time on the real corpus are the check. |
| 4 | YAML and JSON files are notes only when the profile's `vault.formats` names them | v0.8.0 | none (no fgOS profile names formats; Markdown only, as before) |
| 5 | The legacy cache import is removed: `model::ensure` lost a parameter, `Progress::Imported` is gone, a model is never imported from an older tool's cache | v0.8.0 | model fetch: one progress line fewer; the compile fix above |
| 6 | The embedded graph schema changed, so each graph index is rebuilt once on first open | v0.9.0 | all three spaces, once. They also move to a new directory in this plan, so they rebuild anyway. |
| 7 | System pages come from the profile only (`vault.system`, `vault.proposals`); no name is built in | v0.9.0 | none (no fgOS profile declares them) |
| 8 | `search` gained a granularity (`note`, the default and byte-for-byte as before; `unit`, `section`, `leaf`), `Search::query_in`, `Hit::span` | v0.9.0 | none today; the crate asks at `note`. A later space can use it. |
| 9 | List entries of a data file can be units (`units: [{in: entry, id, at}]`); an entry under 50 characters gets no chunk of its own; changing `id` or `at` needs the search index deleted | v0.9.0 | none today (phase 7's `authority` space is the first user). The crate's digest rule already deletes the index when a pack changes. |
| 10 | `vault.open_url`: an answer carries a `url` only when the profile declares one | v0.9.0 | none (fgOS reads paths) |
| 11 | Profile key `edges`; the `--adapter` flag is removed; the capture pack is split; pack `schema_version` 6 | v0.9.0 | none (ACE's pack reads unchanged: 129 ACE tests green) |
| 12 | Proposal status codes are English | v0.9.0 | none (no fgOS space writes proposals) |
| 13 | Windows: the worker inherits an explicit handle list | v0.9.0 | none on Linux and macOS |

Unchanged between the tags, as the plan assumed: the ONNX Runtime version and the search schema version. pkm's
`LICENSE` is byte-identical (sha256 `ba86d89c...7501a`); the third-party list changed and was copied again.

## 3. Two defects found while building the crate (phase 1's measurement, checked in the library)

### 3.1 The search index leaves out what the enclosing git repository ignores

Checked in the library, not only the CLI: `pkm-vault/src/select.rs` builds every search selection with
`respect_gitignore: true`, and `pkm-core` (`search/options.rs`, `selection()`) offers no switch. The selector walks
up from the corpus root to the first directory holding `.git` and applies that repository's `.gitignore` files and
`info/exclude` to the corpus. A corpus under an ignored path indexes nothing and reports `ready` with `total: 0`.

Reproduced in this crate's test before the fix (status `Ready, indexed: 0, total: 0`, no hits) and green after it.

What the crate does:

- **Mirror corpus** (`rows`, and any later mirror): the crate creates an empty `.git` directory at the root of the
  mirror. The selector stops its walk there, so no rule above the mirror applies. Git itself does not take an empty
  directory of that name for a repository. Test:
  `a_mirror_inside_a_git_repository_that_ignores_the_fgos_directory_still_returns_hits`.
- **Tree corpus** inside an ignored path: refused at open with `[corpus-git-ignored]`, instead of an empty index.
  The crate never writes into a caller's tree, so it cannot place a boundary there. A corpus that must be read
  wherever it lies is declared `mirror`. Test:
  `a_tree_corpus_inside_an_ignored_path_is_refused_by_name_instead_of_indexing_nothing`.
  This matters for phase 7: if a project ignores `.fgos/authority/model`, the `authority` space must be a mirror.
- Profile and pack files are read by path, not through the selector; the graph index does not read ignore rules.
  Neither is affected.

**Today's rows search has the same exposure.** The selector at `v0.7.1` has the same default (same code in the
cargo checkout `e4ff89b`), and today's mirror is `.fgos/runtime/context-engine/rows/tree`
(`apps/fgos/src/wiring/portfolio.rs`, `ROW_INDEX_DIR`), under `.fgos/runtime/`, which this repository and every
fgOS project ignores. Read from source, not run at `v0.7.1`: the near-duplicate check of `fgos backlog add` most
likely finds no neighbour in a real project today, silently. The tests did not show it because they run in a
temporary directory outside any repository. Phase 5 moves the rows onto the crate's mirror, which fixes it; the
lead may want a backlog row if phase 5 slips.

### 3.2 A cold index answers `broken` for a moment

Phase 1 measured 4 of 6 cold starts refused with `pkm_not_ready` / `broken` ("database is locked"), healed two
seconds later. Not reproduced in this crate's tests (every cold open in 27 tests reached ready), so the cover is
on the rule, not on the race: a wait (`Session::ensure_ready`, `status` with a wait) takes `broken` as final only
after it has held for 5 seconds, or when the bound is spent; a missing model still ends the wait at once. Unit test:
`a_wait_takes_broken_as_final_only_after_it_held_and_gives_up_at_once_on_a_missing_model`. `Session::query` and
`Session::locate` do not wait; their rustdoc says to call `ensure_ready` first.

## 4. Recall gate (run by the lead, not by this phase)

The lead runs the recall gate on the pin alone on the land machine. Thresholds from the plan:

| Corpus | Measure | Floor | Measured at v0.9.0 |
|---|---|---|---|
| doc-locate gold set | recall@3 | 91.7% | (lead fills) |
| doc-locate gold set | recall@10 | 95.8% | (lead fills) |
| second gold set | recall@3 | 67.0% | (lead fills) |
| second gold set | recall@10 | 92.0% | (lead fills) |

Rows 1 and 2 of section 2 are the changes that can move these numbers. A drop below a floor is a deviation on a
`core` criterion.

## 5. Red proof of the architecture guards

Three guards were added to `test/architecture.test.mjs`. Each has a seeded failing case inside the test file, and
all three were proven red once on a scratch worktree of the branch (removed afterwards) with one violation each:

| Seeded violation | Guard | Result |
|---|---|---|
| `pkm-core = {...}` added to `packages/graph/rust/Cargo.toml` | no manifest but fgos-semantic-search depends on a pkm crate | failed: `packages/graph/rust/Cargo.toml:8 depends on a pkm crate` |
| a `".fgos/runtime/search-spaces/doc-locate"` literal added to `apps/fgos/src/wiring/doc_locate.rs` | no Rust source outside fgos-semantic-search names the search-spaces directory | failed: `apps/fgos/src/wiring/doc_locate.rs:939 names the search-spaces directory` |
| `default-features = false` removed from the ACE line of `packages/agent-start-context/rust/Cargo.toml` | every manifest on the way from the Node addon and from fgctl links the rule units without the store | failed: `packages/agent-start-context/rust/Cargo.toml:13 links fgos-agent-context-engine with its default features` |

The allow-list of the first guard holds three manifests, not two: `packages/documentation/rust/Cargo.toml`,
`packages/agent-context-engine/rust/Cargo.toml` and `apps/fgos/Cargo.toml` (its `pkm-core` dev-dependency for the
deterministic embedder). Phase 6 deletes the dependencies and the list.

The ignored-mirror test was also proven red once: with the boundary switched off it failed with
`indexed: 0, total: 0`.

## 6. cargo deny

`cargo deny --offline --config .github/cargo-deny.toml check advisories bans sources` (cargo-deny 0.20.2):
`advisories ok, bans ok, sources ok`. `.github/cargo-deny.toml` is unchanged: the new crate adds no crate to the
closure (every dependency was already in `Cargo.lock`). Run offline against the local advisory copy; CI runs it
with the network.

## 7. Where the crate differs from the phase text, and why

1. **Digest scope.** The phase says the digest covers profile and packs. It covers every pack, and the profile only
   for a space declared `"profile": "fixed"` (`rules`, `rows`). `doc-locate` renders its profile from the corpus (a
   new area changes it), pkm reconciles such a change itself, and a rebuild of that index costs minutes. Field
   `corpus.profile` (`fixed` or `rendered`) in `spaces.v1.json` states it per space.
2. **`ensure_ready` and `query` are methods of the open session**, not free functions taking a space id. A session
   names exactly one space for its life, which is the same rule; the lifecycle door gets the free functions
   `status(space, home, wait)`, `stop`, `reset`, `run_worker`, `start_worker`, `worker_running`.
3. **The placement test did not move as a file.** `documentation/src/profile.rs` keeps its test of `render()`, now
   written over the crate's `profile::ProfileView` (no pkm type); the crate has its own placement test on a profile
   of the same shape. Moving the test whole would have made the lower crate read the upper crate's renderer.
4. **`model::fetch` runs `curl`** for a URL source (pkm's fetcher, as before). The rule "the crate never spawns a
   process" holds for workers; this one exception is stated in the rustdoc.
5. **Extra fields in `spaces.v1.json`**: `corpus.profile` and `corpus.scope` (`tree` or `profile`: which notes are
   searched). Both were options hard-coded in the two glue files.
6. **A region value the corpus does not know is not an error of `locate`** (pkm judges only the facet name). The
   owner keeps its own check (`check_region` in the documentation crate), as today.
7. **`docs/platform/documentation/subcomponents/document-identity/spec.md` and
   `docs/platform/packaging-distribution/spec.md`** still name `packages/documentation/third-party/`. Both are in
   phase 3's footprint, not this phase's.
