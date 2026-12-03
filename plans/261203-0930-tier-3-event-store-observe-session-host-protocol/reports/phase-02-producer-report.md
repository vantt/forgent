# Phase 02 masking redo: report

## What changed

- **Env variable removed.** `FGOS_SECRETS_DECLARED` and both copied readers (event store, friction) are gone.
- **One function in `fgos-secrets`:** `redaction_for(&Registry, &Resolver) -> RedactionSet` masks every declared secret whose value the Resolver finds (environment, then project file, then global file). It ignores `consumers`: a secret is masked wherever it appears. A declaration with no value adds nothing and fails nothing.
- **The seam** is in `fgos-secrets`, not `fgos-config`:
  - `Registry::from_config_map(&Value) -> (Registry, Vec<skipped names>)` turns `secrets.declarations` into declarations.
  - `project_redaction(root)` and `project_redaction_with(root, env)` read the project's config through `fgos_config::machine::project_snapshot`, then build the Registry and Resolver. `secrets.projectFile`, `secrets.globalFile` and `secrets.sources` are honored.
  - It sits behind the `project-config` feature of `fgos-secrets`.
  - **Why here:** observe's boundary test allows only `fgos-secrets` as a new dependency, and `packages/config/rust/Cargo.toml` is outside my write scope. `fgos-secrets` is the one crate both callers (addon and friction) can reach.
- **One mask string:** `fgos_secrets::MASK`. Observe imports it.
- **Once per opened store:** `open_store` in `packages/git/node-addon/src/event_store.rs` builds the set and keeps it in `EventStore`. It takes the project root from the common dir's parent, only when the dir is named `.git`. `append` calls `append_masked(.., &self.redaction)`.
- **Event store:**
  - `append_masked(layout, registry, request, &RedactionSet)` is the writer door.
  - The payload is masked first, then validated, hashed and stored. Masking can lengthen a string, so the checked payload is the stored one.
  - Object keys are masked too. Two keys that mask to the same text both stay: the later one gets a `#2`, `#3` suffix.
- **Promote** calls the crate-private `append_unmasked`.
- **Friction:**
  - `stamped_detail(detail, &RedactionSet)`; the set is built once per `record` and once per `migrate_to_records`.
  - A key is a credential by whole segment: segments split on non-alphanumerics, and a segment must equal or end with token, password, passwd, secret or apikey. `api` followed by `key` also counts. `authorization`, `credential` and `credentials` must match whole.
  - So `max_tokens`, `input_tokens`, `secretary` and `credentialSource` are left alone.
  - `Basic` counts as a scheme only right after `Authorization:`. `Bearer` still counts anywhere.
- **Other files:** observe boundary test (adds `fgos-secrets` with a reason), a `docs/platform/secrets/spec.md` paragraph on the seam (the spec lacked it), the changelog fragment, and `.gitignore` (already in the first commit).

## Proofs

- Event store, in `append_recovery.rs`:
  - masking of values and keys, with no key lost;
  - a store written through the unmasked path replays byte for byte after masking is on, still verifies, and a new masked append leaves it alone.
- Facade, in `facade.test.mjs`: the secret is declared in the global config, its value is only in the project secrets file, and it is never exported. The stored and returned event are masked.
- Secrets, in `project_seam.rs`:
  - project-file value masked;
  - environment beats the file;
  - no config or no HOME masks nothing and does not fail;
  - `from_config_map` skips and names bad entries.
- Friction, 3 new tests: declared value, whole-segment keys, `Basic`.
- No proof prints a secret value.

## Verification run

- `cargo fmt --all --check`: clean.
- `cargo test -p fgos-event-store -p fgos-secrets -p fgos-observe -p fgos-config`: no failures.
- `cargo check -p fgos-node-addon`: ok.
- `cargo metadata --locked`: ok.
- `node --test test/event-store/facade.test.mjs`: 14 of 14 pass. It rebuilt the addon, so the addon path is exercised for real.
- `node --test test/architecture.test.mjs`: **fails here for an environment reason**: "Rust host binary unavailable (FGOS_HOST_BIN unset...)". It did not run, so I could not check the dependency edges below.

