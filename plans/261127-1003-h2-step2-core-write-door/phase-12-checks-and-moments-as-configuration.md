---
phase: 12
title: "Checks and moments as configuration, one reader for verify and the door"
status: draft
dependencies: [5]
---

# Phase 12: checks and moments as configuration

WD-D4, decision D15.

## Inputs

- `domains/coding/rust/src/checks.rs` (`ladder`, `Moments`) and `settings.rs`; `core/config-schema/verify.schema.yaml`.
- `core/config-schema/semanticSearch.schema.yaml` and its standard file: the smallest example of a section.
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` for what a new key needs.

## Footprint

The row of phase 12 in `plan.md`.

## Steps

1. **Lift the reader, do not copy it.** Move the part of `ladder` that knows only names to `packages/config/rust/src/ladder.rs`: a catalogue of
   named defaults, the project's additions and overrides, a moment as ordered groups, the refusals (unknown name, name declared twice) and
   the warning for a check no moment runs. The toolchain defaults, the `land` rules and the running stay in the coding pack, which calls it.
   The pack's tests keep their assertions.
2. **New section `docWriterDoor`**, read whole from the main checkout, as `verify` is:
   - `newTextWords`: 40. How much longer one place must become before the door looks at an edit.
   - `checks`: a list of `{name, run?, appliesTo, onFail, timeoutSeconds}`. `run` is a list of words, no shell; without it the name must be a
     built-in. `appliesTo` holds `new-file`, `new-section`, `grown` and `any`. `onFail` is `refuse`, `return` or `record`.
     `timeoutSeconds` is at most 10.
   - `moments`: `write` and `commit`, each a list of groups of names.
   - The defaults are the nine rows of discussion section 6, with `search-again` and `near-copy` at `record`.
3. **Refuse by name**: moments that leave out `candidates-reviewed` or `target-matches`, or an entry that turns their `onFail` down
   (`door-check-required`); a check that judges by likeness set to `refuse` (`likeness-cannot-refuse`).
4. **Protect the key in the same change.** Mark `run` as the commands of `verify.schema.yaml` are (`x-fgos-sensitivity: command`) and add
   `docWriterDoor` to `protectedConfigPaths`: the test `every_command_sensitive_config_key_is_a_protected_config_path` fails otherwise.
   Update `packages/config/contracts/fixtures/repo-differences.v1.json`, as each earlier new section did.
5. Tests: a project adds one, overrides one and drops one by configuration alone; each refusal; a branch's own configuration changes nothing.

## Verify

```bash
cargo test -p fgos-config
cargo test -p fgos-coding
cargo test -p fgos-session-host
npm run fgos:dev -- config standard
fgos coding test run --base h2-step2-core-write-door/plan
```

## Rollback

Revert the commit. No project has written the section yet.
