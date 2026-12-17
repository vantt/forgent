---
title: "Coding pack (fgos-coding) and component-authority moved into it"
description: "Add the coding domain pack (domains/coding/pack.yaml + binary fgos-coding, its own workspace member), route `fgos coding <verb>` to it through one prefix route, and move component-authority whole into it so `fgos` no longer compiles it."
status: done
priority: P1
effort: 18h
branch: plan/coding-pack-impl
tags: [refactor, infra, domain-pack]
blockedBy: []   # re-plan 261217: harden-next-round, Plan 1 (261215-1220) and semantic-search-space are on main
blocks: []
source:
  - p-pijhji3bbt
created: 2026-12-15
---

# Coding pack (`fgos-coding`) and component-authority moved into it

Decisions: `plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md` (owner, 2026-12-15) plus the
orchestrator's settled list. This is "Plan 2". Plan 1 (`plans/261215-1220-land-trunk-transaction-only/`, land reduced
to the trunk transaction) and Plan 3 (test selector into the pack, `fgos coding verify`) are out of scope.

Process: AgentKit plan (no fgOS plan-v1 ceremony, no backlog rows, no question store), per the owner's speed order.

## Re-plan 261217 (against origin/main `e0263f1aaf`)

Every blocker is on main: harden-next-round (no Node under `src/`/`bin/`; Rust `fgos` is the only door), Plan 1
(`261215-1220`, status done), semantic-search-space (its phase 7 ran), workflow-chaining and work-pull. Read against
`git log --oneline -60 origin/main` and the code. What changed (each phase file carries a "Re-plan 261217" block):

- **One implementer, one worktree, sequential.** Waves and per-phase worktrees are dropped (Plan 1 has landed, so
  its collisions are gone). Commit order 1, 3, 4, 5, 7, then 2+6+8 as one commit (the crate move, the host route and
  the verb data are one compile unit for `apps/fgos`), 9, 10. Branch `plan/coding-pack-impl`.
- **No `route_kind` field any more.** Harden removed it from `command-routes.json` (every row is native or `hook`).
  The pack row is a row with `pack: "coding"` and no `operation_id`; `routing::decide` answers `Lane::Pack` for it.
  AC11's "`domain-pack` route row" means that row shape.
- **No spawn code to extract (phase 6).** `legacy_exec.rs` is only the payload locator now (no legacy lane, no
  recursion guard). `child_exec.rs` is dropped; `pack_exec.rs` holds the small spawn (env `FGOS_HOST_BIN`, pinned
  state root, stdio inherited, exit passed through). `Payload` keeps the verified manifest's `entries.packs`.
- **Phase 8 shrinks.** Gone with Node: `src/cli/command-registry.mjs`, `src/report/decision-index.mjs`,
  `test/cli/subcommand-flag-drift.test.mjs`, the native/Node split of `test/helpers/cli-entry.mjs`. Left: the two
  verb JSON files, `scripts/explain-command-route.mjs` (+ its test), `scripts/plan-contract-check.mjs` (+ test),
  `test/architecture.test.mjs`, the fixture strings of `packages/execution/engine/tests/confinement_policy.rs`.
- **New host users of the crate since the plan was written.** (a) `wiring/knowledge_views.rs` (`fgos decision-index`,
  native since harden) reads the model for scope holders: it now asks the pack (`coding authority model --json`)
  through `pack_exec`; a host without the coding pack keeps the paths as written (a core verb works without a domain
  pack). Owned by phase 6. (b) `locate` asks search space `authority` (`fgos_semantic_search`, feature `index`):
  decided here, `fgos-coding` links `fgos-semantic-search` with `index` (parity of `locate`; the crate is a low-tier
  kernel), and the meaning wiring moves with `verb.rs`. (c) The question-store reach-in is
  `questions::HostLogOpener`, replaced by the host call as planned.
- **More users of `event_store_clone.rs`:** `apps/fgos/tests/backlog_checkpoint.rs` (`#[path]`) and the wiring
  modules `knowledge.rs`, `session_write_publish.rs` join the phase 7 list.
- **The payload root is `share/fgos/`** (manifest v2 content payload), not `libexec/legacy-node/`.
- **Host steps are not run here** (no `fgos land`, no `fgos backlog`, no release): phase 10 and the closing report list
  them with exact argv. AC3-live, AC9's `fgos release check --worktree` and the rollout stay with the landing session.
- AC changes: the AC4/AC10 grep path lists drop `src` (gone). AC11 drops the deleted Node drift test and keeps
  `test/cli/fgos-manifest.test.mjs` (every manifest command has a route) green. Every other AC is unchanged.

## After semantic-search-space (resolved 261217: see Re-plan)

Owner order, 2026-12-15: `plans/261210-1810-semantic-search-space/` lands first; this plan moves authority afterwards.
Re-read these three points against main once that plan has landed, before this plan goes further:

- **More to move.** If its phase 7 ran (its phase 1 measure concluded "keep"), `packages/component-authority/rust/`
  holds a rank merge for component rows and `apps/fgos/src/wiring/authority.rs` opens search space `authority` and
  hands the ranks to that merge. Both belong to the move list here.
- **What `fgos-coding` links.** `authority locate` by meaning needs `fgos-semantic-search` with feature `index` (pkm
  and ONNX Runtime) in the binary that answers it. Decide here: `fgos-coding` links it (a much larger binary; the
  crate is a low-tier kernel, so the tier rule holds) or the pack's locate stays on the text rank.
- **Shared file.** That plan rewrites the row-search part of `apps/fgos/src/wiring/portfolio.rs` (its phases 4 and
  6); the `area` change of this plan is written against the file as that plan leaves it.

## Outcome

- `domains/coding/` keeps its data and gains `pack.yaml` (manifest: name, version, binary, verbs with help and flags,
  head-permission rows) and `rust/` = crate `fgos-coding` building binary `fgos-coding`, a separate workspace member.
  `apps/fgos` does not depend on it; it depends only on low-tier core crates.
