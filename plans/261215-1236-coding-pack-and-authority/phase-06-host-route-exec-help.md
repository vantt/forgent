# Phase 6 — Host route, exec, help

**Re-plan 261217.** There is no legacy spawn code left to extract: `legacy_exec.rs` is only the payload locator
(harden 5q). `child_exec.rs` is dropped; `pack_exec.rs` owns the small spawn (`FGOS_HOST_BIN`, the pinned state root,
stdio inherited, exit code passed through); there is no recursion guard to set. The route table has no `route_kind`:
the `coding` row is recognised by its `pack` field (and no `operation_id`). The pack lane builds a descriptor with
selector `coding <verb>` and per-sub flags from `pack.yaml`, and runs the same `Doors::enter`/`leave`; `check_call`
takes the served sub-commands from such a descriptor's flag table when the selector has no `NATIVE_SUBCOMMANDS` row.
Added: `wiring/knowledge_views.rs` (`fgos decision-index`) asks the pack `coding authority model --json` through
`pack_exec` for scope holders and keeps paths as written when the pack is not shipped.

Wave 2: starts after Plan 1 lands and after rebasing onto that main; needs phases 1 and 3 merged. Shares the
`apps/fgos` compile unit with phase 7 (disjoint files; compiled together, see plan.md).
<!-- Updated: Red Team 2026-12-15 - doors on the pack lane, loader before internal dispatch, verified manifest, env door, cli_projector, Windows (RT-2,9,10,11,13,14) -->

## Context links
Line numbers are the harden end state (union tree `97403f131f`); re-read them on the rebased tree.
- `apps/fgos/src/main.rs:56-60` (authority stdin case), `:214` (`wiring::authority::DESCRIPTOR`), `:235-372`
  (`fgos internal …` dispatch, exits before routing; harden added `session-rotate`, `head-relay`, `head-ticket`, and the
  run-supervisor routes incl. the head-request socket at `:354-371`), `:477` (provider), `:646-690` (lane match: the
  `Lane::Native` arm builds `invocation_doors::Doors::new(route, &call, cli_args, &EventStoreLifecycle)`; the
  `Lane::Legacy` arm calls `legacy_exec::check_recursion_guard` first), `:407,:422` (help)
- `apps/fgos/src/cli_projector.rs:204-206` (`authority.locate` arm calling `wiring::authority`)
- `apps/fgos/src/routing.rs:34-71` (`CommandRouteDescriptor`), `:171` (`Lane`), `:91` (`("authority", AVAILABLE_SUBCOMMANDS)`),
  `:325-355` (`decide`: an unknown `route_kind` falls to `Lane::Legacy`), `:883` (`confined_head_call`: no row →
  local run; row → forward), tests `every_native_flag_list_is_the_manifest_parameters_with_the_global_and_retired_flags`
  and `every_route_declares_its_store_its_owner_and_tests_and_its_native_sub_verbs_are_manifest_sub_verbs`
  (harden `2a167d7ad7`: the route table's invariants, formerly the generator's; the second panics on any
  `route_kind` other than `native`/`legacy-cli`)
- `apps/fgos/src/invocation_doors.rs:213-237` (`nested` from the recursion guard; main `36133d6591` made
  `legacy_exec::RECURSION_GUARD_VAR` visible on Windows builds while the harden branch still has
  `#[cfg(any(unix, test))]` on the import: take main's form at rebase, and keep the guard name reachable from
  `child_exec.rs` on every target, since `host_child_command` sets it for the pack too), `:296-358` (`enter`: `check_call`,
  `resolve_invocation_root`, trust refusals, fault record)
- `apps/fgos/src/legacy_exec.rs:77-97` (`Payload`, `resolve_payload` OnceLock), `:290-311` (`payload_command`: guard,
  `FGOS_HOST_BIN`, state-root pin), `:342` (`execute_legacy_cli`)
