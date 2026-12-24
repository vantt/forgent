# Phase 12: Key check review, three systems, first land

Capability: `code:review`. Criteria 6 (review) and 10. Runs on the plan branch.

## Inputs

- Phase 7 green; `.github/workflows/holder-lock-cross-platform.yml` for the runner set-up.

## Files it may write

The phase row's footprint in `plan.md`; a fix in a source file of this plan goes through the widen door.

## Steps

1. `.github/workflows/message-bus.yml`: Linux, macOS, Windows, no `continue-on-error`; the three crates and `fgos-identity`. The two end-to-end files run where the mailbox itself
   is supported.
2. A fresh agent that wrote none of it reads `keys.rs`, `bridge.rs`, the checks in `mail.rs`, how the usable set is replaced and how a project is matched to a peer. It checks
   each kind of wrong key and an old record published again. Findings and dispositions go in `reports/key-check-review.md`; each accepted one is fixed and read again.
3. Changelog fragment for what a user can already see: the new field of `fgos identity presence`, "received" in `fgos mailbox status`, the config key.
4. Closing gate, then the first land point. The land removes the plan worktree; the lead creates it again for phase 8.

## Verify

The workflow green on three systems for the pushed plan branch (`gh run view <id>`; record the id), the review with no open finding, and
`fgos release check --worktree <plan worktree>` with `noNewRed`.

## Rollback

Revert the land commit.