- One prefix route row `coding` (`route_kind: domain-pack`) in `command-routes.json`. The host resolves the pack binary
  from the activated release manifest (`entries.packs.coding`, digest-verified), reads `domains/coding/pack.yaml` from
  the running payload (decision 79 Q4 a), refuses an unknown verb by name, then execs the binary with the rest of argv.
  Help (`fgos --help coding ...`) and permissions (`fgos can-i`, head forwarding) read `pack.yaml`. The coding pack
  declares no permission rows (a head's call keeps running in its own cage, as today; Q1).
- component-authority (crate ~7k src lines + 4.3k test lines, plus `apps/fgos/src/wiring/authority*.rs` ~1.6k lines)
  lives in `domains/coding/rust/`; `fgos authority …` is `fgos coding authority …`; the old verb, route, operation and
  provider are deleted (no alias). The three core users stop importing it.

## Measured facts (verified 2026-12-15 against main `d74b0e41e6`; re-read against the harden end state, see next section)

- Importers of `fgos_component_authority`: `apps/fgos/src/wiring/{authority,authority_git,authority_score}.rs`,
  `context_engine/owners.rs`, `portfolio.rs`, `supervision.rs` (fast lane, line ~5275), `apps/fgos/tests/authority.rs`.
  `packages/supervision/rust/src/fast_lane.rs` does **not** import it: it gets a `&[String]` of component ids.
- The fast lane does **not** turn `area` into paths or a footprint (brief premise corrected): it only checks
  `area ∈ components` (`fast_lane::check`, refusal `row-area-not-a-component`) and prints `{area}` in the plan text;
  the footprint starts at `plans/<dir>/**` and the lead widens it. So no pack call is needed: the check is retired.
- The authority wiring reaches apps/fgos internals: the question store (`wiring/questions.rs` `HostLogOpener` over
  `identity_log`), backlog rows (`portfolio::backlog_row_ids`, `open_row_areas`), the event-store clone
  (`wiring/event_store_clone.rs`, 137 lines, 8 apps/fgos users) and the `fgos.v1` envelope
  (`apps/fgos/src/cli_presenter.rs::wrap_envelope`). A separate binary needs these from lower layers or host verbs.
- The head grant table is `packages/session-host/contracts/head-permissions.v1.json`, compiled into
  `fgos_session_host::permissions` (`include_str!`); `src/session-host/head-grants.mjs` is only the cage-size port.
  No row names `authority` today. An argv with no row is **not** `ask`: `confined_head_call` returns `None`
  (`apps/fgos/src/routing.rs:883` on the harden tree, `route_of(&words)?`) and the call runs locally inside the
  head's cage, on the head's own branch. A row turns it into a forward to the supervisor (Rust
  `packages/run-supervisor/rust/src/head_request.rs`, `can_i` at `:2044` through `fgos_session_host::forwarder`),
  which runs it on the main checkout with a 60 s timeout (`VERB_TIMEOUT`) and a 65 536-byte stdout cap (red team RT-1).
- Help is `apps/fgos/src/help.rs` over the embedded `command-manifest.json`. After harden (commit `2a167d7ad7`) the
  manifest and `command-routes.json` are **hand-edited data** owned by host-runtime: `scripts/export-command-selectors.mjs`
  and `command-route-annotations.json` are deleted, `src/cli/command-registry.mjs` is a 61-line loader over the two
  files (`entryOf` maps `route_kind == "native"` to `native: true`), and the route/manifest invariants are unit tests
  in `routing.rs` (`every_native_flag_list_is_the_manifest_parameters_…`, `every_route_declares_its_store_its_owner_…`,
  which panics on a `route_kind` other than `native`/`legacy-cli`) and `help.rs` (manifest names == route selectors).
- `legacy_exec.rs` resolves and verifies the active release once per process (`resolve_payload`), spawns with stdio
  inherited, forwards signals and records the lifecycle. ExternalProcess (`packages/host-runtime/rust/src/providers/external_process/`)
  is JSON-RPC over 4-byte-framed stdio with per-operation contracts, built for independently installed plugins.
- The release already ships a second binary the same way the pack needs: `entries.fgctl` (release-relative path whose
  digest is its `files[]` entry; `ReleaseManifest::fgctl_file`).
- `package.json` `files` ships `domains` whole into the Node payload; the source-payload rule
  (`packages/distribution/rust/src/source_payload.rs`) has no exclusion syntax, so `domains/coding/rust/**` would ship.
- `authority.score-measured` is registered for every Rust reader through `packages/event-store/contracts/consumers.v1.json`
  → `packages/component-authority/contracts/event-streams.v1.json` (embedded by `event-store/build.rs`).
- Model ownership is longest-path-prefix (`check/rules.rs::owner_of`); `domain-scope` is `fromPaths` (`domains/<name>/` = domain).
  `scripts/` is not a coverage root; some components list single script files.

## Route mechanism: exec route, not ExternalProcess

Chosen: a new `route_kind: domain-pack` executed by the host the way it already executes the legacy Node payload
(one shared child-exec door extracted from `legacy_exec.rs`).

Why: the pack is a *packaged extension* (`release-boundaries.md`: owned and shipped by fgOS, same release discipline),
not an independently installed plugin; it ships in the same hash-verified release. ExternalProcess would make the pack
speak framed JSON-RPC with per-operation contracts and make the host re-render text and envelopes, and it is not wired
into production: two new protocol ends for no gain. The exec route keeps routing pure data (`command-routes.json` row +
`pack.yaml`), fails closed before spawning (pack not shipped, manifest missing/invalid, verb/sub/flag unknown, untrusted
checkout: the same invocation doors as a native verb; the binary's digest is checked by the release verification it
already passes as a `files[]` entry),
and reuses the proven spawn/signal/lifecycle code. If a later pack needs a persistent process or isolation, ExternalProcess
remains available behind the same route row (`route_kind` changes, `pack.yaml` stays). `packs.rs` does not reuse
`ExternalManifest`: that type describes a JSON-RPC runtime (`runtime.command`, `provides`, `capabilities`), not CLI
verbs, help and permission rows; sharing it would bend both (red team RT-22, rejected).

## Interface contract (frozen; every phase codes against it)

| Name | Shape | Owner phase |
|---|---|---|
| `fgos_host_runtime::envelope` | `FgosV1Envelope<T>`, `wrap_envelope(&T, Option<String>) -> Result<String,String>`, `compute_data_hash`, `format_iso8601` (moved verbatim from `cli_presenter.rs`) | 1 |
| `fgos_event_store::clone` | `open(dir) -> Result<Option<EventStoreClone>, OpenFault>`, `EventStoreClone::{read_stream, append_after_read}`, `AppendFault` (moved verbatim from `apps/fgos/src/wiring/event_store_clone.rs`) | 1 |
| `fgos_host_runtime::packs` | `PackManifest { name, version, binary, verbs: Vec<serde_json::Value>, permissions: BTreeMap<String, Vec<serde_json::Value>> }`; `load(payload_root, name, personas) -> Result<PackManifest, PackRefusal>` (every shape rule, once: name a lowercase word, ≥2-word row prefix starting `<name>`, known persona, row keys only `prefix|decision|read|refuseFlags`); `entry(verb)`, `has(verb, sub)`, `flags(verb, sub)`; refusal codes `pack-manifest-missing`, `pack-manifest-invalid`, `pack-name-mismatch`, `pack-row-outside-namespace` | 1 |
| `domains/<name>/pack.yaml` | `contract: domain-pack.v1`, `name`, `version`, `binary`, `verbs:` (each entry in the `command-manifest.json` entry shape: `name`, `invoke`, `description`, `subcommands{…parameters,examples}`, `examples`, `guide{changes,prerequisites,exitCodes,next}`), `permissions: { <persona>: [head-permissions row] }`; every row `prefix` starts with `<name> `. Schema `packages/host-runtime/contracts/domain-pack.v1.json` | 1 (schema), 2 (coding file) |
| release manifest | `entries.packs: { "<name>": "bin/fgos-<name>[.exe]" }` (optional; key a lowercase word; path canonical relative with a matching `files[]` entry); `ReleaseManifest::pack_file(name)`, `pack_files()`, both checked in `validate_v1_invariants` | 4 |
| route row | hand-edited in `command-routes.json`: `{"selector":"coding","route_kind":"domain-pack","pack":"coding","owner_path":"domains/coding/pack.yaml","compatibility_tests":["apps/fgos/tests/pack_route.rs"],"store":"none"}` (no `operation_id`, `legacy_payload`, `subcommands`, `*_flags`, `native_subcommands`); plus one hand-edited `command-manifest.json` entry `coding` (no `subcommands`); `CommandRouteDescriptor.pack: Option<String>` | 8 (data), 6 (struct, invariant test) |
| host exec | `Payload` carries the verified manifest; the call passes `invocation_doors::Doors::enter` with a descriptor built from the pack entry (flags, root, trust); argv after `coding` plus `--dir <resolved root>`; env from the shared `host_child_command` (`FGOS_HOST_BIN`, pinned state root, recursion guard set so callbacks are nested); stdio inherited; exit code passed through; lifecycle recorded. Refusals before spawn: `pack-not-shipped`, `pack-manifest-missing`, `pack-manifest-invalid` (exit `precondition`), unknown verb/sub/flag (the doors' usage refusals) | 6 |
| permissions | `fgos_session_host::permissions::install_pack_loader(fn() -> Vec<(String, Result<PackRows, String>)>)`, called as the first statement of `main` (before the `internal` dispatch); lazily read on the table's first use, once per process; pack rows are always `forward`, may not equal, extend or shadow a compiled row; a failed pack denies only its own prefix (`pack-rows-invalid`); no loader or no rows = unmatched argv runs locally in the cage (today) | 3 |
| pack CLI | `fgos-coding authority <locate|model|declare|render|check> [flags] [--dir <root>] [--json]`: flags parsed from the embedded `pack.yaml`; same texts, envelopes, stderr lines and exit codes as today's `fgos authority`; backlog rows read from tracked `plans/backlog/*.md` through `fgos_git` (as today); `declare --approved-by` asks the project's activated host `questions show <id> --dir <root> --json` (falls back to `FGOS_HOST_BIN` only without an activation) → `host-missing` when none | 2 |
| retired | verb `fgos authority`; operation `authority.locate` (catalog + provider); `wiring/authority*.rs`; refusals `area-not-a-component`, `area-model-unreadable` (backlog add and portfolio check), `row-area-not-a-component` (fast lane; replaced by `row-area-missing` for a blank area only), `authority-model-unreadable` (fast lane model load in `wiring/supervision.rs`); score answer field `top[].openRows` and its "open rows:" line (Q3) | 2, 5, 6, 7 |

## How the three core users work afterwards

| User | Today | After | Codes |
|---|---|---|---|
| `portfolio.rs` (backlog add + portfolio check) | `area` must be a component id/alias or `unplaced`; check of open rows too | `area` is a free-text label (still required, default `unplaced` kept). Choosing an area is a pack tool: `fgos coding authority locate "<sentence>"` (doctrine in the secretary skill). No new verb. | `area-not-a-component`, `area-model-unreadable` retired; `key-missing` (area) stays |
| `context_engine/owners.rs` | owners = top-level components + model domains | owners = `core` + the directory names under `components/` and `domains/` of the project (`DirectoryOwners`); the corpus reader's directory check becomes the same set, so an owner always names an existing doctrine home. Today's real owners (`core`, `coding`, `packaging-distribution`) all pass. | `rule-owner-unknown` kept, message says "not core or a components/ or domains/ directory" |
| `supervision.rs` + `fast_lane.rs` | `check(row, plans, components)` refuses an area outside the model | `check(row, plans)`; a non-blank area is printed as before; supervision.rs stops loading the model | `row-area-not-a-component` retired; `row-area-missing` (blank area) added |

## Model data and owners

- The fgOS repo's model **stays** at `packages/component-authority/model/` (config `authority.modelDir` unchanged).
  Why: (1) a `.fgos/…` value is joined through the main checkout (`authority_model_dir.rs`), so a branch could no
  longer see its own model edits in `check --diff`; (2) 46 files cite the path and Plan 1 edits `components.yaml` in
  place; (3) the config key already makes it project data, so the location is cosmetic. See Q2.
- `packages/component-authority/contracts/{event-streams,model}.v1.json` **stay** (red team RT-3): core's event-store
  `build.rs` embeds the event-streams file, so moving it under `domains/` would give core a build edge into the pack
  (against AC2/AC8). They are data the pack reads, beside the model; a later runtime registration can move them (Q5).
- `component-authority`: `stack: T7-domain`, `hexagon: domain` with exceptions (`src/authority/verb.rs` use-case,
  `git.rs`, `score.rs`, `host.rs`, `rows.rs`, `model_dir.rs` infra), paths `domains/coding/rust/src/authority/`, its
  test files, `packages/component-authority/contracts/`,
  `docs/platform/component-authority/`, `packages/component-authority/model/`; domain-scope follows from paths.
- New `coding-pack` (parent `coding-domain`, T7-domain, hexagon entry): `domains/coding/pack.yaml`,
  `domains/coding/rust/` (crate root, `main.rs`, `cli.rs`).
- New `test-tooling` (T9-surface, hexagon entry, orchestration-ring none): `scripts/run-tests.mjs`,
  `scripts/test-affected.mjs`, `scripts/lib/test-{dep-recorder,deps,file-cpu,file-watchdog,git-config-guard,shards}.mjs`;
  mustNotOwn notes Plan 3 moves the selector core into the pack.

## Phases and waves

| Phase | Name | Wave | Depends on | Owned files (summary) |
|---|---|---|---|---|
| 1 | [Shared primitives down](./phase-01-shared-primitives-down.md) | 1 | - | `packages/event-store/rust/src/{clone.rs,lib.rs}`, `packages/host-runtime/rust/src/{envelope.rs,packs.rs,lib.rs}`, `packages/host-runtime/rust/tests/packs.rs`, `packages/host-runtime/contracts/domain-pack.v1.json` |
| 2 | [Pack crate fgos-coding](./phase-02-pack-crate.md) | 1 | 1 (compile) | `domains/coding/rust/**` (moved crate + moved wiring + moved tests), `domains/coding/pack.yaml`, root `Cargo.toml`, `Cargo.lock`, `apps/fgos/Cargo.toml` (dep line), `packages/config/rust/Cargo.toml` (feature comment) |
| 3 | [Permissions read pack rows](./phase-03-permissions-pack-rows.md) | 1 | 1 | `packages/session-host/rust/src/permissions.rs`, `packages/session-host/rust/tests/permissions_packs.rs` (new) |
| 4 | [Distribution, staging, doctor row](./phase-04-distribution-staging-doctor.md) | 1 | - | `packages/distribution/rust/src/{manifest.rs,release_rows.rs}`, distribution tests/goldens, `packages/distribution/contracts/doctor-registry.v1.json` (row text), `scripts/{build-rust-distribution,run-rust-dev-host,run-tests}.mjs`, `scripts/lib/{dev-host-manifest,test-deps}.mjs` (+test), `package.json`, `test/rust-host/{release-tree,dev-host}.test.mjs` |
| 5 | [Owners without the model](./phase-05-owners-fast-lane.md) | 1 | - | `apps/fgos/src/wiring/context_engine/{owners.rs,values.rs}` (+ `context_engine.rs` type name if renamed), `packages/agent-context-engine/rust/src/{check.rs,store.rs}` (text), its contracts + vector (fast lane moved to phase 7: Plan 1 phase 5 edits `fast_lane.rs`) |
| 6 | [Host route, exec, help](./phase-06-host-route-exec-help.md) | 2 | Plan 1 landed, 1, 3 | `apps/fgos/src/{main.rs,routing.rs (incl. its route/manifest invariant tests),help.rs,legacy_exec.rs,cli_projector.rs,child_exec.rs(new),pack_exec.rs(new)}`, `packages/host-runtime/rust/src/catalog.rs`, `apps/fgos/tests/pack_route.rs` (new), `test/rust-host/help-routes.test.mjs` |
| 7 | [Host state users and old paths](./phase-07-host-state-users.md) | 2 | Plan 1 landed, 1, 2, 5 | `apps/fgos/src/wiring/{mod.rs,portfolio.rs,supervision.rs,event_store_clone.rs(delete),identity_log.rs,mailbox_sync.rs,mailbox_body.rs,…callers}`, `apps/fgos/src/cli_presenter.rs`, `packages/supervision/rust/{src,tests}/fast_lane.rs` (from phase 5), `packages/work-item/contracts/backlog-door.v1.json`, `apps/fgos/tests/{backlog_add,portfolio_check,backlog_door_schema,supervision_verbs,backlog_door,session_write_publish,migrate_portfolio,portfolio}.rs` |
| 8 | [Verb data, Node callers](./phase-08-cli-registry-node-callers.md) | 2 | Plan 1 landed, 2 (pack.yaml) | `packages/host-runtime/contracts/command-{routes,manifest}.json` (hand-edited), `src/cli/command-registry.mjs` (loader: `domain-pack` → `native: true`), `scripts/explain-command-route.mjs`, `test/rust-host/command-routes.test.mjs`, `test/cli/subcommand-flag-drift.test.mjs`, `scripts/plan-contract-check.mjs` + `test/scripts/plan-contract-check.test.mjs`, `test/architecture.test.mjs`, `src/report/decision-index.mjs` (+test), `packages/execution/engine/tests/confinement_policy.rs`, `test/helpers/cli-entry.mjs` |
| 9 | [Model, config, doctrine, docs](./phase-09-model-config-doctrine-docs.md) | 2 | Plan 1 landed | `packages/component-authority/model/{components,contracts}.yaml`, `.fgos/config.yaml`, `core/config-{standard,schema}/authority*`, doctrine sources, specs, `changelog.d/…`, regenerated outputs |
| 10 | [Integration](./phase-10-integration.md) | 3 | 1-9 | `packages/git/contracts/mutation-census.v1.json` (regenerated); merge, regenerate, prove, roll out |

Every wave starts only after harden-next-round has landed (see "Rebased on harden-next-round"). Phases 6 and 8
also share one compile unit through data: `routing.rs`/`help.rs` embed the two JSON files phase 8 edits, so phase 6's
route tests run with phase 8 merged (phase 10, or whichever of 6/8 finishes second).
Wave 1 phases own disjoint crates/files and each verifies its own crate alone; `apps/fgos` does not compile between
phase 2 and the wave-2 merge (phase 2 moves the authority wiring out; phases 6 and 7 rewire). Phases 6 and 7 are one
compile unit (`apps/fgos`): coded in parallel on disjoint files against the contract, compiled and tested together as
the first step of phase 10 (or by whichever of the two finishes second, merging the other). No file is in two phases.
Generated files belong to the phase whose sources change them; phase 10 re-runs every generator.

## Order with Plan 1 (file collisions)

Reconciled 2026-12-15 against Plan 1 as rebased onto harden (its phase files of 14:06-14:10). Plan 1 phases: 1 land
crate + `plan_guard.rs`, 2 git/runtime trims, 3 config + plan-contract reader, 4 verb data + head land frame
(`head_relay.rs`, `head_request.rs`) + head permissions, 5 component model/specs/doctrine + fast-lane generator,
6 work-item checkpoint verb, 7 land host wiring (incl. `apps/fgos/src/wiring/head_relay.rs`), 8 integration (two
steps: A code, B config + doctrine after activation). Plan 1 files this plan never edits: `packages/land/**`,
`packages/supervision/rust/src/{lib,portfolio,wake,plan_guard}.rs` and their tests, `packages/git/**`,
`packages/holder-lock/contracts/lock-registry.v1.json`, `packages/distribution/rust/src/targets.rs`,
`packages/config/**` (Plan 2 phase 2 touches only `packages/config/rust/Cargo.toml`'s feature comment, which Plan 1
does not list), `packages/execution/engine/src/confinement/policy/regenerate.rs`, `core/config-{standard,schema}/{land,verify,runner}*`,
`packages/run-supervisor/**` (`head_relay.rs`, `head_request.rs`, contracts, tests), `apps/fgos/src/wiring/head_relay.rs`
+ `apps/fgos/tests/head_relay.rs`, `packages/session-host/{contracts/head-permissions.v1.json,rust/src/release.rs,rust/tests/{permissions,release}.rs}`,
`apps/fgos/src/wiring/{land.rs,land/,backlog_checkpoint.rs,backlog_host.rs,session_write_publish.rs,backlog_door.rs,worktree.rs,doctor/supervision.rs,observe_*.rs,unit_run_host/tests/mod.rs}`.

Every file both plans edit (P1 = Plan 1 phase; P2 = this plan's phase):

| File | P1 | P2 | Overlap | Rule |
|---|---|---|---|---|
| `Cargo.toml` (root `members`) | 1 (add `packages/land/rust`) | 2 (rename member to `domains/coding/rust`) | same array, different entries | P2 ph 2 runs beside; rebase, re-apply by hand if the hunk touches |
| `Cargo.lock` | 8 (regenerated) | 2 (regenerated) | generated | P2 ph 2 runs beside; cargo regenerates after rebase |
| `apps/fgos/Cargo.toml` | 7 (add `fgos-land`) | 2 (drop `fgos-component-authority`) | different lines | P2 ph 2 runs beside; rebase |
| `packages/distribution/contracts/doctor-registry.v1.json` | 7 (delete `land-gates-configured` `:46,:527`) | 4 (`rust-host-binary-present` description) | different rows | P2 ph 4 runs beside; rebase |
| `packages/supervision/rust/src/fast_lane.rs`, `tests/fast_lane.rs` | 5 (generator `:164-224`, its tests, step A) | 7 (was 5: `check` `:59-110`, its test) | same files, different functions | **moved to wave 2**: P2 ph 7 edits after Plan 1 lands |
| `apps/fgos/src/main.rs`, `routing.rs`, `cli_projector.rs` | 7 | 6 | different arms | wave 2, after Plan 1 lands |
| `apps/fgos/src/wiring/mod.rs` | 7 (whole file) | 7 | module lines | wave 2 |
| `apps/fgos/src/wiring/supervision.rs` | 7 | 7 (fast-lane model load) | different functions | wave 2 |
| `apps/fgos/src/wiring/portfolio.rs` | 6 (index generator signature) | 7 (area check) | different functions | wave 2 |
| `packages/work-item/contracts/backlog-door.v1.json` | 6 (verb `checkpoint`) | 7 (`add` refusals) | different entries | wave 2 |
| `apps/fgos/tests/{backlog_add,portfolio_check,backlog_door,session_write_publish,supervision_verbs}.rs` | 6, 7 | 7 | different cases / imports | wave 2 |
| `packages/host-runtime/contracts/command-{manifest,routes}.json` | 4 (land, backlog, supervisor rows) | 8 (authority → coding) | different rows | wave 2 |
| `test/cli/subcommand-flag-drift.test.mjs` | 4 (only if it pins land/backlog) | 8 (NATIVE list) | maybe the same line | wave 2 |
| `scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs` | 3 (`LAND_CONFIG` → `VERIFY_CONFIG` `:695-737`, fast-lane fixture) | 8 (`invokeHost` argv `:429,:442`, assert `:652`) | different lines | wave 2 |
| `packages/execution/engine/tests/confinement_policy.rs` | 3 (`land:` → `verify:` fixtures) | 8 (`fgos authority render` strings) | the same fixture strings | wave 2, edit the post-Plan-1 text |
| `.fgos/config.yaml` | 3 (step A: `release.checks` entry), 8 (step B patch: `land:` → `verify:`) | 9 (`verify.regenerate.run`, `release.checks` authority entry) | `release.checks`, regenerate run | wave 2, after Plan 1's **step B** is on main |
| `packages/component-authority/model/components.yaml` | 5 (`land`, `supervision`, `work-item` rows) | 9 (`component-authority`, new `coding-pack`, `test-tooling`) | different rows | wave 2 |
| `docs/platform/{component-authority,agent-context-engine,supervision}/spec.md`, `docs/reading-map.md` | 5 | 9 | different paragraphs | wave 2 |
| doctrine: `core/skills/_shared/plan-contract.md`, `core/instructions/ready-plan-runs-unattended.md`, `core/skills/{fgos-secretary,fgos-shaping}/SKILL.md`, `domains/coding/skills/{fgos-coding-planning,fgos-coding-implement}/SKILL.md` | 5 (lands in step B) | 9 | different sentences | wave 2, after step B |
| regenerated: `AGENTS.md`, `.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`, `.fgos/instructions/effective/rules.json`, the seven component views | 5 | 9 / 10 | generated | regenerate after rebase |
| `packages/git/contracts/mutation-census.v1.json` | 8 (regenerated) | 10 (regenerated) | generated | regenerate after rebase |

Wave decision:
1. **Wave 1 runs beside Plan 1:** phases 1, 3 and 5 share no file with Plan 1; phase 2 shares only `Cargo.toml`,
   `Cargo.lock`, `apps/fgos/Cargo.toml`; phase 4 shares only `doctor-registry.v1.json`. All four shared files are
   line-disjoint or generated. Wave-1 branches never land alone (one land per plan); they rebase onto main once Plan 1
   has landed, before phase 10 merges them. Phase 3 note: its rule "a pack row may not shadow a compiled row" reads
   the compiled table, which Plan 1 phase 4 grows; the test uses fixture rows, so no file or result depends on it.
2. **Wave 2 starts after Plan 1 lands on main**, and phase 9 after Plan 1's step B (the `verify:` config and the
   doctrine text) is on main. Each wave-1 branch rebases first. The fast-lane check change is now in phase 7 (wave 2),
   so `fast_lane.rs` is never edited by both plans at once.
3. If Plan 1 slips, wave 2 may start on main and Plan 1 rebases instead; the overlap is mechanical in both directions
   except `.fgos/config.yaml` and `components.yaml`, which whoever lands second re-applies by hand.

Plan 3 (`plans/261215-1327-coding-pack-test-and-verify/`) is `blockedBy` this plan and starts after it lands. It
builds on names frozen here, so they do not change in this rebase: crate `fgos-coding` at `domains/coding/rust`,
`src/{main,cli}.rs` with the embedded `pack.yaml` parser, `fgos_host_runtime::{envelope,packs}`, route kind
`domain-pack`, `apps/fgos/src/{child_exec,pack_exec}.rs` (`host_child_command`, `--dir <resolved root>` appended:
Plan 3 phase 6 moves it before a bare `--`), `domains/coding/pack.yaml` with `permissions: {}`, `entries.packs.coding`,
`scripts/lib/test-deps.mjs` knowing `domains/` (Plan 3 later deletes it), the `.fgos/config.yaml` `release.checks`
authority entry (Plan 3 rewrites `release.checks`). Shared files Plan 3 edits after this plan: `pack.yaml`,
`domains/coding/rust/{Cargo.toml,src/{main,cli,lib}.rs}`, `child_exec.rs`, `pack_exec.rs`, `legacy_exec.rs`,
`tests/pack_route.rs`, `scripts/run-tests.mjs`, `.fgos/config.yaml`, `core/instructions/ready-plan-runs-unattended.md`,
`core/skills/_shared/plan-contract.md`. No interleaving: strictly sequential.

## Rebased on harden-next-round (2026-12-15)

**Precondition.** Start only after harden-next-round's two active branches have landed on main ("landed" means
those branches' content, not the plan's parked phases 3h-3k/5d-5r, which may land later and are handled as forward
collisions below; both branches
`plan/harden-next-round-side` at `f618c22ca5` and `plan/harden-next-round` at `115835cb03` when read; union tree
`97403f131f` from `git merge-tree --write-tree`, clean; both branches were still moving while this was written, so
the start-time check below is mandatory). At start, re-run the collision check against main:
`git diff <this plan's validation base> origin/main --stat -- <every path in the phase tables>` and re-read each hit
below; a hit not listed here goes to the lead's report before any phase starts.

**Read.** Merge base `b7c0fa4f77` → union: 809 files. Commits read for this plan's paths: `2a167d7ad7` (verb manifest
and route table hand-edited, generator deleted), `e85454da6c`/`6d5525eda9`/`e63757a9c7` (head relay verbs native,
head-request in Rust), `2f4f0149c8`/`b607528d4a`/`d8f0ebf486` (session verbs native, `routing.rs` frames),
`b06caf4938`/`3986670b54`/`f46d942c4a` (workflow native: `wiring/workflow.rs`, catalog `workflow.read`),
`52df1aebf9` (plan-lint native), `39e0dc3db9` (tooling to `scripts/lib/`), `f3a022657e` (store entry names),
`3e784ff4b7` (gateway runner endpoints deleted), `8f21b7efe7` (D-ADR0093: decision 78 deletes Work),
`f9f14f5709` (coding skills off Work verbs, `fgos-coding-driving` retired), `115835cb03` (3g: Workflow bindings
doctor rows in Rust), `2ba3c9cecb` (dead references repointed, model drops deleted paths). Harden plan's parked phases
3h-3k and 5d-5r were read for forward collisions (below).

