# Phase 2: The language when-key and list-valued start facts

Capability: `code:implement`. Decision: D-ADR0100 (Q3 B).

## Inputs

- `plan.md` Approach, "Registry version" and "Multi-valued fact".
- `packages/agent-context-engine/contracts/when-keys.v2.json`, `packages/agent-context-engine/rust/src/when_keys.rs`,
  `set.rs` (reader checks versions only).
- `packages/agent-start-context/contracts/start-request.v1.json`, `rust/src/request.rs` (`facts`), `rust/src/compose.rs`
  (`matches`, `selects`), every other `facts` reader in `packages/agent-start-context/rust/src/` (`rg -n facts`).
- `apps/fgos/src/wiring/start_context.rs` (the start-context route), `apps/fgos/src/wiring/context_engine/values.rs`
  (`LiveValues`).
- `docs/platform/agent-context-engine/spec.md` section 4 and section 10; `docs/platform/agent-start-context/spec.md`.

## Footprint

packages/agent-context-engine/contracts/when-keys.v2.json, packages/agent-context-engine/rust/**,
packages/agent-start-context/**, apps/fgos/src/wiring/start_context.rs, apps/fgos/src/wiring/context_engine/values.rs,
apps/fgos/tests/start_context.rs, docs/platform/agent-context-engine/spec.md, docs/platform/agent-start-context/spec.md,
changelog.d/261219-2224-coding-language-when-key.md

## Steps

1. Add the key to `when-keys.v2.json` in the "what the work is" group, next to `project`: `language`, `enum`,
   `valueSource: live`, source "startContext.languages marker table (packages/config/contracts/detected.v1.json)",
   and a description saying a project may have several. Version stays 2.
2. `LiveValues::values("language")` answers the marker table's language ids, read through the config crate's
   contract (no copy of the table); a unit naming another value is refused `rule-when-value-invalid` at compile.
3. Start request: a fact value is a string or a list of non-empty strings (schema and `request.rs`); `matches` is
   true for a key when any fact value is in the allowed list. Keep single-string facts byte-identical in every
   existing vector.
4. The start-context route fills `language` from `fgos_config::provider::effective_value(root, "startContext.languages")`
   when the request carries no `language` fact; a read failure leaves the fact out (fail open, never a refusal).
5. Specs: ACE section 4 key list and a decision-history row "language key added to registry v2 without a bump" with
   the reason in `plan.md`; ASC: the list-valued fact and where `language` is filled.
6. Changelog fragment: a rule unit may now say `when: {language: [rust]}`.

## Verification

- `cargo test -p fgos-agent-context-engine` and `cargo test -p fgos-agent-start-context` (the crates' own tests; one
  new compose vector for a list fact; one ACE test: a set holding a `language` rule reads under version 2).
- `cargo test -p fgos --test start_context` (owning proof of AC4: fixture with `Cargo.toml` + `package.json` places a
  `when: {domain: [coding], language: [rust]}` unit for a coding head; fixture with only `package.json` does not).
- `fgos coding test run --base <branch point>`.

## Rollback

Revert the phase commit on the plan branch; nothing outside the worktree changes.
