# Phase 4 — Verb data, head land frame, release check, head permissions

Wave 1. Depends on nothing (codes against the interface contract). Owner: one implementer.

<!-- Updated: Red Team Session 1 - head land frame moved to phase 3 (it is Node, src/session-host/head-request.mjs); release check keeps restore_regenerated; protectedConfigPaths land->verify; checkpoint grant secretary+supervisor only; routes test verified in phase 8 -->
<!-- Updated: Rebase on harden-next-round 2026-12-15 - head land frame is Rust (run-supervisor head_relay.rs) and moves here from phase 3; verb manifest and route table are hand-edited data (no generator, command-registry.mjs is a loader); --test becomes a retired flag; owning tests named; line cites from the harden end state -->

Starts only after harden-next-round landed. Every cite below is the harden end state (`09063f91f8`/`f46d942c4a`).

## Context Links
- Verb data (hand-edited since harden `2a167d7ad7`; `src/cli/command-registry.mjs` is a 61-line loader over them and
  `scripts/export-command-selectors.mjs` is gone): `packages/host-runtime/contracts/command-manifest.json` (land
  `:3545`, its `test` parameter `:3563`; backlog `:4077`), `packages/host-runtime/contracts/command-routes.json` (land
  `:1053-1075`, backlog `:119`); route fields `docs/platform/host-invocation-routing/contracts/command-route-descriptor.md:43,48`
  (`retired_flags`: the handler refuses each with its own hint); invariants `apps/fgos/src/routing.rs:1347`
  (`every_native_flag_list_is_the_manifest_parameters_with_the_global_and_retired_flags`)
- Head land frame: `packages/run-supervisor/rust/src/head_relay.rs` fn `land` `:267-363` (`exact_keys` with `tests`,
  `--test` per test, lead paths land adds `--footprint` `:350-357`), trait `RelayPorts` `:63-80`; vectors
  `packages/run-supervisor/contracts/head-request-refusals.v1.json` (land vectors `:15-43`), walked by
  `packages/run-supervisor/rust/tests/head_relay.rs` (`Fake` ports `:19-95`, code list `:196-228`)
- `packages/run-supervisor/contracts/head-request.v1.json`: land `:125-138` (`tests`, footprint guard, refusal list),
  `session write` publish text `:101-103` (gates, `land-gate-failed`/`land-gate-missing`)
- `packages/run-supervisor/rust/src/head_request.rs:1188` (`regenerate_command`), `:2511` (`restore_regenerated`),
  `:2552` (`regenerate_in`), `:4096-4102` (callers); tests `packages/run-supervisor/rust/tests/head_request.rs:1516,1683`
- `packages/session-host/rust/src/release.rs:880` (`regenerate_files`), `packages/session-host/rust/tests/release.rs`
- `packages/session-host/contracts/head-permissions.v1.json:11` (`protectedConfigPaths` holds `land`, `release`;
  unchanged by harden), backlog rows `:33-39`; `packages/session-host/rust/tests/permissions.rs:353,549`;
  `packages/session-host/rust/src/forwarder.rs:285-291`

## Overview
Every surface outside the `fgos` crate agrees with the new land: the verb data has no `--test`, the Rust head land
frame forwards no tests and enforces the plan-file guards itself, the release check judges a worktree's tip as
committed, `verify` is protected from a head's config patch, and `fgos backlog checkpoint` is registered and granted.

## Key Insights
- **Head land frame (moved here from phase 3).** `land` keeps `exact_keys(["branch","paths","message"])`, so `tests` is
  `bad-args` by the existing unknown-key rule. A paths land no longer adds `--footprint`; before `start_ticket` it calls
  `ports.plan_file_change(&PlanFileLand::Paths { paths, footprint: lead })`; a lead's or shaper's branch land calls
  `ports.plan_file_change(&PlanFileLand::Branch { branch })` (marker rule) and keeps `--footprint`. A refusal carries the
  guard's code (`footprint-change-refused`, `host-change-refused`, `plan-contract-marker-removed`) and no ticket starts.
  The port is filled by phase 7 (`apps/fgos/src/wiring/head_relay.rs`, through `fgos_supervision::plan_guard` from
  phase 1), so this crate gains no dependency.
- `regenerate_in` regenerates in the check checkout "so a tip whose only drift is what the land door would regenerate is
  judged as it will land" (`head_request.rs:2547-2548`). Land no longer regenerates, so that would hide a stale generated
  file that then lands unchanged: delete `regenerate_in` and `regenerate_command`. Keep `restore_regenerated` (it also
  puts back declared files the *checks* rewrite so the check checkout can be removed), reading
  `verify.regenerate.files`; keep `fgos_session_host::release::regenerate_files` for it.
- `protectedConfigPaths` must protect the new home of the command a confined seat runs (`regenerateChain`, default true
  since `4745976c30`): replace `land` with `verify` (red-team S1, a sandbox escape otherwise). The owning proof already
  exists: `every_command_sensitive_config_key_is_a_protected_config_path` (`permissions.rs:549`) walks
  `core/config-schema/*.schema.yaml` for `x-fgos-sensitivity: command` and fails on an uncovered key; it reads phase 3's
  `verify.schema.yaml`, so it is green on the merged tree (phase 8 step 2), red in this worktree alone by design.
