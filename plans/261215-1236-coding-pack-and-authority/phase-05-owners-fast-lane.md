# Phase 5 — Owners without the model

**Re-plan 261217.** Unchanged; `owners.rs` still imports `fgos_component_authority::Model` and
`authority_model_dir::model_dir`.

Wave 1, runs beside Plan 1 (no file shared with Plan 1). Depends on nothing. Small; one implementer.
<!-- Updated: Plan 1 reconcile 2026-12-15 - the fast-lane part moved to phase 7 (wave 2): Plan 1 phase 5 edits
`packages/supervision/rust/src/fast_lane.rs` and `tests/fast_lane.rs` (the plan generator, `:164-224`) -->

## Context links
- Harden rebase 2026-12-15: every file this phase names is byte-identical on the harden end state (union `97403f131f`); no change.
- `apps/fgos/src/wiring/context_engine/owners.rs` (`ModelOwners`, its unit test), `apps/fgos/src/wiring/context_engine.rs:279-292` (caller; unchanged: it names the type)
- `packages/agent-context-engine/rust/src/check.rs:15-27` (trait doc), `src/store.rs:170-210` (directory check),
  `packages/agent-context-engine/contracts/{refusals.v1.json,rule-unit.v1.json,vectors/refusals/rule-owner-unknown.json}`

## Requirements
1. `owners.rs`: replace `ModelOwners` with `DirectoryOwners`: `read(root)` lists directory names under
   `<root>/components/` and `<root>/domains/` with the existing `names_in(dir, true)` of
   `context_engine/values.rs:30` (made `pub(super)`; one lister; RT-16); `core` stays implicit in the crate. No
   `fgos_component_authority` import. Keep the type name used by `context_engine.rs` or rename both lines there
   (`context_engine.rs` is then owned by this phase for those two lines; Plan 1 does not touch it).
2. `check.rs` doc: "Says whether an owner is `core` or names a `components/` or `domains/` directory of the project."
   Refusal text in `check.rs:42` and `store.rs:199` likewise ("is not core or a components/ or domains/ directory").
   Contracts and the vector updated to the same words; code `rule-owner-unknown` unchanged.
3. (Moved to phase 7: the fast-lane check change, with its one caller.)

## Related code files (owned exclusively)
- Modify: `apps/fgos/src/wiring/context_engine/owners.rs`, `apps/fgos/src/wiring/context_engine.rs` (type name only, if renamed), `apps/fgos/src/wiring/context_engine/values.rs` (visibility of `names_in`),
  `packages/agent-context-engine/rust/src/{check.rs,store.rs}` (text), `packages/agent-context-engine/contracts/refusals.v1.json`,
  `packages/agent-context-engine/contracts/rule-unit.v1.json`, `packages/agent-context-engine/contracts/vectors/refusals/rule-owner-unknown.json`
- Not owned: `packages/supervision/rust/{src,tests}/fast_lane.rs` (phase 7; Plan 1 phase 5 edits them first)

## Tests
- `owners.rs` unit test (owner of "the real repository's owners"): retitle to
  `the_real_repository_names_its_doctrine_directories_as_owners_and_refuses_an_unknown_one`; assert `coding`,
  `packaging-distribution` true, `no-such-owner` false. Assertion on `component-authority` retired: that id is a
  component, not a doctrine directory (behaviour changed by the decision; no rule unit uses it).
- Agent-context-engine `tests/check.rs:89` and `tests/store.rs:197` keep asserting `OwnerUnknown` (fixed registry; unchanged).

## Verify
```bash
cargo test -p fgos-agent-context-engine
# owners.rs unit test runs with apps/fgos in phase 10:  cargo test -p fgos --bin fgos context_engine::owners   # apps/fgos has no lib target
```

## Done when
- No file of this phase imports `fgos_component_authority`; owner and context-engine tests green.
