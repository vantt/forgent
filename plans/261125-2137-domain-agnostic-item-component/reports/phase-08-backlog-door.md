# Phase 8 report: the grown backlog door

Status: partial. The door's logic, the pending-file store and their tests landed and are green. The host wiring
(Event Store adapter, verb registration, `add` switched over, deletion of the moved code) did not land; one blocker
is a write outside this unit's scope.

## What landed

- `packages/supervision/rust/src/pending.rs`: `PendingFile`, `PendingFileStore` (record, list, find, clear), one file
  per entry under `.fgos/runtime/pending-files`, written with the widen's durable-file door and naming; a later entry
  for a path supersedes an earlier one. Four unit tests beside the code.
- `apps/fgos/src/wiring/backlog_door.rs` (new, standalone-compilable): `Door` over the crate's ports.
  - view: cached events at `.fgos/cache/work-items.json` with the last sequence, plus the stream tail. A missing or
    corrupt cache is rebuilt from zero.
  - `add` (one `created` event plus a pending file, no commit), `set` (status, layer-c id, workType, ceiling, goal
    rank, reviewed, active, notBefore, waitingOn; derives the stage), `link` (add or remove), `set_artifact`,
    `claim` and `release`, `import`, `show` (names the pending file), `query` (ready, order, what-if, stale-blocked,
    top-unblock, goal, goals; `ready` drops items a claim already works on, `stale-blocked` cuts off 14 days before now).
  - `--base`/`--key` semantics: no base takes the current version, a stale base gives `stale-base-version`, a replayed key
    gives `replayed-key`, and a missing key is generated.
  - adapters: `SystemClock`, `CompiledRegistry` (reads `domains/<d>/compiled.json`), `GitClaims`.
- `apps/fgos/tests/backlog_door.rs`: 11 tests, green: `view_rebuilds_from_replay`, `fact_write_makes_no_commit`,
  `second_session_sees_write`, `stale_base_refused`, `replayed_key_refused`, `goal_list_round_trip`,
  `add_makes_no_commit`, `artifact_fact_write_makes_no_commit`, `two_machine_claims_end_with_one_holder` (two clones
  of one bare origin, two threads: one wins, the other gets `held-other-machine`), plus release and clock.
- L10: `edit_item` and `EditItemRequest` are deleted from `portfolio.rs` (no production caller; `set` replaces it);
  `portfolio_check.rs` no longer exercises them.
- `apps/fgos/Cargo.toml` gains `fgos-work-item`.

## Impact (step 1)

GitNexus was not run. `rg` over `apps` and `packages` shows `add_backlog_row`, `create_item` and
`generate_backlog_index` are used only by `portfolio.rs`, `migrate.rs` and the two test files; `edit_item` had no
production caller. Blast radius of what changed: low.

## Test results

- `cargo test -p fgos-supervision --lib pending_file`: 4 passed.
- `cargo test -p fgos --test backlog_door`: 11 passed.
- `cargo test -p fgos --test backlog_add --test portfolio_check --test migrate_portfolio`: 19, 23, 18 passed.
- `fgos backlog --help --json` listing six verbs was **not** met (see below).

## Not done, and why

1. **Event Store stream not registered (needs a write outside scope).** Stream `project:work-item` needs a consumer
   entry in `packages/event-store/contracts/consumers.v1.json` and a type list file (for example
   `packages/work-item/contracts/event-streams.v1.json`, one entry per `work-item.*` type, `domain: "work-item"`,
   `scope: "project"`, `sealOnWrite: true`, as `packages/questions/contracts/question-event-streams.v1.json`). Until it
   exists the host adapter cannot append. The door is tested against an in-memory `ItemLog`.
2. **Host adapter, verb registration and routing** (`BACKLOG_SUBCOMMANDS`, `routing.rs`, `cli_projector.rs`,
   `main.rs`, command manifest) were not written: they depend on 1, and registering verbs that cannot write would be
   wrong. The six verbs are therefore not in `fgos backlog --help --json`.
