# Phase 3 — Permissions read pack rows

**Re-plan 261217.** Unchanged in substance; line numbers re-read on main.

Wave 1. Depends on phase 1 (`fgos_host_runtime::packs` types; session-host already depends on host-runtime).

## Context links
- `packages/session-host/rust/src/permissions.rs` (`TABLE` include_str, `table()` OnceLock, `rule_of`, `decide`, `route_of`, `rows`, `allowed_verbs`)
- `packages/session-host/rust/src/forwarder.rs:373,416` (`decide` / `can_i` callers; unchanged)
- Consumers after harden (read only, unchanged): `packages/run-supervisor/rust/src/head_request.rs:2044` (the head
  request socket's `can-i`, now Rust; served inside `fgos internal …` → `fgos_run_supervisor::route::main`),
  `apps/fgos/src/routing.rs:883` (`confined_head_call`), `apps/fgos/src/wiring/can_i.rs:73`
- Harden added `head_cage`/`CageRefusal` to `permissions.rs` and edited `tests/permissions.rs`; neither touches
  `table()`/`rule_of`, so the merge point below is unchanged. <!-- Updated: harden rebase 2026-12-15 -->
- `packages/session-host/rust/tests/permissions.rs` (owning test file)

## Overview
Head permission decisions today come only from the compiled table. Packs add their own rows from `pack.yaml`,
without `fgos` being rebuilt when a pack grows. The table stays the single decider; pack rows join it at load.

## Requirements
1. `pub struct PackRows { pack: String, rows: BTreeMap<String /*persona*/, Vec<serde_json::Value>> }` (built from
   `PackManifest.permissions`).
2. `pub fn install_pack_loader(loader: fn() -> Vec<(String /*pack*/, Result<PackRows, String>)>)` (one result per
   pack, so a failure is pinned to its prefix; RT-11): stores the loader in a `OnceLock`;
   a second call is ignored. `table()` calls it once while building: each row goes through `rule_of` and is appended to
   its persona level before inheritance is resolved (so a `head` row reaches every persona, a persona row overrides by
   prefix like a table row).
3. Fail closed: shape rules are `packs::load`'s (phase 1, given the table's personas); this module adds only the
   rule that needs the compiled table: a pack row whose words are a prefix of, equal to, or an extension of a compiled
   row's prefix is refused (a pack can never shadow a core verb; RT-13). A pack whose result is `Err` or breaks that
   rule merges no row and gets a synthetic `{ prefix: "<pack>", decision: deny }` on the base persona with reason
   `pack-rows-invalid: <detail>`. Pack rows always take policy `forward`. The table is built once per process (as
   today); a long-lived run supervisor keeps the rows of the release it started from until it restarts (recorded
   limitation; the coding pack ships no rows, see Q9). <!-- Updated: Red Team 2026-12-15 -->
4. No loader installed (unit tests, other crates) → today's behaviour exactly.
5. `rows()`, `route_of()`, `allowed_verbs()` include pack rows (they read the same table).

## Related code files (owned exclusively)
- Modify: `packages/session-host/rust/src/permissions.rs`
- Create: `packages/session-host/rust/tests/permissions_packs.rs`

## Tests
Pack-row cases (`tests/permissions.rs` stays the owner of compiled-table decisions; the pack merge is a new behaviour):
- `a_pack_row_is_decided_like_a_table_row_and_inherited_by_every_persona_from_the_base` (allow, read, refuseFlags).
- `a_pack_row_that_shadows_or_extends_a_compiled_row_or_a_failed_pack_denies_the_whole_pack_prefix`.
Because the loader is a process-wide `OnceLock` and `tests/permissions.rs` already reads the table with no loader
(verified: its cases call `permissions::decide` directly), the pack cases go into a new file
`tests/permissions_packs.rs` (its own process); its header says why it is a separate file. <!-- Updated: Validation Session 1 - separate test binary is required -->

## Verify
```bash
cargo test -p fgos-session-host --test permissions --test permissions_packs
cargo test -p fgos-session-host
```

## Done when
- Pack rows decide like table rows; invalid pack rows deny their prefix; behaviour without a loader unchanged.