**Unchanged by harden (moves stay valid):** `packages/component-authority/rust/**`, `apps/fgos/src/wiring/authority*.rs`,
`wiring/{portfolio,event_store_clone,identity_log,mailbox_sync,mailbox_body,context_engine/*}.rs`, `cli_presenter.rs`,
`legacy_exec.rs`, `invocation_doors.rs`, `packages/supervision/rust/src/fast_lane.rs`, `packages/agent-context-engine/**`,
`packages/distribution/rust/src/{manifest,release_rows,source_payload}.rs`, `scripts/{run-rust-dev-host,run-tests}.mjs`,
`scripts/lib/{dev-host-manifest,test-deps}.mjs`, `packages/session-host/contracts/head-permissions.v1.json`,
`packages/work-item/contracts/backlog-door.v1.json`, the authority process tests. The `event_store_clone` user set is the
same; the `fgos_component_authority` importer set is the same.

| Harden change | Collides with | Change made here |
|---|---|---|
| Verb manifest + route table hand-edited; `export-command-selectors.mjs`, `command-route-annotations.json` deleted; `command-registry.mjs` is a loader (`2a167d7ad7`) | phase 8 (registry entry, generator, annotations), phase 2 (help text source), phase 10 step 2 | Phase 8 rewritten: edit the two JSON files by hand; loader maps `domain-pack` → `native: true`; generator refusal replaced by a `routing.rs` invariant (phase 6). Phase 2 moves the help text from the manifest's `authority` entry (`command-manifest.json:1010-1190`). Generator steps dropped from phases 8 and 10. |
| Route/manifest invariants are `routing.rs`/`help.rs` unit tests; `every_route_declares_…` panics on an unknown `route_kind`; `command-routes.test.mjs` is now 75 lines of `explain-command-route` cases | phase 6 (owns `routing.rs`), phase 8 (owned the route-table test) | Owning proof of the `coding` row moves to phase 6: extend `every_route_declares_…` with a `domain-pack` arm. Phase 8 keeps `command-routes.test.mjs` for `explain-command-route` printing the kind. |
| `fgos-manifest.test.mjs` demands a Node `runVerb` case for every entry with `native !== true`; `subcommand-flag-drift.test.mjs` pins the NATIVE list incl. `authority` | phase 8 | Loader sets `native: true` for `domain-pack`; drift test list loses `authority` (owned by phase 8). |
| `routing.rs` +325 (session frames, workflow/request native subs, `MainCheckoutDeleteGuard` hook); `confined_head_call` `route_of` at `:883`; `authority` row at `:91` | phase 6 | Line citations updated; additive, no semantic overlap. |
| `main.rs` +38 (internal `session-rotate`, `head-relay`, `head-ticket`; providers); authority descriptor `:214`, provider `:477`, internal dispatch `:235-372` (run-supervisor routes incl. head-request at `:354-371`), help `:407,:422`, lane match `:646-690` | phase 6 | Citations updated. Loader stays the first statement of `main` (before `internal`), so the run supervisor's head-request process (`internal` → `fgos_run_supervisor::route::main`) sees pack rows. |
| `cli_projector.rs` +18 (authority arm now `:204-206`); `catalog.rs` +57 (authority entry `:671-680`, test `:820`) | phase 6 | Citations updated. |
| Head request in Rust (`head_request.rs` +343; `head_relay.rs`, `head_ticket.rs` new; `src/session-host/head-request.mjs` gone); `permissions.rs` +57 (`head_cage`, `CageRefusal`; `table()`/`rule_of` unchanged) | phase 3 | No file overlap (phase 3 adds `tests/permissions_packs.rs`, not `tests/permissions.rs`, which harden edited). Consumer list now names `head_request.rs:2044`. |
| `wiring/supervision.rs` +393; fast-lane model load now `:5399-5407` | phase 7 | Citation updated; also retires `authority-model-unreadable` there. `supervision_verbs.rs` `seed_authority_model` now `:1021`, call `:1058`. |
| `package.json` `files` adds the two verb JSON files (same array phase 4 rewrites) | phase 4 | Phase 4 keeps them; `domains` still shipped whole (no harden change to `domains/` layout). |
| `release-binary-path.mjs`, `release-targets.mjs` moved to `scripts/lib/` (`39e0dc3db9`) | phase 4 | Citations updated. |
| `.fgos/config.yaml`: regenerate chain lost `export-command-selectors`; `land.gates` unchanged (Plan 1 retires it) | phase 9, 10 | Phase 9 edits the post-Plan-1 `verify.regenerate.run`. With `runner.confinement.regenerateChain: true` (main `4745976c30`) confined write seats run that exact string, so the pack lane must work from a confined seat (phase 6 test, phase 10 step 4). |
| `components.yaml` −55 lines (`coding-domain` now `:1557`), `contracts.yaml`, 32 door files | phase 9 | Citations updated; doors `parse-cli-arguments`, `decide-the-lane-of-an-invocation`, `render-cli-help-from-the-manifest` are judged by `check --all` against phases 2, 6, 8 code (no own `--` parsing in the pack). |
| `packages/workflow/contracts/propose/propose.v1.json` (recorded vectors) holds `apps/fgos/src/wiring/event_store_clone.rs` and `packages/component-authority/rust/**` as classifier input strings | AC4, AC10 greps | Greps exclude `packages/workflow/contracts/propose/` (recorded data, not callers). |
| Doctrine: `domains/coding/skills/**` and `task-specs` rewritten off Work verbs; `fgos-coding-driving` retired | phase 9 | Phase 9 edits the post-harden text; same 35 citing files as on main. |
| Doctor registry (Workflow rows, 3d/3g); `rust-host-binary-present` unchanged | phase 4 | Different rows; mechanical. |

