# Phase 1: Rename the item to mail

## Steps

1. Rename identifiers, frame text, inbox output, limit units, config descriptions, specs and component summaries; keep the stored and signed spellings with serde renames.
2. Regenerate rendered owner tables with `fgos coding authority render`.

## Verify

`cargo fmt --all --check`, the tests of `fgos-mailbox-core`, `fgos-mailbox` and `fgos` mailbox routes, and `fgos release check --worktree <path>`.

## Rollback

Revert the commit.