- `backlog checkpoint` lands portfolio-wide renders, so it is granted to `secretary` and `supervisor` only (a `forward`
  row `backlog checkpoint` on each), not to `lead` or the base `head` persona whose `backlog *` rows every persona
  inherits. A lead sets facts with `backlog set`; the supervisor's per-wake checkpoint lands them.
- `--test` becomes a `retired_flags` entry of the land route (the established mechanism for a dropped flag, harden
  `2a167d7ad7`), so the host refuses it with a hint ("verification runs before land; see the coding doctrine") instead
  of the generic unknown-flag text; the handler hint is phase 7's (`land.rs` wiring).
- Direct verb, no ticket frame for `backlog checkpoint`: a paths land is seconds now. If phase 8 measures it above
  ~30 s, that is a follow-up.

## Related Code Files (owned by this phase, exclusively)
- Modify (by hand, no generator): `packages/host-runtime/contracts/command-manifest.json` (land: drop parameter `test`,
  its examples and gate text; backlog: sub-verb `checkpoint` `[--json]`, `access: mutation`; supervisor `widen` text:
  "which the next `fgos backlog checkpoint` writes into plan.md"), `packages/host-runtime/contracts/command-routes.json`
  (land: `retired_flags: ["test"]`, `accepted_flags` in the order the invariant test wants: `dir`, `json`, `help`,
  `test`, then the manifest parameters; backlog: `subcommand_flags.checkpoint: ["dir","json","help"]` and its native
  sub-verb listing). `src/cli/command-registry.mjs` is not edited (loader; harden 5p deletes it).
- Modify: `packages/run-supervisor/rust/src/head_relay.rs` (frame, `RelayPorts::plan_file_change`, `PlanFileLand`),
  `packages/run-supervisor/rust/tests/head_relay.rs` (`Fake::plan_file_change` answers from a fixture key
  `planFileRefuses`; code list gains the three guard codes), `packages/run-supervisor/contracts/head-request-refusals.v1.json`
- Modify: `packages/run-supervisor/contracts/head-request.v1.json` (land: no `tests`; the frame refuses a plan-file
  change itself before any ticket; refusal list adds `host-change-refused`, `plan-contract-marker-removed`; `session
  write` publish text: no gates, no `land-gate-*` codes)
- Modify: `packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`
- Modify: `packages/session-host/rust/src/release.rs` (doc of `regenerate_files` names `verify.regenerate.files`),
  `packages/session-host/rust/tests/release.rs`
- Modify: `packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/tests/permissions.rs`
- Modify: `docs/platform/run-supervisor/spec.md`, `docs/platform/session-host/spec.md`
- Modify (only if, at start, they still exist and pin land flags, land refusal codes or backlog sub-verbs):
  `test/cli/fgos-manifest.test.mjs`, `test/cli/subcommand-flag-drift.test.mjs`, `test/live/head-grant-probe.live.mjs`
  (its land code set `:88` keeps `footprint-change-refused`, which the frame still emits)

## Tests
- Vectors (`head-request-refusals.v1.json`, one proof each, no new test function):
  - change `a land with tests that are not strings` → `a land with tests` (`tests: ["test/a.test.mjs"]`) → `bad-args`;
    retire `a land test path that starts with a dash` (behaviour removed: no tests key);
  - `a lead paths land`: `argv` drops `--footprint ...` and the `--test` pairs;
  - new `a lead paths land that changes its plan's footprint` (`fixture.planFileRefuses: "footprint-change-refused"`),
    `a paths land that changes the host of a running plan` (`host-change-refused`), `a branch land that drops the plan
    contract marker` (`plan-contract-marker-removed`): refused, no ticket file written, the host never run.
  - `every_refusal_code_the_vectors_name_...` lists the three codes.
- Release check: retire `release_check_runs_the_declared_land_regenerate_command_in_the_check_checkout_before_the_checks`
  (`head_request.rs` tests `:1683`, behaviour removed; a stale generated file now shows as a `release.checks` red: the
  routing invariants, census tests). Repoint `the_files_land_regenerate_declares_are_restored_before_a_check_checkout_is_removed_and_one_dirty_elsewhere_is_kept`
  (`:1516`) to `verify.regenerate.files` and rename it `the_files_verify_regenerate_declares_...`.
- `permissions.rs`: no new test for `verify` (owner `every_command_sensitive_config_key_is_a_protected_config_path`);
  extend `the_head_permissions_grant_every_persona_the_backlog_door` (`:353`): `backlog checkpoint` is `Allow`/`Forward`
  for `secretary` and `supervisor`, `Ask` for `head`, `planner`, `shaper`, `lead`.

## Verify
```
cargo test -p fgos-run-supervisor --test head_relay --test head_request
cargo test -p fgos-session-host --test release --test permissions   # the protected-path test is red until phase 3 merges (phase 8 step 2)
```
`RelayPorts` gains a method with no default body (a default `Ok(())` would be a silent bypass), so `apps/fgos`, its
implementer, compiles only with phase 7: the routing invariants (`cargo test -p fgos --lib -- routing::`) and
`test/rust-host/command-routes.test.mjs` run in phase 8 step 2.
