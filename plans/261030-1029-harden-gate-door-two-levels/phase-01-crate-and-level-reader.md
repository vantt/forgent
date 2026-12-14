# Phase 1: Human-gate crate, level reader and `gate-bypass` (move)

Owner decision 55 (3a): the Rust move goes first. A language move with no policy change, proven by the existing
cases. Q1 (a): the legacy `.fgos/gate-bypass.json` fallback goes. Can land alone with phase 2 (drop A).

## Inputs (read first)

- `plan.md` (Outcome, Authority map, Landing); `docs/platform/questions/spec.md` sections 1-3 (the shape this
  component's spec copies: owned decisions, entities, store).
- `packages/work-state/rust/src/lib.rs`: `LEVELS`, `DEFAULT_LEVEL`, `read_shared_level`, `read_legacy_level`,
  `read_gate_bypass_level`, `gate_bypass_level`, `resolve_gate_bypass_show`, `level_for_directory`,
  `GateBypassShowProvider`, `WORK_GATE_BYPASS_SHOW_DESCRIPTOR`, and its `mod tests` (five tests).
- Wiring of the operation `work.gate-bypass.show`: `apps/fgos/src/main.rs` (`register_provider` of
  `fgos_work_state::GateBypassShowProvider`), `packages/host-runtime/rust/src/catalog.rs` (descriptor and the
  `ids.contains` test), `apps/fgos/src/cli_projector.rs` (`"work.gate-bypass.show"` arm and
  `test_project_cli_invocation_for_gate_bypass`), `apps/fgos/src/invocation_doors.rs` (`("gate-bypass",
  LENIENT_READER)` and the reader list test), `apps/fgos-gateway/src/remote_invocation.rs` (the remote-refusal test
  naming the operation), `apps/fgos/tests/cli_tests.rs` (`test_native_gate_bypass_*`,
  `gate_bypass_show_outside_any_project_creates_nothing`), `packages/host-runtime/contracts/command-route-annotations.json`
  (`gate-bypass` operation and owner path).
- `packages/component-authority/model/components.yaml` rows `work-item` (exceptions for
  `packages/work-state/rust/src/lib.rs`) and `questions` (the shape of a component row).

## Footprint

Create: `packages/human-gate/rust/Cargo.toml`, `packages/human-gate/rust/src/lib.rs`,
`packages/human-gate/rust/src/level.rs`, `packages/human-gate/rust/tests/level.rs`,
`docs/platform/human-gate/spec.md` (sections 1-3), `plans/261030-1029-harden-gate-door-two-levels/reports/human-gate-component-row.json`.
Modify: `Cargo.toml` (workspace member), `Cargo.lock`, `packages/work-state/rust/src/lib.rs`,
`packages/work-state/rust/Cargo.toml`, `packages/host-runtime/rust/src/catalog.rs`,
`packages/host-runtime/contracts/command-route-annotations.json`, `packages/host-runtime/contracts/command-routes.json`
and `command-manifest.json` (regenerated only), `apps/fgos/Cargo.toml`, `apps/fgos/src/main.rs`,
`apps/fgos/src/cli_projector.rs`, `apps/fgos/src/invocation_doors.rs`, `apps/fgos-gateway/src/remote_invocation.rs`,
`apps/fgos/tests/cli_tests.rs`, `test/rust-host/command-routes.test.mjs`,
`packages/component-authority/model/components.yaml` (through `fgos authority declare` only).
Delete: `.fgos/gate-bypass.json` (this repository's level is already `standard` in `.fgos/config.yaml`).

## Steps

1. Write the component row to `reports/human-gate-component-row.json` (id `human-gate`, canonical `human-gate`,
   aliases `human gate door`, `cổng người duyệt`, `gate-bypass level`; meaning and summary from plan.md Outcome;
   `hexagon: domain`, `stack: T3-event`, `orchestration-ring: none`; paths `packages/human-gate/`,
   `docs/platform/human-gate/`; exception `packages/human-gate/rust/src/level.rs` hexagon `infra` with the reason
   `reads the effective config and resolves the project root on disk`; owns `gate decision and gate grant`,
   `enforcement at guarded steps`; mustNotOwn `the question record`, `work item status`; spec
   `docs/platform/human-gate/spec.md`; status `live`). Check it with `fgos authority locate "human gate"` (no clash).
   Run the Host step `fgos authority declare --kind component --row <that file> --approved-by <q-id>` once the owner
   has answered; until then go on with the code and leave the declare as the first action of the integration
   phase (13) if still pending.
2. Write `docs/platform/human-gate/spec.md` sections 1-3 (purpose and owned decisions, shared entities: Subject,
   Frame, Ask, Grant, Level; ports) through the documentation write door (`fgos doc locate` first; this is a new
   component spec, L5 question 2). Phase 12 completes it.
3. Create the crate (`fgos-human-gate`, workspace version). Dependencies as today's reader needs them:
   `fgos-config`, `fgos-git` (`invocation_root`), `fgos-host-runtime`, `serde`, `serde_json`, `tokio` (provider).
   Move the level reader, request/outcome types and provider by cut and paste into `src/level.rs`; rename the
   operation `work.gate-bypass.show` to `gate.level.show` (provider id `gate.level.show.builtin`, component class
   `human-gate`, contracts `gate.level.show.request`/`.outcome` 1.0.0).
4. Apply Q1 (a): delete `read_legacy_level` and the `Some((level, false))` legacy branch; the standard's level is
   used when no file sets one. Move the five tests into `tests/level.rs`; the legacy-file test becomes "a legacy
   `.fgos/gate-bypass.json` is ignored" (one case), the rest unchanged.
5. Rewire: `apps/fgos/src/main.rs` registers `fgos_human_gate::level::LevelShowProvider`; update `catalog.rs`,
   `cli_projector.rs`, `invocation_doors.rs`, `remote_invocation.rs`, `cli_tests.rs` to the new operation id; set
   the annotation's `operation_id` to `gate.level.show` and `owner_path` to `packages/human-gate/rust`, then run
   `node scripts/export-command-selectors.mjs` (never hand-edit routes or manifest).
6. Remove the level reader and provider from `packages/work-state/rust/src/lib.rs` and the now-unused
   `fgos-config` / `fgos-git` dependencies of `fgos-work-state` only if nothing else in the crate uses them
   (`cargo check -p fgos-work-state`).
7. Delete `.fgos/gate-bypass.json`.

## Tests

| Retired or moved | Now owned by |
|---|---|
| `packages/work-state/rust/src/lib.rs` tests (`test_descriptor_matches_catalog`, `test_gate_bypass_level_fails_closed`, `..._falls_back_to_the_legacy_file_only_when_no_config_sets_it`, `test_level_never_reads_the_global_directory_as_the_project`, `test_level_is_read_from_the_project_a_subdirectory_belongs_to`, `test_provider_invoke_completed`) | `packages/human-gate/rust/tests/level.rs`; the legacy fallback case is replaced by "legacy file ignored" (Q1 (a) removes the behaviour) |
| none else | `apps/fgos/tests/cli_tests.rs` gate-bypass tests stay the one wiring proof (operation id updated); `test/rust-host/command-routes.test.mjs` stays the route-table proof |

## Verify

```bash
cargo test -p fgos-human-gate
cargo test -p fgos-work-state
cargo test -p fgos --test cli_tests gate_bypass
cargo clippy -p fgos-human-gate -p fgos-work-state -- -D warnings
node scripts/export-command-selectors.mjs --check
node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs
npm run fgos:dev -- gate-bypass --json
```

Pass: all green; the last command prints `data.level` equal to `standard` in this checkout;
`rg -n "work.gate-bypass.show|read_gate_bypass_level|gate-bypass.json" packages apps src` prints nothing.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| An owner-machine workspace holds only the legacy file and drops to `off` | M x L | Fails toward asking; CHANGELOG fragment (phase 12) and the owner guide name `fgos config set gateBypass.level <v>` |
| The renamed operation id breaks a remote caller | L x L | `remote_invocation.rs` test lists the refusal by the new id; no external client names it |
| Declare not yet approved when code is ready | M x L | Code and tests do not need the row; phase 13 runs the declare before the closing gate |

## Rollback

`git revert` of the phase commit restores the reader in `fgos-work-state` and the legacy file. No on-disk format
change.

## Deviations (implementation, 2026-12-14)

- `tokio` is a dev-dependency of `fgos-human-gate` (only the provider test needs a runtime); `fgos-work-state` also
  dropped `fgos-host-runtime` and `tokio`, which only the moved code used. `fgos-git` stays (the event reader uses it).
- The test `test_level_never_reads_the_global_directory_as_the_project` is retired, not moved: with the legacy file
  gone its only observable (a legacy file under the global directory) is never read anywhere, and a global
  `config.yaml` is meant to apply to every project. Root resolution keeps its proof in
  `test_level_is_read_from_the_project_a_subdirectory_belongs_to` (nested repository case) and in `fgos-git`.
- Also edited, outside the listed footprint: `apps/fgos/src/cli_presenter.rs` (downcast of the outcome type) and the
  two `fgos-host-runtime` external-provider tests, whose reserved-`work`-namespace example named the old id (now
  `work.example.show`; the `work` namespace stays reserved, and `gate.level.show` is refused to an external provider
  because a built-in serves it).
- `invocation_doors.rs` needed no change (it keys on the verb `gate-bypass`, not the operation id).
- The pass `rg` still finds `.fgos/gate-bypass.json` in `src/state/gate-bypass.mjs` and the `gate-bypass` registry
  text (phase 2 deletes and corrects them) and in the new "legacy file ignored" test (by design).
- `fgos authority check --diff 74d843425c` reports the committed `packages/human-gate/**` files as `unowned-file`
  (no new layering violation); that is the expected finding while the declare waits for the owner question (Host
  steps; phase 13 runs it). The `work-item` exception for
  `packages/work-state/rust/src/lib.rs` is left for the declare in phase 13 (the file is now re-exports only).
- Step 7 is not done on the branch: `.githooks/pre-commit` refuses any commit that stages a deletion under `.fgos/`
  (tsk-56u guard), and bypassing the hook is not allowed. The file is now dead (never read). Its removal is left to
  the land machine on main (phase 13 or after land: `git rm .fgos/gate-bypass.json` in the main checkout).
- The mutation census (`packages/git/contracts/mutation-census.v1.json`) is regenerated in the phase 2 commit, which
  covers this phase's files too.
- Cargo ran with `CARGO_TARGET_DIR` on tmpfs because the machine disk was full (167 MB free).