## Not finished, and risks

1. **Item 4 is partial: the unmasked path is still public for tests.** `append::append` and `append::append_with_fs` stay public and unmasked, because out-of-scope test files call them:
   - `packages/event-store/rust/tests/common/mod.rs` (used by about 8 test binaries)
   - `tests/support/driver.rs`
   - `tests/p02_review.rs`
   - `tests/cursor_incremental.rs`

   Making them masked-only means changing those files, and the production code has no remaining caller of either.
   - **Needs writes:** change those callers to `append_masked(.., &RedactionSet::new())` or a test helper. Then delete `append` and `append_with_fs`, or make them `pub(crate)`.
2. **Layering risk (unverified).** `fgos-secrets` (stack T1-identity, `mustNotOwn: config file parsing`) now has an optional dependency on `fgos-config` (T1). I only call config's `project_snapshot` and parse nothing myself, but the architecture test could not run, so confirm it passes where the host is available.
   - If the owner wants the edge the other way (config depends on secrets), that needs `packages/config/rust/Cargo.toml`, and observe would need `fgos-config`, which the boundary test forbids today.
3. **A project config may not carry `consumers`.** `secrets.declarations.*.consumers` is `global-only` in the schema, so a project config that sets it is refused and masks nothing. Declarations that need `consumers` belong in the global config. The seam test and facade test use the global file.
4. The `fgos-secrets` default build now depends on `serde_json` (used by `from_config_map`). `fgos-config` comes in only with `project-config`.

Status: DONE_WITH_CONCERNS

## Architecture-test fixes

- The seam (`project_redaction`, `project_redaction_with`) moved from `fgos-secrets` to `fgos-config::secrets_seam`; `fgos-secrets` no longer depends on `fgos-config` and has no `project-config` feature. The global secrets file directory comes from `machine::global_dir`. Seam tests moved into the module as unit tests. Observe and the addon call the config-side function (observe's boundary test lists `fgos-config`).
- `facade.test.mjs` writes the global config through `writeGlobalConfig` of `test/helpers/config-fixture.mjs`.
- Event Store: `append_with_fs` is replaced by `append_masked_with_fs` (takes a redaction set); the in-scope tests append through `append_masked` with an empty set. `append` stays public: production callers outside this scope (supervision queue, `apps/fgos` wiring) still use it, so it cannot become crate-private here.
- Open: `packages/config/rust/tests/golden_no_echo.rs` (`config_has_no_resolver_for_secret_references`) asserts `fgos-config`'s manifest never names `fgos-secrets`; it now fails by design of the move and is outside the write scope.

## Round: masking inside the Event Store public append

- `append::append` masks by itself: set from `fgos_config::secrets_seam::project_redaction`, built once per project root, cached for the process; unreadable config gives an empty set, never a failed append. `append_masked*` stay public for set injection; `append_unmasked` stays crate-private for promote.
- `fgos-event-store` now depends on `fgos-config` (no cycle). The addon calls `append::append`; its redaction field and `fgos-secrets` dependency are removed.
- Root: parent of `layout.common_dir` when it is named `.git`. Any other layout (bare repo, plain dir) gets an EMPTY set: no project config sits beside it. A linked worktree resolves to the main checkout.
- Proof: `a_plain_append_masks_a_secret_the_project_config_declares_without_the_caller_asking` in `append_recovery.rs` (declaration in a private global config because `consumers` is global-only; value never printed).
- Caveat: process-lifetime cache, so a config edited after the first append is not seen until restart.
- Spec updated: `docs/platform/secrets/spec.md` seam paragraph.
- Verified: fmt clean; cargo tests pass except expected `golden_no_echo` (not edited); `cargo check -p fgos` and `-p fgos-node-addon`; `facade.test.mjs` 14/14. `test/architecture.test.mjs` cannot run here (no host binary), so the event-store to config edge is unverified there.

Status: DONE_WITH_CONCERNS
