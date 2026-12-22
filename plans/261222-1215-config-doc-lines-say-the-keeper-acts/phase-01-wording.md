# Phase 1: Change the wording and leave the project copy out

## Files this phase may write

The footprint of `plan.md`.

## Steps

1. Rewrite the three description lines in the standard and the schema.
2. Remove the two matching `@fgos:doc` lines from `.fgos/config.yaml` (the project copy).
3. Run `fgos config check` on the installed host and on the tree host.

## Verify

Both checks answer no `fail`; the new findings are two `config-comment-missing-doc` warnings.

## Rollback

Revert the land commit.