- `apps/fgos/src/help.rs` (`top_level` `:53`, `for_verb` `:98`, `verb` `:136`, `render_help_text` `:379` over the
  hand-edited manifest; its test asserts manifest names == route selectors)
- `packages/host-runtime/rust/src/catalog.rs:671-680,820` (`authority.locate` operation + test assertion; the
  description comment at `:751` lists "the authority locate")
- Door rows `check --all` judges this code by: `decide-the-lane-of-an-invocation` (`native_subcommands` read only in
  `routing.rs`), `parse-cli-arguments` (no own `--` token parsing: append `--dir` as two argv elements built by
  value, never by scanning tokens), `render-cli-help-from-the-manifest` (`command-manifest.json` named only in `help.rs`)

## Requirements
1. **One child-exec door.** Split `payload_command` into `host_child_command(program)` (sets `FGOS_HOST_BIN` and the
   pinned state root, sets the recursion guard so callbacks are `nested` and skip lifecycle triggers) and keep the
   spawn/signal/exit/lifecycle code in `apps/fgos/src/child_exec.rs`. `execute_legacy_cli` and `pack_exec` both use
   them; legacy behaviour unchanged. The pack lane itself does **not** refuse when the guard is set (Node code such as
   `decision-index.mjs` calls `fgos coding authority model` from inside a legacy child, as it called the native verb).
2. **Verified manifest.** `Payload` gains the verified `ReleaseManifest` (or its `entries.packs`), so `pack_exec` never
   re-reads `manifest.json` after verification. The pack binary is a `files[]` entry, so `resolve_payload()` already
   hashed or stamp-checked it and confined its path; no second check, no `pack-binary-unverified` (RT-10).
3. **Pack lane.** `routing.rs`: `CommandRouteDescriptor` gains `pack: Option<String>`
   (`#[serde(default, skip_serializing_if = "Option::is_none")]`); `decide`: `route_kind == "domain-pack"` →
   `Lane::Pack { pack }` checked before the legacy fallthrough; `main.rs` gets a `Lane::Pack` arm beside
   `Lane::Native` (never through `Lane::Legacy`, so harden 5q can delete the legacy lane without touching it). `pack_exec.rs`:
   `pack_file(name)` → `pack-not-shipped` when absent; `packs::load(payload.root, name, personas)`; `binary` must equal
   the entry's basename with `std::env::consts::EXE_SUFFIX` stripped. Then build a route descriptor for the call
   (`subcommands: true`, `subcommand_flags` from the pack entry's per-sub `parameters`) and run the existing
   `invocation_doors::Doors::enter` on it: unknown verb/sub/flag refusals and fault records, `--dir` root resolution and
   the untrusted-checkout refusals are the same doors every native verb passes (RT-9). Exec the pack with the argv after
   `coding`, `--dir <resolved root>` appended when the caller gave none, through `host_child_command`; `Doors::leave`
   records the end with the child's exit code.
4. **Help.** `help.rs`: when the verb is a `domain-pack` selector, `fgos --help coding` lists the pack's verbs (name +
   first line of description + `version`), `fgos --help coding <verb> [<sub>]` renders the pack entry with the
   existing renderer (`render_help_text`), `--json` gives the entry. `for_verb` does the same for
   `fgos coding <verb> [<sub>] --help`. A pack that cannot load answers its refusal on stderr, exit 4, never runs the pack.
5. **Permission loader.** First statement of `main`, before the `fgos internal …` dispatch (so the run supervisor's
   head-request process has it too): `fgos_session_host::permissions::install_pack_loader(load_pack_rows)`, where
   `load_pack_rows` resolves the payload and returns one result per pack named in `entries.packs` (RT-11).
6. **Delete authority from the host:** `main.rs` stdin case and the `wiring::authority` descriptor/provider lines;
   `cli_projector.rs` `authority.locate` arm; `routing.rs` `("authority", …)` row; `catalog.rs` `authority.locate`
   entry, its test assertion and its words in the `:751` comment.
