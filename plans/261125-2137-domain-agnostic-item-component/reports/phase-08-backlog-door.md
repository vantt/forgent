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