**Forward collisions with harden's parked phases** (not landed; whoever lands second rebases):
- 5p deletes `bin/fgos.mjs` and `src/` (incl. `src/cli/command-registry.mjs`, `src/report/decision-index.mjs`):
  phase 8's loader line and caller edits vanish with them; nothing of this plan depends on them surviving.
- 5q (release without Node) shrinks `legacy_exec.rs` to a payload locator, drops the legacy lane and turns
  `components.legacyNode` into a content payload `{root,digest}`: phase 6 already puts spawn/signal/lifecycle in
  `child_exec.rs` and the pack lane never goes through `Lane::Legacy`, so 5q deletes only the Node caller. The pack
  reads `domains/coding/pack.yaml` from the payload root, which 5q keeps as the content payload (Q10).
- 5d-5n delete Work verbs and many manifest/route rows: same two JSON files as phase 8, different rows.

## Acceptance criteria

- [core] AC1 `fgos` no longer compiles authority: `cargo tree -p fgos -e normal,build,dev --prefix none | grep -E '^fgos-(component-authority|coding) '`
  prints nothing; `packages/component-authority/rust/` does not exist; workspace has member `domains/coding/rust`.
- [core] AC2 a pack change does not rebuild fgos: after `cargo build -p fgos -p fgos-coding`, `touch domains/coding/rust/src/lib.rs`
  then `cargo build -p fgos -p fgos-coding -v 2>&1 | grep -E 'Running `.*--crate-name fgos ' ` prints nothing while
  `--crate-name fgos_coding` appears.