6b. **Route-table invariants (owned here since harden).** Extend
   `every_route_declares_its_store_its_owner_and_tests_…` with a `"domain-pack"` arm: `pack` is a lowercase word,
   `owner_path == "domains/<pack>/pack.yaml"` and that file exists (path from `CARGO_MANIFEST_DIR/../..`), no
   `operation_id`, `legacy_payload`, `subcommands`, `accepted_flags`, `subcommand_flags`, `native_subcommands`, and the
   manifest entry of the same name has no `subcommands` (the pack owns them). Any other kind still panics. This
   replaces the generator refusal phase 8 had planned (`domainPack` + `native`). <!-- Updated: harden rebase 2026-12-15 -->
7. `can_i.rs` unchanged (it calls `forwarder::can_i`, which reads the table with pack rows).

## Related code files (owned exclusively)
- Create: `apps/fgos/src/child_exec.rs`, `apps/fgos/src/pack_exec.rs`, `apps/fgos/tests/pack_route.rs`,
  fixtures `apps/fgos/tests/fixtures/pack-release/` (manifest with `entries.packs`, a stub pack, `pack.yaml` with
  fixture permission rows)
- Modify: `apps/fgos/src/main.rs`, `apps/fgos/src/routing.rs` (incl. its `tests` module), `apps/fgos/src/help.rs`, `apps/fgos/src/legacy_exec.rs`,
  `apps/fgos/src/invocation_doors.rs` (only if `Doors` needs a constructor for a built descriptor),
  `apps/fgos/src/cli_projector.rs` (Plan 1 also edits it: rebase first), `packages/host-runtime/rust/src/catalog.rs`,
  `test/rust-host/help-routes.test.mjs`
- Not owned: `wiring/mod.rs`, `Cargo.toml` (phase 7), the two verb data JSON files (phase 8: `routing.rs` and `help.rs`
  embed them, so this phase's route and help tests run with phase 8 merged)

## Tests
- `apps/fgos/tests/pack_route.rs` (new boundary: host → pack), wiring proofs only, over a fixture release whose pack is
  a stub that prints its argv and env as JSON (`#[cfg(unix)]` stub script; the Windows CI job skips this file, RT-14):
  `the_coding_prefix_execs_the_pack_named_by_the_manifest_with_the_rest_of_argv_the_root_and_the_pinned_state_root`,
  `a_pack_not_shipped_or_a_verb_sub_or_flag_the_pack_does_not_declare_is_refused_by_name_before_anything_runs`,
  `an_untrusted_checkout_is_refused_for_a_pack_verb_as_for_a_native_one`,
  `can_i_answers_a_fixture_pack_row_and_a_head_request_process_sees_the_same_row`.
- `help.rs` unit tests (owner of help rendering): `help_for_a_pack_verb_renders_the_pack_entry_with_the_manifest_renderer`.
- `routing.rs` tests: the `domain-pack` arm of `every_route_declares_…` (extended, not new; it owns the route table's
  shape), and a `domain-pack` case in `the_lane_follows_the_route_kind_and_the_first_token_of_a_hook` (extended: it
  owns lane choice).
- `help-routes.test.mjs` (owner of help wiring through the binary): one case for `fgos --help coding authority`.
- Legacy routes: existing legacy-exec tests stay the owners and must stay green unchanged (proves the extraction).

## Verify (after phases 7 and 8 are merged into this worktree)
```bash
cargo test -p fgos --test pack_route
cargo test -p fgos --bin fgos help::   # apps/fgos is bin-only
cargo test -p fgos --bin fgos routing::
cargo test -p fgos-host-runtime --lib catalog
node scripts/run-tests.mjs test/rust-host/help-routes.test.mjs
```

## Done when
- `fgos coding …` passes the same doors as a native verb, then reaches the pack or is refused by name; help and
  can-i read `pack.yaml`; no authority code in the host.
