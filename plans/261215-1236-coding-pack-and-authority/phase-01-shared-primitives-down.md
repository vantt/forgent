# Phase 1 — Shared primitives down

**Re-plan 261217.** Done in one commit with its callers (no twin path at any commit): the envelope moves to
`fgos_host_runtime::envelope` and `cli_presenter.rs` imports it; the clone moves to `fgos_event_store::clone` and its
users (`identity_log`, `mailbox_sync`, `mailbox_body`, `supervision`, `knowledge`, `session_write_publish`,
`authority_score`) and the four `#[path]` test copies (`backlog_add`, `backlog_door`, `backlog_checkpoint`,
`session_write_publish`) switch to it. Added: the call reader `Call` (and `GLOBAL_FLAGS`) moves from `routing.rs` to
`fgos_host_runtime::cli_args`, so the pack parses its argv with the host's reader instead of a copy (door
`parse-cli-arguments`). The envelope vector and serialization tests stay in `cli_presenter.rs`: they pin what the host
prints with its `serde_json` features (`preserve_order`, `arbitrary_precision`), which `fgos-host-runtime` alone lacks.
`packs.rs` also gains `parse(text, …)` (the pack reads its embedded copy) and `subs`/`verb_names`.

Wave 1. Depends on nothing. One implementer. Crates: `fgos-event-store`, `fgos-host-runtime`.

## Context links
- Harden rebase 2026-12-15: every file this phase names is byte-identical on the harden end state (union `97403f131f`); no change.
- `apps/fgos/src/wiring/event_store_clone.rs` (137 lines; uses `fgos_event_store`, `fgos_git`, `fgos_holder_lock`, which `fgos-event-store` already depends on)
- `apps/fgos/src/cli_presenter.rs:14-56` (`FgosV1Envelope`, `format_iso8601`, `compute_data_hash`, `wrap_envelope`)
- `packages/host-runtime/rust/src/providers/external_process/manifest.rs` (style of a fail-closed manifest reader in this crate)
- `packages/session-host/contracts/head-permissions.v1.json` `matching` (row shape the pack's `permissions` reuse)

## Overview
The pack is a separate binary and may use only low-tier crates. Three things it needs live in `apps/fgos` or nowhere
yet: the event-store clone door, the `fgos.v1` envelope, and a reader for `pack.yaml`. Design principle 2: a shared
primitive lives in the lowest layer that needs it. This phase **adds** the new homes; phase 7 deletes the old ones and
moves every caller (the plan lands as one change, so no twin path survives).

## Requirements
1. `packages/event-store/rust/src/clone.rs`: the content of `apps/fgos/src/wiring/event_store_clone.rs`, unchanged in
   behaviour; `pub mod clone;` in `lib.rs`. Its unit tests (if any) move with it.
2. `packages/host-runtime/rust/src/envelope.rs`: `FgosV1Envelope<T>`, `format_iso8601`, `compute_data_hash`,
   `wrap_envelope` moved verbatim (they already use `fgos_host_runtime::civil_time` and `sha2`). `pub mod envelope;`.
   Move the envelope unit tests from `cli_presenter.rs` (those that test only these four items) with it.
3. `packages/host-runtime/rust/src/packs.rs`: `PackManifest`, `PackRefusal { code, detail }`,
   `load(payload_root, name, personas: &[&str])` reading `<payload_root>/domains/<name>/pack.yaml` with `fgos-yaml-doc`.
   All shape rules live here, once (RT-13): `name` is a lowercase word (`[a-z][a-z0-9-]*`, no `/` or `.`; checked
   **before** the path is joined), `contract == "domain-pack.v1"`, `name == <name>` (`pack-name-mismatch`), `binary`
   a single path segment without extension, `verbs[].name` unique lowercase words; every permission row: persona in
   `personas`, prefix split on spaces into at least 2 non-empty words with the first equal to `<name>`, only the keys
   `prefix`, `decision`, `read`, `refuseFlags` (no `policy`, `append`, `args`, `targetAt`) — else
   `pack-row-outside-namespace` / `pack-manifest-invalid`; absent file `pack-manifest-missing`. Helpers `entry(verb)`,
   `has(verb, sub)`, `flags(verb, sub)` (from the sub's `parameters`). <!-- Updated: Red Team 2026-12-15 -->
4. `packages/host-runtime/contracts/domain-pack.v1.json`: JSON schema of the manifest (documentation + the
   pack-side drift test in phase 2 validates `domains/coding/pack.yaml` against it).

## Related code files (owned exclusively)
- Create: `packages/event-store/rust/src/clone.rs`, `packages/host-runtime/rust/src/envelope.rs`,
  `packages/host-runtime/rust/src/packs.rs`, `packages/host-runtime/rust/tests/packs.rs`,
  `packages/host-runtime/contracts/domain-pack.v1.json`, fixtures under `packages/host-runtime/rust/tests/fixtures/packs/`
- Modify: `packages/event-store/rust/src/lib.rs`, `packages/host-runtime/rust/src/lib.rs`

## Tests (one proof per behaviour)
- `tests/packs.rs` (new module, new file allowed): `a_pack_manifest_loads_its_verbs_and_rows_and_each_malformed_one_is_refused_by_name`
  (missing, invalid YAML, wrong contract, name mismatch, a name with `/` or `..`, row outside namespace, a one-word
  or trailing-space prefix, an unknown persona, a forbidden row key, duplicate verb).
- Envelope tests: moved, not rewritten; their titles unchanged. Clone: no new test (behaviour unchanged; its callers'
  tests stay the owners).

## Verify
```bash
cargo test -p fgos-host-runtime --test packs
cargo test -p fgos-host-runtime --lib envelope
cargo test -p fgos-event-store --lib
```

## Done when
- The three modules exist and their tests pass; nothing else in the workspace changed.