- [core] AC3 `fgos coding authority check --diff <base>` runs through an activated release: owning e2e proof in
  `test/rust-host/release-tree.test.mjs` (staged + activated fixture: `coding authority model --json` and
  `coding authority check --diff HEAD` answer `authority: active`); phase-10 run through `npm run fgos:dev`.
- [core][live-proof: lead of this plan] AC3-live after rollout: plain `fgos coding authority check --diff origin/main`
  and `fgos release check` on main green for the authority entry; recorded as one follow-up line in the closing report.
- [core] AC4 `fgos authority …` is gone: unknown-verb usage refusal; `git grep -nE 'fgos authority|"authority"\s*:\s*\{|authority\.locate|wiring::authority|fgos_component_authority' -- apps packages src scripts core domains test docs/platform docs/how-to .fgos/config.yaml ':!packages/workflow/contracts/propose/'`
  prints nothing outside decision-history paragraphs, `docs/platform/proposals/` and `CHANGELOG.md` (the excluded
  propose vectors are recorded classifier inputs, not callers). This includes the pack's own user-facing strings
  (`render.rs` view marker, `verb.rs` repair hints): they name `fgos coding authority render`.
- [core] AC5 help and permissions read `pack.yaml`: `fgos --help coding`, `fgos --help coding authority check` and
  `fgos coding authority check --help` render the pack's entries; `FGOS_HEAD_PERSONA=planner fgos can-i coding authority locate x`
  answers from the head table (the coding pack ships no rows: `no row`, local run, as today); a fixture pack's row is
  answered by `can-i` and by a head-request process (owning proofs: `apps/fgos/tests/pack_route.rs`, `help.rs` unit
  tests, `tests/permissions_packs.rs`).
