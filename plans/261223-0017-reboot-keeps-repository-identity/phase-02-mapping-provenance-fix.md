# Phase 2: Doctor records a missing mapping provenance again

Capability: code:implement

## Inputs

- `plan.md`, acceptance criterion 5.
- `apps/fgos/src/wiring/doctor/git.rs`: `install_fetch_mapping`, `event_store_mapping_problems` and their tests.
- `packages/git/rust/src/repository_config.rs`: the approval path that ends in `ConfigApproved` (read only).
- `packages/event-store/rust/src/refspec.rs`: why every write is refused without the provenance (read only).

## Files

`apps/fgos/src/wiring/doctor/git.rs`.

## Steps

1. Split the "provenance is missing or lacks a wanted mapping" test out of `event_store_mapping_problems` into one function
   that the row and the fix both call.
2. In `install_fetch_mapping`, repair the configured remote also when that function says so. `ensure_fetch_mapping` then
   records the approval and leaves `.git/config` unchanged.
3. Do not repair a changed remote URL. `event-store-remote-changed` stays a failure that a person decides. Today the row
   tests for incomplete mappings before it compares the URL, so a record that is both incomplete and of another URL would be
   repaired. Compare the URL first whenever a record exists; only a missing record has no URL to compare.
4. Say what happened: "recorded the fetch mappings again" when only the record was missing. `changed` is true.
5. Extend the doctor tests in the same file: a repository whose config holds every mapping but whose journal has no
   approval fails the row; the fix passes it, leaves the config bytes as they were and leaves no `.fgos-backup-` copy; a
   second fix says nothing changed; a moved remote URL still fails after the fix, also when
   the record lacks a wanted mapping.

## Verify

`cargo test -p fgos --bin fgos doctor::git` passes (use the crate's own test target if the name differs), then
`fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