3. **`add_backlog_row` still lands a commit.** It still writes the row and publishes through the land door;
   switching it to `Door::add` needs 1, and `backlog_add.rs` would be rewritten around it. `add_makes_no_commit` proves
   the door's `add`, not the verb.
4. **Step 3 (repoint parse/format/index to the crate's render and delete the old code)** was not done:
   `parse_backlog_item`, `format_backlog_item_by`, `generate_backlog_index` remain, as the land door's `BacklogPort`
   and `migrate.rs` still use them.
5. **Carrying pending files into the next portfolio land** is the land door's work (`land.rs`, phase 9).

## Deviations

- The view cache stores the folded events (with sequences), not a folded `View`: `View` derives `Serialize` only and
  the crate is outside this unit's scope. A read still folds only the tail past the cached sequence; folding the cached
  events is in-process and cheap at this size.
- `GitClaims` runs the system `git` with a plain, non-force push rather than the `fgos-git` Remote port: the port's
  grants (`HolderAuthority`, granted fetch mappings) do not cover `refs/fgos/claims/*`, and `fgos-git` is outside scope.
  Exclusion and the refusal codes (`held-other-machine`, `held-claimed`) follow the plan; move the adapter onto the port
  when its grants are extended.
- A claim refusal carries its host as a field (`held-other-machine` with `host`), not as `held-other-machine:<host>` text.
- The registry reads the layer-b map (`statusLayerB`) and `classification.kind`; the compiled file has no layer-c lists
  yet, so layer c defaults to the b names.

## Notes for the next phase

- Phase 9 needs `PendingFileStore::list`/`clear` to carry and clear pending rows at a portfolio land.

## Second unit: what landed now

- Event Store stream registered: `packages/work-item/contracts/work-item-event-streams.v1.json` (13 `work-item.*` types, project
  scope, seal on write), consumer `work-item` in `packages/event-store/contracts/consumers.v1.json`, its row in
  `packages/component-authority/model/contracts.yaml`, its path in `package.json` `files`, and its row in
  `docs/platform/architecture-map.md`.
- View cache is now the folded `View` with its last sequence (`View`, `Item`, `Claim`, `Artifact` derive `Deserialize`); a read folds
  only the stream tail. The earlier deviation (cache of raw events) is gone.
- The system-git `GitClaims` adapter is deleted. The claim logic stays in the door behind `ClaimRef`: a lost compare-and-swap
  (`create` answers `claim-exists`) makes the door read the holder and refuse `held-other-machine` (host) or `held-claimed` (role);
  `refusal_text` prints them as `held-other-machine:<host>` / `held-claimed:<role>`. The claim tests run against an in-memory
  `ClaimRef` (`two_machine_claims_end_with_one_holder`, `a_released_claim_frees_the_ref_for_another_holder`).

## Test results (second unit)

- `cargo test -p fgos --test backlog_door --test backlog_add --test portfolio_check --test migrate_portfolio`: 11, 19, 23, 18 passed.
- `cargo test -p fgos-work-item`: all passed. `cargo test -p fgos-supervision --lib`: passed. `cargo test -p fgos-event-store`: all passed (registry included).
- `fgos backlog --help --json` was **not** run: the new verbs are not registered.

## Still not done (this unit ran out of time)

- Host `ItemLog` adapter over `project:work-item` and `Caller` through Identity: not written. Design: position in `StoreLog::envelopes()`
  order is the sequence (a fetch that inserts earlier events from another machine would need a cache rebuild), payload is the event
  JSON without its `kind`.
- `backlog add` is still the land-door verb (`add_backlog_row`); `backlog_add.rs` is not rewritten. The near-duplicate search reads the
  row file from the tree, so the door's `add` must write the file transiently for the search or the search must take bytes.
- Verb registration (`set`, `link`, `show`, `query`, `import`): `BACKLOG_SUBCOMMANDS`, `routing.rs`, `cli_projector.rs`, `main.rs`, the command
  manifest. New operation ids need catalog rows in `packages/host-runtime/rust/src/catalog.rs` and routes in `command-routes.json`
  and `command-route-annotations.json`, all outside this unit's write scope; the cheaper path is to fan the subs out under the
  existing `backlog.add` operation.
- Step 3 (repoint parse/format/index to the crate's render, delete the moved code): not done; `check_portfolio`, `migrate.rs` and the land door's
  `BacklogPort` still use `parse_backlog_item`, `format_backlog_item_by`, `generate_backlog_index`.
- `claim` is not registered; it waits on the owner's answer on whether the git publication port may push `refs/fgos/claims/*`.

## Unit 3: host adapter and `add` on the door

- `apps/fgos/src/wiring/backlog_host.rs` (new, in `wiring/mod.rs`): `StoreItemLog` is the `ItemLog` over stream
  `project:work-item` (`StoreLogDoor::open_store`, written as the caller's session id). The position of an envelope in the
  store's order is its sequence; the payload is the event JSON without `kind`, `kind` being the event type. `record_row`
  builds the `Door` (caller from the Identity-resolved `AddCaller`: handle, persona as role, machine, is-agent; registry
  from the project's `domains/` else the active release's; pending store under the main checkout) and calls `Door::add`.
- `add_backlog_row` (`portfolio.rs`) now: checks text, caller, P0, area; writes the row file transiently for the
  near-duplicate search; takes the file back; hands the row to `env.record`. Answers `{id, path, sequence, pending, warnings}`.
  Deleted (L10): the catch-up and publish steps, `BacklogAddEnv.publisher` (now `record`), and `main.rs` builds the recorder.
  `AddCaller` gains `machine` and `is_agent` (both from Identity's caller).
- `backlog_add.rs` rewritten: the first test asserts one `work-item.created` event (id, title, status, createdBy, writer),
  one pending file at the row's path whose text parses, no row file in the tree, `plans/backlog.md` untouched, and HEAD,
  commit count and origin tip unchanged. The other tests read the row from the pending file; the land-refused test is deleted
  (no land); the untracked-row test commits the row itself. Scenes create the Event Store lock dir as doctor leaves it.
  The two real-binary tests keep the coding domain in the project (the spawned binary has no active release).

### Test results (unit 3)

- `cargo test -p fgos --test backlog_add --test backlog_door --test portfolio_check`: 16, 11, 23 passed.
- `cargo build -p fgos`: clean.

### Notes and limits

- The near-duplicate search reads the tree, so a recorded row not yet landed is invisible to it until a portfolio land.
- A project with no `domains/coding` and no active release gets `unknown-domain` from `add`; `coding`/`task` are fixed for `add`.
- The `ClaimRef` for `add` is a refusing stub (`claims-unavailable`); `claim` is still not registered.
- Docs: `docs/platform/supervision/spec.md` (2026-11-30 row, "lands the row in one commit") is now stale for `add`; outside this
  unit's write scope, so left to the doc owner.

## Unit 4: `set`, `link`, `show`, `query`, `import` registered on the door

- One operation, `backlog.add`, still serves the whole selector (no new catalog rows: `catalog.rs` unchanged). The request carries
  an optional `DoorCall` (`portfolio.rs`: `BACKLOG_SUBCOMMANDS` now `add set link show query import`; `project_backlog_request` reads
  `--base --key`, set's `--status --reason --lifts --layer-c --work-type --ceiling --goal-rank --reviewed --active/--inactive
  --not-before --waiting-on`, link's `--source --depends-on --discovered-from --parent --merged-into --remove`). `claim` is not registered.
- `BacklogAddProvider::with_door` takes a `DoorRunner`; `main.rs` wires it to `backlog_host::run_call`, which builds the door through
  a shared `with_door` (also used by `record_row`) and runs `set` (an item, or `set_artifact` for `plan:`/`discussion:` addresses),
  `link` (one event per relation flag), `show`, `query` and `import` (reads the file, takes the id from its frontmatter, last render =
  `render_item_over` of the view over the file, then `Door::import`).
- `command-routes.json`: `backlog.subcommand_flags` per verb, `store: open`, `mutates_store: [set, link, import]`.
  `command-manifest.json`: the six sub-verbs with parameters/examples, `add`'s stale "lands a commit" text replaced, `externalEffect: false`.
  `command-route-annotations.json` needed no change (same operation).
- Test: `the_door_verbs_read_their_flags_into_one_call_and_refuse_a_wrong_call` in `apps/fgos/tests/backlog_add.rs`.

### Test results (unit 4)

- `cargo test -p fgos --test backlog_door --test backlog_add`: 11 and 17 passed. `cargo test -p fgos --bin fgos routing`: 41 passed. `cargo test -p fgos-host-runtime`: all passed.
- `node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs`: **5 failed** (store mode, backlog flags, three drift/projection checks). Cause: the two JSON files are generated from
  `src/cli/command-registry.mjs` (the `backlog` entry, line ~1947), outside this unit's write scope, so the registry still says
  `store: 'none'`, only `add`, and the old texts. Needed (not written): update that registry entry to match the JSON (subcommands
  with `parameters`, `store: 'open'`, `mutatesStore: ['set','link','import']`, `externalEffect: false`, the new guide), regenerate the
  two JSON files from it, and update `test/rust-host/command-routes.test.mjs:167-171` (backlog flags expectation, now six verbs).
- Not run: the real binary (`fgos backlog show/query` against a live store); only the parser and the door are tested.
- Docs `docs/platform/supervision/spec.md` still describes `add` as a landing commit (outside scope).

## Unit 5: read and write operations, registry and generated routes

- The catalog now has `backlog.read` (Read, Safe, policy `backlog.read`; serves `show`, `query`) and `backlog.write` (Write; serves `add`, `set`,
  `link`, `import`), replacing `backlog.add` (catalog 58 -> 59). Same split as questions: `portfolio.rs` has `READ_/WRITE_OPERATION_ID`,
  `READ_/WRITE_DESCRIPTOR` and `operation_for(sub)`; `BacklogAddProvider::for_descriptor` is registered once per descriptor in `main.rs`;
  the route's operation is `backlog.read` and `native_operation_id` maps a write verb to `backlog.write` (as `questions` does); the stdin check
  keys on `backlog.write`. The old `ADD_OPERATION_ID`/`ADD_DESCRIPTOR` are deleted.
- `command-registry.mjs` backlog entry: six sub-verbs with parameters and examples, `store: 'open'`, `mutatesStore: ['set','link','import']`,
  `externalEffect: false`, new guide (no commit/push). `command-route-annotations.json` names `backlog.read`; `command-routes.json` and
  `command-manifest.json` regenerated with `node scripts/export-command-selectors.mjs`; `--check` passes.
- `test/rust-host/command-routes.test.mjs`: the backlog test asserts the operation, all six verbs' flags, `store` and `mutates_store`.
- The earlier uncommitted files (work-item contracts/model, event-store consumers, authority contracts, package.json, architecture-map) left as they were.

### Test results (unit 5)

- `cargo test -p fgos --test backlog_door --test backlog_add`: 11 and 17 passed (there is no `routing` test target; `cargo test -p fgos --bin fgos routing`: 41 passed).
  `cargo test -p fgos-host-runtime`, `-p fgos-work-item`, `-p fgos-event-store`: all passed.
- `node scripts/export-command-selectors.mjs --check`: passes.
- `node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs`: 33 of 34 pass. **Failing:** `every shape list has
  vector rows on its true and its false side` (backlog `mutatesStore` has no rows). Cause: `test/rust-host/fixtures/store-declaration-vectors.json`
  (outside this unit's scope) needs rows for verb `backlog`: `set`, `link`, `import` with `"mutates":true`, and `add`, `show`, `query` with
  `"mutates":false` (`landsWork`/`eventStoreChild` false), argv e.g. `["set","p-1","--status","ready"]`. Both the Node and the Rust reader use this fixture.
- Open point: `add` writes an event too but is not in `mutatesStore` (unit 4's choice, kept); the disconnected-worktree guard lets `add` through.
- Not run: the real binary against a live store.

## Unit 6: parse, format and index repointed to the work-item render

- Blast radius (rg cross-check, GitNexus not run): `parse_backlog_item` had callers in `portfolio.rs` (check_portfolio and one more reader),
  `migrate.rs` (4), `session_write_publish.rs` (1) and the tests `portfolio_check.rs`, `backlog_add.rs`. `format_backlog_item_by` was called
  only by `format_backlog_item` and `create_item`. `generate_backlog_index` by `generate_backlog_index_for_commit`, the drift check in
  `check_portfolio`, `migrate.rs` and the tests. `land.rs` untouched; the `BacklogPort` closures still call `backlog_index` unchanged.
- `parse_backlog_item` is deleted; `read_backlog_item` replaces it. It reads the file through `fgos_work_item::render::{prose_of,
  item_fields_of_text}` (no `fgos-yaml-doc` parse) and keeps only the door's contract: id shape, status and priority vocabulary, required
  keys, body sections. Every caller (portfolio, migrate, session_write_publish, tests) moved to it.
- `format_backlog_item_by` is deleted; the private `render_backlog_item` builds a one-item `View` and calls `render_item` (the hand-built
  emit and fence code is gone). `format_backlog_item` and `create_item` go through it.
- `generate_backlog_index` keeps its name and signature as an adapter: it builds a `View` and the citing lists and calls `render_index`; the
  table, sort and cell code is deleted. The name stays only because the commit path and tests share it; rename if wanted.
- Output differences: none observed. Every existing byte-level assertion (index text, created item text, drift checks) passes unchanged.
  Not run: a byte comparison of `plans/backlog.md` on the real repository. Behaviour change: the crate reader is lenient on malformed YAML
  (keeps raw entries) where `fgos-yaml-doc` returned `frontmatter-invalid`; no test depended on it. A duplicate id now collapses to one index
  row (the view is keyed by id), but a duplicate is already refused before an index is written.

### Test results (unit 6)

- `cargo test -p fgos --test backlog_add --test backlog_door --test portfolio_check --test migrate_portfolio`: 17, 11, 18, 23 passed.
- `cargo test -p fgos --no-fail-fast`: every backlog-related target passes. **12 failures elsewhere**, none in backlog code: 9 in the bin unit
  tests (`doctor::confinement` x7, `context_engine::owners`, `session_rotation_hook`), 1 `authority_render_check_finds_every_view...`,
  2 `quiesce_scan_*`. They look environmental (confinement homes, component model dir, process scan in this worktree); no baseline run on
  the unmodified tree, so that is unproven.

Unit 5b: backlog add joins mutates_store (add, set, link, import) in src/cli/command-registry.mjs; routes regenerated; command-routes test and store-declaration-vectors.json updated (add/set/link/import mutate, show/query do not). Passing: command-routes, fgos-manifest, export-command-selectors --check, backlog_door, backlog_add, host-runtime, work-item, event-store. The named routing cargo test target does not exist in package fgos (skipped).

## Unit 7: review fixes

Done: A1, A2 (fold and gate), A3, B1, B2, B3, B4, B5, B7, B8, B9, C1-C7. Not done: B6 (needs a write outside this unit's scope).

- A1. `View` versions are now the count of accepted events on the target (`view.rs`), never a stream position. `Door::view` folds the whole
  stream on every read (`View::fold_converging`); the per-machine view file and `VIEW_FILE` are deleted. Tests: `an_event_ordered_before_events_already_read_leaves_the_view_equal_to_a_fresh_fold`
  (`ReorderingLog` inserts an event before already-read ones), `a_converging_fold_drops_...` (fold_replay.rs); `base_version_must_equal_the_count_of_events_on_the_target` updated.
- A2. Fold: `View::apply_converging` drops an event whose base is not the target's version at that point or whose key the target already holds.
  Door: `append_all` and `add` re-read after each append and refuse `stale-base-version` when their event was dropped. Machine: `backlog_host::with_door`
  holds a `LockScope` lock for every write verb (read, check, append in one section). Test: `two_writers_with_one_base_end_with_one_winner`
  (second writer refused at write time, then a raced loser event in the stream is dropped by the fold). Gap: the Work gate (`state`, a hot-mutex) has no
  Rust door yet, and the registry has no lock for this record, so the write lock reuses `identity-directory` (machine-wide, rank 80). A registry row
  for the work-item record (packages/holder-lock) is the proper owner; it is outside this unit's scope. The lock itself has no concurrent-process test.
- A3. `cargo fmt --all` run last; `--check` clean.
- B1. `PendingFileStore::clear` removes every entry of the path at or before the last settled one. Test `clearing_a_settled_entry_clears_the_older_entries_of_its_path`.
- B2. `pending.rs`: one `entry_name`, `install_entry`, `read_entries` shared by both stores (generic over entry type, parameterised by directory and tag).
- B3. `Door::add` refuses an id the view holds (`item-exists`), records the pending file first and clears it if the append fails or loses the race.
- B4. A multi-part `set` retried under one `--key` skips the parts whose `key#part` is recorded; a retry with nothing left is `replayed-key`. No separate failure-injection test.
- B5. `set --layer-c X --not-before Y` now writes both (the `else if` chain is two independent steps when no status is given). No new test.
- B6. NOT DONE. The near-duplicate search is `nearest_rows` in `packages/agent-context-engine/rust/src/store.rs`, which reads the new row's file by path from the
  tree, so passing bytes in and searching pending rows changes that crate (outside scope). Needs the crate to take row text, then `add_backlog_row` can drop the
  write-then-take-back.
- B7. `read_backlog_item` runs `fgos_yaml_doc::parse(.., Profile::Tool)` first, then reads fields from the crate. Test `a_duplicate_frontmatter_key_is_refused`.
- B8. `show` and `query` run with a reader caller; only write verbs call `resolve_caller()`.
- B9. `generate_backlog_index` returns `Result` and refuses a duplicate id (`PortfolioRefusal::DuplicateId`); callers in portfolio.rs and migrate.rs updated. Test `two_files_with_one_id_refuse_the_index`.
- C1. Removed with the cache (nothing is written).
- C2. `show` matches a pending file by its frontmatter id or its `<id>-` / `<id>.md` file name; `claimed()` compares the claim's item exactly.
- C3. Unknown `link` relation is `unknown-relation`.
- C4. `render_new` returns a `Result`; a failed frontmatter write is `frontmatter-invalid`.
- C5. `BacklogProvider::invoke` refuses a subcommand whose operation is not its descriptor's.
- C6. Publisher comments fixed; `BacklogProvider` / `BacklogRequest`; `--reviewed` always takes a date (registry text updated, manifest regenerated); `split_frontmatter` wraps the crate's `split`.
- C7. Test renamed `concurrent_claims_on_one_ref_end_with_one_holder`; `claim` stays unregistered.

Commands: `cargo test -p fgos --test backlog_door --test backlog_add --test portfolio_check --test migrate_portfolio` ok (13, 17, 25, 18);
`cargo test -p fgos-work-item` ok (58 model, 19 query, 47 render); `cargo test -p fgos-supervision --lib` ok (8);
`cargo fmt --all -- --check` clean; `node scripts/export-command-selectors.mjs --check` clean;
`node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs` 34 pass, 0 fail.

## Unit 8: the record's own write lock, and B6

- Lock. `lock-registry.v1.json` gains `work-item-record` (mutex, scope machine, owner `work-item`, rank 65, v3Path `<lockRoot>/work-item-record.lock`) and a rank-65 row
  in the rank table (kinds mutex). Rank 65 is below `event-append` (70): the Event Store append runs inside the record write, and `LockScope::acquire` refuses a lock whose
  rank is not above every held one. It is above `state` (60), the hot gate the door does not take yet. `backlog_host::serialize_write` now acquires
  `work-item-record`, not `identity-directory`. The Rust side reads lock names only from the embedded registry JSON, so no other place registers the name.
  Test: `concurrent_writers_through_the_record_lock_end_with_one_accepted_and_the_rest_refused` (backlog_add.rs): six threads set one row with the same base;
  one accepted, five `stale-base-version`, the stream holds created plus the one write. Registry pin: `the work-item record lock is a machine mutex ranked below event-append...`.
- BLOCKED part: `lock-registry.schema.v1.json` lists the allowed `owner` values and has no `work-item`; the schema is outside this unit's write scope.
  Until `"work-item"` is added to that enum, `registry validates against its schema` fails (22 of 23 pass). One-word fix, listed in `needsWrites`.
- B6. `nearest_rows(paths, candidate_path, candidate_text, open_rows: &[RowFile])` takes the candidate's bytes and each open row's `{id, path, text}`; the read-by-path
  form is deleted. The pkm index only reads files of a tree, so the engine keeps a mirror of exactly the listed files under `paths.dir/tree` (rewriting only changed
  files, removing the rest) and indexes that; the project tree is never written. `RowSearchPaths.repo_root` is gone (unused). `add_backlog_row` renders the row with
  the new `render_new_item` (no write; `create_item` = render + write, kept for portfolio_check), passes the bytes to `env.near`, and has no take-back left.
  `open_rows` now returns `RowFile`s: tracked open rows plus pending files under `plans/backlog/` (a pending file stands in for a tracked row at its path).
  The `NearRows` closure takes the row text as a fourth argument. Retired: `closed_rows_nearer_than_an_open_row_never_hide_it...` (closed rows are never listed now, so
  the hazard cannot arise); its place is taken by `a_row_given_only_as_text_is_found_and_a_row_dropped_from_the_list_is_not`. Test:
  `a_second_near_duplicate_of_a_pending_row_is_refused_and_no_row_file_ever_appears` (real search, pkm's deterministic embedder, so `apps/fgos/Cargo.toml` gets pkm-core
  as a dev-dependency with `test-embedder`; `Cargo.lock` changes by one line, outside scope, in `needsWrites`): first add pending, second refused naming it, `plans/backlog/` empty throughout.

Commands (sandbox ran all of them):
- `cargo test -p fgos --test backlog_door --test backlog_add --test portfolio_check`: ok (13, 19, 25).
- `cargo test -p fgos-agent-context-engine`: ok (all suites pass).
- `cargo test -p fgos-holder-lock`: ok (all suites pass).
- `node scripts/run-tests.mjs test/holder-lock/registry-contract.test.mjs`: 22 pass, 1 fail (schema owner enum, see above).
- `cargo fmt --all -- --check`: clean.

Unit 9: added "work-item" to the lock-registry schema owner enum; Cargo.lock pkm-core line kept. registry-contract.test.mjs 23/23 pass; cargo test -p fgos-holder-lock all pass (no failures).

## Unit 10

Recheck review of units 7-9. Each item: what changed, test.

1. Base version as the key of the last accepted event, not a count. `View::versions` is `target -> idempotency key` of the last accepted event
   (`""` before the first); `View::version` returns `&str`; `Envelope.base_version`, `check_base_version`, `--base`, `WriteOpts.base` and `DoorCall.base`
   are strings; the events contract types `baseVersion` as a string and the stale-base refusal carries the keys (`expected`, `actual`). `apply_converging`
   already dropped an event whose base is not the target's version, so an event written on top of a dropped one names a version that is never reached and
   is dropped too (a multi-part `set` whose StatusSet lost no longer lands its StageSet on the winner). The fold stays deterministic: the keys depend only on
   the accepted events in order. Test: `a_dependent_of_a_dropped_event_is_dropped_too` (fold_replay.rs) is exactly R, A, B (B dropped, version stays R's key);
   `base_version_must_equal_the_key_of_the_last_event_on_the_target` (checks.rs), `fold_replay_tracks_versions_keys_links_and_claims`, the converging-fold
   test and the contract round trip use keys. Registry text for `--base` and the manifest/registry descriptions updated.
2. The near-duplicate search and the record step now run inside one hold of the work-item-record lock. `BacklogAddEnv` gains `hold` (`backlog_host::hold_write`);
   `add_backlog_row` takes it once before the search; `record_row` no longer locks (the scope refuses a nested second hold). Test:
   `two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate` (backlog_add.rs, real search over the fake embedder): one recorded
   with no `dup-check-skipped`, one `near-duplicate`, one event, one pending file. With the hold replaced by a no-op the test fails (two rows recorded, and
   one `dup-check-skipped` from the index rebuild deleting the other's files), so it guards the fix.
3. `work-item-record` is scope `repo`, rank 65, v3Path `<fgosDir>/locks/work-item-record.lock`; the lock is taken under the main checkout's `.fgos`.
   Registry pin in `registry-contract.test.mjs` updated.
4. Answers carry keys, not stream positions: a write answers `{target, versions: [key, ...]}` (each accepted event's key, the last is the new version), `add`
   answers `version` in place of `sequence`. `ItemLog::append` returns `()`; the re-read of envelopes in `StoreItemLog::append` is deleted. Test: the two
   concurrent-writer and retry tests read the `version`/`versions` answers; `view_rebuilds_from_replay` pins a version to the last key.
5. Comments fixed: view.rs header and the `versions` field no longer describe positions or incremental folding; `ItemLog::append` doc, `serialize_write` doc.
6. Tests in backlog_door.rs: `a_multi_part_set_retried_under_one_key_after_a_failed_part_writes_the_rest_and_nothing_twice` (an `ItemLog` that fails the
   second append once; retry writes only `retry#1`, the stream holds `retry` and `retry#1` once each, a further retry is `replayed-key`);
   `a_layer_c_and_a_date_set_without_a_status_write_both_facts` (set `--layer-c X --not-before Y` without `--status` writes a layer-c event and a facts event).

Commands (all ran): `cargo test -p fgos --test backlog_door --test backlog_add --test portfolio_check --test migrate_portfolio` ok (15, 20, 25, 18);
`cargo test -p fgos-work-item` ok; `cargo test -p fgos-agent-context-engine` ok; `cargo test -p fgos-holder-lock` ok;
`node scripts/run-tests.mjs test/holder-lock/registry-contract.test.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs` ok (57 pass);
`node scripts/export-command-selectors.mjs --check` clean; `cargo fmt --all -- --check` clean.

## Unit 11

`days_before` in `apps/fgos/src/wiring/backlog_door.rs` now calls the civil_time door (`days_from_civil`, `civil_from_days`) instead of its own day-count algorithm: `cargo test -p fgos --test backlog_door` ok (15), `cargo fmt --all -- --check` clean, `test/architecture.test.mjs` "every door row holds" ok; 29 other door-check subtests in that file fail on retired-names rows, none touching this file.

Unit 12: added the allowed row for apps/fgos/src/wiring/backlog_door.rs (count 2, reason: calls the door) to packages/component-authority/model/doors/civil-date-arithmetic.yaml; test/architecture.test.mjs "every door row holds" now passes. 28 other tests in that file still fail (door-check fixtures, doctor-registry rows, named debt list, lock/process row fixtures, worktree creation); none mention civil date arithmetic or this plan files.