- [core] AC6 `fgos backlog add` accepts any `area` text; `fgos supervisor fast-lane` takes a row whose area names no
  component and refuses a blank area `row-area-missing`; a rule unit under `domains/coding/instructions/` with `owner: coding` compiles and `owner: nope` is refused.
- [core] AC7 doctor row `rust-host-binary-present` passes on a staged release and fails naming the pack when its
  binary is missing or not executable; a release whose pack digest differs is refused by release verification
  (distribution crate tests).
- [core] AC8 `fgos coding authority check --all` (dev host) shows no new violation: no core → pack edge
  (domain-scope), new components placed, `scripts/run-tests.mjs`, `test-affected.mjs`, `scripts/lib/test-*.mjs` owned.
- [core] AC9 `node scripts/test-affected.mjs run --base <branch point>` green and `fgos release check --worktree <integration worktree>`
  no new red against the branch point, except the `release.checks` authority entry, which needs the new host (Q4).
- [core] AC10 L10: no twin paths: `apps/fgos/src/wiring/event_store_clone.rs` and the envelope code in
  `cli_presenter.rs` are deleted, every caller imports the moved modules.
- [core] AC11 the verb data agree after the hand edit: `cargo test -p fgos --bin fgos -- routing:: help::` green with a
  `coding` manifest entry and `domain-pack` route row (the invariant tests accept `domain-pack` only with `pack`,
  an existing `owner_path` `domains/<pack>/pack.yaml` and no `operation_id`/`legacy_payload`/flag lists), and
  `node scripts/run-tests.mjs test/cli/fgos-manifest.test.mjs test/cli/subcommand-flag-drift.test.mjs` green (the
  loader reports `coding` as `native: true`, so the Node payload neither dispatches nor serves it).

## Risks

| Risk | Mitigation |
|---|---|
| Bootstrap window: main's config says `fgos coding authority …` while the activated release lacks the route | Land, then immediately build+stage+`fgctl upgrade` by hand (not `release run`, whose checks need the new verb), then tell in-flight branches to rebase (phase 10 step 8b); Plan 1 has already removed authority from land, so lands keep working; only `verify.regenerate` and `release check` fail in the window, with an unknown-verb refusal naming `coding` |
| Pack Rust sources shipped in the Node payload | Phase 4 lists `domains/*` entries explicitly in `package.json` `files` and proves `domains/coding/rust/` absent from the payload |
| A pack row forwarded to the supervisor runs on the main checkout, not the head's branch, and big answers hit the 60 KB cap | The coding pack declares no rows (Q1); for future packs the loader runs before the `internal` dispatch, rows are `forward`-only and cannot shadow core rows; a supervisor keeps its start release's rows until restart (recorded limitation) |
| Envelope / exit-code drift between host and pack | Envelope moved (not copied) to host-runtime; moved tests keep asserting the same envelopes and exit codes |
| Long-lived wave-1 branches rot while Plan 1 lands | Wave-1 phases are small and crate-local; rebase at wave-2 start is mandatory |
| harden-next-round keeps landing on the same files (its parked phases 3h-5r edit the verb data, `routing.rs`, `legacy_exec.rs`, `src/`) | Start-time collision check (section "Rebased on harden-next-round"); phase 6 keeps the spawn door out of `legacy_exec.rs`; verb data edits are row-local |
| A confined write seat runs `verify.regenerate.run` (regenerateChain on since `4745976c30`), which now contains `fgos coding authority render`: the pack lane must run inside a seat's cage | The pack binary sits beside `fgos` in the same release `bin/` the seat already executes, and the host execs it as its own child (no new sandbox read); the confinement allow rule is the exact chain string, rewritten in phase 9 together with the chain (phase 8 updates the fixture strings). After rollout, AC3-live adds one line: the first confined seat's regenerate after activation ran `fgos coding authority render` green |

## Open questions (defaulted; nothing waits on them)

- **Q1 Head grants in `pack.yaml`.** (Rewritten by red team.) Today no row names `authority`, and a call with no row
  runs locally in the head's cage on its own branch. Default: **no rows** (exact parity; `check --diff` keeps judging
  the head's branch; `model --json` (~167 KB) keeps working). Alternative: forward rows for `locate`/`model`, which
  would run them on the main checkout under a 60 KB answer cap: worse, so only if a cage cannot run the pack.
- **Q2 Model location.** Default: stays at `packages/component-authority/model/` (reasons in "Model data and owners").
  Alternative: move to `docs/platform/component-authority/model/` in a later docs-only change (46 citing files).
- **Q3 Score `openRows`.** The score's "open rows per component" needs every open row's `area`; the pack cannot read
  the backlog except through host verbs, none of which lists rows with areas, and `area` is now a free label.
  Default: retire `top[].openRows` and its text line. Alternative: add a backlog list query (new feature; RUL104 asks first).
- **Q4 Bootstrap of the new verb.** Default: closing gate accepts the one expected red (`release.checks` authority entry
  on the old activated host), proven by the dev host and the release-tree e2e; land, then build, stage and
  `fgctl upgrade` by hand at once (`fgos release run` would fail its own checks on the old host), then ask in-flight
  branches to rebase.
  Alternative: activate a release built from the integration worktree before land (shorter red on the branch, but main
  then runs a host whose config text it does not yet carry).
- **Q5 Contract files home.** (Rewritten by red team.) Default: `packages/component-authority/contracts/*.json` stay
  put; core keeps embedding the event-streams file, no core → `domains/` build edge. Alternative (later item): the pack
  registers `authority.score-measured` at runtime (`Registry::load_files`) and the files move under `domains/coding/`;
  needs proof that other readers tolerate an unregistered type.
- **Q6 Order with Plan 1.** Default: wave 1 now, wave 2 after Plan 1 lands. Alternative: whole plan after Plan 1.
- **Q7 Payload listing.** Default: list `domains/coding/*` data entries explicitly in `package.json` `files`.
  Alternative: teach `source_payload.rs` an exclusion (`!domains/*/rust`), a small new mechanism.
- **Q8 New components need approval?** If `fgos coding authority declare --kind component` demands `--approved-by`,
  default: the components are written into `components.yaml` directly in phase 9 and judged by `check --all`
  (the owner settled the move and the pack component on 2026-12-15).
- **Q9 Long-lived run supervisor and pack rows.** The permission table is built once per process; a run supervisor
  that outlives a release upgrade keeps its start release's pack rows. Default: accept and record (the coding pack
  ships no rows; the supervisor restarts on upgrade in practice). Alternative: rebuild the table when the activation
  changes (new mechanism; ask before adding).

- **Q10 Where `pack.yaml` lives once harden 5q ships a release without Node.** Default: unchanged, the host reads
  `<payload root>/domains/<pack>/pack.yaml`; 5q keeps a digest-verified content payload `{root,digest}` that still
  carries `domains/`, so only the field name the host resolves the root through changes (5q's own edit).
  Alternative: embed `pack.yaml` in the pack binary and ask it (`fgos-coding --manifest`): one more spawn per help and
  per permission load; rejected unless 5q drops `domains/` from the payload.
- **Q11 Bootstrap of the pack's own text.** The view marker `render.rs` writes names the verb; changing it to
  `fgos coding authority render` makes `render --check` on main's current views fail until they are re-rendered.
  Default: phase 2 changes the text, phase 10 re-renders all views in the same land (no window on main).

## Validation Log

### Session 1 — 2026-12-15
**Trigger:** `ak-plan validate` pass requested by the orchestrator. The owner cannot be reached, so each question was
answered from the decisions and the code; only genuinely open choices stay in "Open questions" (defaulted).
**Questions asked:** 0 to the owner (8 decision points answered from evidence; the 8 remaining are Q1-Q8 above).

#### Verification Results
- Claims checked: 34 (Full tier, 10 phases)
- Verified: 30 | Failed: 4 (fixed below) | Unverified: 0
- Failures:
  1. `cargo test -p fgos --lib …` in phases 5, 6, 7: `apps/fgos` has no `lib` target (`apps/fgos/src/lib.rs` absent) → `--bin fgos`.
  2. Phase 3 assumed `tests/permissions.rs` might install nothing first; it calls `permissions::decide` with no loader in the
     same process (`packages/session-host/rust/tests/permissions.rs:4-19`), so a `OnceLock` loader needs its own test file → `tests/permissions_packs.rs`.
  3. Phase 2's question-state mapping missed `acked` and `cancelled` (`apps/fgos/src/wiring/authority.rs:344-348`) → exact mapping written.
  4. Phase 7's caller list named `main.rs`; the real `event_store_clone` users are `identity_log.rs`, `mailbox_sync.rs`,
     `mailbox_body.rs`, `supervision.rs`, `mod.rs` (+ `authority_score.rs`, leaving in phase 2).
- Verified (sample): crate names `fgos-{host-runtime,event-store,session-host,distribution,supervision,agent-context-engine,execution-engine}`;
  host-runtime already depends on `fgos-yaml-doc` and `sha2`; event-store already depends on `fgos-git` and `fgos-holder-lock`;
  `isNativeInvocation` (`src/cli/command-registry.mjs:149`) is the Node payload's host-only gate; `entries.fgctl` /
  `fgctl_file` pattern; `consumers.v1.json` embeds the authority contract; `seed_authority_model` used once
  (`supervision_verbs.rs:991`); `help.rs` renderer and `for_verb`; `confined_head_call` reads `permissions::route_of`;
  `backlog show` refuses `unknown-item`; `questions show` states `open|defaulted|answered|acked|cancelled`.

#### Confirmed decisions (answered from evidence)
- Route mechanism: exec route `domain-pack` over a shared child-exec door — ExternalProcess needs framed JSON-RPC on both ends and is unwired.
- Fast lane: retire the area check — it never derived paths (`fast_lane.rs:81-110`).
- Context-engine owners: directories under `components/` and `domains/` — the three owners in use all pass.
- Backlog `area`: free label, `unplaced` default kept; `locate` is the pack tool, no new verb (RUL104).
- Pack reach-ins: envelope and event-store clone move down one layer; questions and backlog through host verbs.
- Config key `authority.modelDir` stays registered in `core/config-*` (install gate).
- Payload must not ship `domains/coding/rust/**` (source-payload rule has no exclusion).

#### Impact on phases
- Phases 2, 3, 5, 6, 7, 8 edited in place (markers `<!-- Updated: Validation Session 1 … -->`).

### Whole-Plan Consistency Sweep
- Searched all plan files for `--lib`, `tests/permissions.rs` ownership, `main.rs` as a clone user, `ModelOwners`, `openRows`:
  no stale claim left; the interface table, phase owned-file lists and ACs agree (each file in exactly one phase:
  `context_engine.rs` → 5, `main.rs` → 6, `mod.rs` → 7, `apps/fgos/Cargo.toml` → 2, `consumers.v1.json` → 2).
- Recommendation: proceed (Failed after fixes: 0).

## Red Team Review

### Session — 2026-12-15
**Reviewers:** 4 (scope and complexity, security, assumptions, failure modes), read-only, code-grounded.
**Findings:** 39 raw, 24 after merging duplicates; 21 accepted, 3 rejected. Each accepted one is folded into the
named file (markers `<!-- Updated: Red Team 2026-12-15 -->`).

| # | Finding | Severity | Disposition | Applied to |
|---|---|---|---|---|
| RT-1 | "No row = ask" was wrong: no row runs locally in the cage; a forward row runs on the main checkout (wrong tree for `check --diff`), 60 s, 60 KB cap (`model --json` ~167 KB), escapes the cage | High | Accept: coding pack ships **no** permission rows (parity) | plan Q1, facts, phase 2 |
| RT-2 | `check --plan --input <path>` via a forward row reads any host path | High | Accept: moot with no rows; pack rows are forward-only and can never shadow core rows | phases 3, 6 |
| RT-3 | Moving the event-streams contract under `domains/` gives core a build edge into the pack (AC2/AC8) | High | Accept: contract files stay at `packages/component-authority/contracts/` | plan, phases 2, 9 |
| RT-4 | Approval gate trusted a caller-set `FGOS_HOST_BIN` (stub host forges answers) | High | Accept: ask the project's activated host; env only without an activation | phase 2 |
| RT-5 | Pack must keep root resolution and stderr/exit parity | High | Accept: host passes `--dir <resolved root>`; pack keeps today's lines and codes | phases 2, 6 |
| RT-6 | `backlog show` reads the event record, not the checked tree's tracked row files (branch-new rows lost) | High | Accept: pack reads tracked `plans/backlog/*.md` through `fgos_git`, as today | phase 2 |
| RT-7 | `fgos_config::provider` needs feature `host-provider`; `fgos-process` missing from deps | High | Accept: both added, feature comment updated | phase 2 |
| RT-8 | Flags in two places (pack.yaml and parser) plus a drift test | Medium | Accept: parser built from the embedded `pack.yaml`; drift test dropped | phase 2 |
| RT-9 | Pack lane skipped the invocation doors (flag check, root, trust refusals, fault record) | Medium | Accept: pack calls pass `Doors::enter` with a descriptor built from the pack entry | phase 6 |
| RT-10 | Pack binary verified three times (release verify, host recheck, doctor digest) | High | Accept: `pack_files()` in `validate_v1_invariants`; one integrity check; doctor checks presence only, in the existing `rust-host-binary-present` row; dev manifest lists the pack in `files[]` | phases 4, 6, AC7 |
| RT-11 | Loader installed after the `internal` dispatch (head-request process misses pack rows); one error blamed all packs | Medium | Accept: first statement of `main`; one result per pack | phases 3, 6 |
| RT-12 | `CARGO_BIN_EXE_fgos` not available in the pack's tests | Medium | Accept: stub for the mapping, one real-binary approval case in `release-tree.test.mjs` | phases 2, 4 |
| RT-13 | `entries.packs` keys and pack rows unchecked (path traversal, one-word or trailing-space prefixes, `policy`/`append` keys, core collisions); validation split across layers | High | Accept: all shape rules in `packs::load`; manifest key rule; permissions only checks collisions with compiled rows | phases 1, 3, 4 |
| RT-14 | Windows `.exe` naming; `.sh` stubs | Medium | Accept: entry uses the real basename; binary compared without `EXE_SUFFIX`; stub tests `#[cfg(unix)]` | phases 4, 6 |
| RT-15 | `test-deps.mjs` ignores `domains/`, so `test-affected` never runs pack tests | High | Accept: phase 4 owns the prefix and artifact mapping | phase 4 |
| RT-16 | `DirectoryOwners` duplicates `names_in` in `context_engine/values.rs` | Medium | Accept: reuse it | phase 5 |
| RT-17 | Dropping the area check lets a blank area print an empty plan field | Medium | Accept: `row-area-missing` for blank only | phase 7 (was 5), AC6 |
| RT-18 | Unowned callers: `cli_projector.rs:194-198`; four `#[path]` tests; `test/helpers/cli-entry.mjs` sends non-native kinds to Node | High | Accept: owned by phases 6, 7, 8; grep guard widened | phases 6, 7, 8 |
| RT-19 | Mutation census pins the moved and deleted files; pre-commit refuses drift | Medium | Accept: phase 10 regenerates it | phase 10 |
| RT-20 | `fgos release run` deadlocks: its checks run on the old host, which lacks the renamed verb | High | Accept: manual stage and `fgctl upgrade` | phase 10, Q4 |
| RT-21 | Bootstrap breaks in-flight branches (`verify.regenerate`, `plan-contract-check`) | High | Accept: no alias (settled); one coordination-help raise listing branches to rebase | phase 10, Risks |
| RT-22 | `packs.rs` duplicates `ExternalManifest` | High | Reject: different contracts (JSON-RPC runtime vs CLI verbs, help and permission rows) | plan Route mechanism |
| RT-23 | `test-tooling` component is out of scope | Medium | Reject: the brief asks for an owner entry now | - |
| RT-24 | Merge into 6 phases (1+3, 5+6+7, 8+9) | Medium | Reject: merges serialize independent crates; 6+7 already compile as one unit in phase 10, and 5 is crate-local | - |
| - | Supervisor keeps stale pack rows across upgrades | Medium | Accept as a recorded limitation (Q9); moot for coding | phase 3, Q9 |
| - | Dev host reads `pack.yaml` from the working tree unverified | Medium | Accept as a note: the dev host is the working tree by design; the activated path reads the verified payload | - |
| - | Plan's line counts off (src ~8.8k, tests ~3.0k) | Low | Accept: effort stays 18h; counts not load-bearing | - |

### Whole-Plan Consistency Sweep (after red team)
- Searched every plan file for `pack-binaries-present`, `pack-binary-unverified`, `domains/coding/contracts`,
  `authority-event-streams`, "is `ask`", `FGOS_HOST_BIN` trust, `consumers.v1.json`, `doctor/packaging.rs`: none stale
  (`pack-binary-unverified` remains only in phase 6 as "no `pack-binary-unverified`").
- Phase table, interface table, ACs and Open questions agree; every file is in exactly one phase
  (`cli_projector.rs` → 6, the four `#[path]` tests → 7, `test/helpers/cli-entry.mjs` → 8, `test-deps.mjs` and
  `dev-host-manifest.mjs` → 4, `values.rs` → 5, census → 10).
- Recommendation: proceed.

## Validation Log — Session 2 (harden rebase, 2026-12-15)

**Trigger:** rebase onto the harden-next-round end state (union tree `97403f131f`). Owner unreachable: no questions
asked; open choices recorded as Q10, Q11 with defaults. **Tier:** Full (10 phases), sampled on the changed claims.

### Verification Results
- Claims checked: 41 (every new or moved citation in plan.md and phases 2, 3, 4, 6, 7, 8, 9, 10)
- Verified: 39 | Failed: 2 (fixed) | Unverified: 0
- Failures fixed: (1) the manifest's `authority` entry ends at `:1190`, not `:1180`; (2) the entry carries a `guide`
  block (`prerequisites` lives inside it), so `pack.yaml`'s verb shape and phase 2 move `guide` too.
- Verified (sample): `routing.rs:35` struct, `:91` authority row, `:171` `Lane`, `:325` `decide`, `:883` `route_of`,
  `:1449` lane test; `main.rs:214,235,354-371,407,422,477,646`; `cli_projector.rs:204-206`; `catalog.rs:672,751,820`;
  `help.rs:53,98,136,379`; `questions.rs:384-394`; `supervision.rs:5399-5407`; `supervision_verbs.rs:1021,1058`;
  `plan-contract-check.mjs:429,442`; its test `:652`; `subcommand-flag-drift.test.mjs:192`; `fgos-manifest.test.mjs:62`;
  `cli-entry.mjs:17-18`; `command-registry.mjs:24,59`; `head_request.rs:2044`, `VERB_TIMEOUT` 60 s, `STDOUT_LIMIT`
  65 536; `explain-command-route.mjs:43-48`; `scripts/lib/release-binary-path.mjs`; `coding-domain` at
  `components.yaml:1557`; door rows `parse-cli-arguments`, `decide-the-lane-of-an-invocation`,
  `render-cli-help-from-the-manifest`; `fgos_host_runtime::activation::activated_host_bin` exists; importer and
  `event_store_clone` user sets equal to main's; files claimed unchanged are byte-identical between main and the union
  except `invocation_doors.rs` (main's Windows guard fix `36133d6591`, noted in phase 6).
- Cargo multi-filter syntax fixed: `cargo test -p fgos --bin fgos -- routing:: help::`.

### Confirmed decisions (from evidence)
- Exec route `domain-pack` still holds: ExternalProcess remains unwired on the harden tree; harden 5q (release without
  Node) removes only the Node caller of the spawn door this plan extracts into `child_exec.rs`.
- No generator: the `coding` row and entry are hand-edited data; their invariants live in `routing.rs` tests (phase 6).
- The Node loader reports `domain-pack` as `native: true` (one line), not a Node handler for `coding`.

### Whole-Plan Consistency Sweep
- Searched every plan file for `export-command-selectors`, `command-route-annotations`, `registry's`, `generated`,
  `:852`, `:211`, `:447`, `1612`, `src/setup/release-`: remaining hits are the harden section, phase 8's "Gone since
  harden" line, the Session 1 log (historical) and unrelated "regenerated" outputs.
- Each file still in exactly one phase (`routing.rs` incl. tests → 6; both verb JSON files → 8; `explain-command-route.mjs`,
  `subcommand-flag-drift.test.mjs`, `plan-contract-check.test.mjs` → 8). Phase 10 merge order now 1,2,3,4,5,7,8,6,9.
- Recommendation: proceed once the precondition holds (Failed after fixes: 0).

## Red Team Review — light pass on the rebase changes (2026-12-15)

One reviewer (assumptions + failure modes), changed parts only.

| # | Finding | Severity | Disposition |
|---|---|---|---|
| RT2-1 | "harden landed" was ambiguous: harden has parked phases 3h-5r that edit the same verb data, `routing.rs`, `legacy_exec.rs`, `src/` | High | Accept: precondition defined as the two branches; parked phases listed as forward collisions |
| RT2-2 | Hand-edited `command-manifest.json` is embedded byte-for-byte and `help.rs` compares its re-serialised form | Medium | Accept: phase 8 keeps the file's formatting; AC11 runs `help::` |
| RT2-3 | Route invariant test panics on an unknown kind: without phase 6's arm, phase 8's data breaks `cargo test -p fgos` | High | Accept: phase 6 owns the arm, phase 10 merges 8 before 6 and runs AC11 |
| RT2-4 | A `domain-pack` entry with `native` unset would make `fgos-manifest.test.mjs` demand a Node handler, and the Node payload would try to serve `coding` | High | Accept: loader maps `domain-pack` → `native: true` (phase 8 req 3) |
| RT2-5 | Changing the view marker text in `render.rs` breaks `render --check` on main's views until re-rendered | Medium | Accept: Q11; phase 10 always re-renders in the same land |
| RT2-6 | `regenerateChain: true` makes confined write seats run `fgos coding authority render` | Medium | Accept: same release `bin/`, host-spawned child; AC3-live line records the first confined run |
| RT2-7 | `fgos --help --json` lists `coding` without the pack's verbs; an agent reading only the top-level JSON no longer sees the authority sub-verbs | Low | Accept as a recorded limitation: `fgos --help coding --json` gives them (phase 6 req 4); widening the top-level JSON would merge pack entries into core help (new mechanism, RUL104) |
| RT2-8 | AC4/AC10 greps hit recorded propose vectors | Low | Accept: excluded by path |

## Plan 1 reconcile (2026-12-15, after Plan 1's harden rebase)

- Wrong claim corrected: "wave 1 shares only `apps/fgos/Cargo.toml` and the doctor registry". Wave 1 also shared
  `packages/supervision/rust/{src,tests}/fast_lane.rs` (Plan 1 phase 5, the plan generator) through this plan's phase 5,
  plus root `Cargo.toml` and `Cargo.lock` (Plan 1 phases 1 and 8) through phase 2.
- Change: the fast-lane check change moved from phase 5 to phase 7 (wave 2), beside its one caller in
  `wiring/supervision.rs`. Phase 5 now shares no file with Plan 1.
- Phase 9 waits for Plan 1's step B (config `verify:` and doctrine), not only for its step-A land.
- Checked as not shared: Plan 1's `plan_guard.rs`, `packages/run-supervisor/rust/src/head_relay.rs`,
  `apps/fgos/src/wiring/head_relay.rs`, `head_request.rs`, `head-permissions.v1.json`, `tests/permissions.rs`
  (this plan's phase 3 adds `tests/permissions_packs.rs` and edits only `permissions.rs`).
- Full list: section "Order with Plan 1 (file collisions)". Each file is still in exactly one phase of this plan.
