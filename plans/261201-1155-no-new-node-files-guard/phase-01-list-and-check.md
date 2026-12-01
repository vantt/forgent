# Phase 1: The list and the check

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-2a3mlt6ufk`.

## Inputs

- `plan.md` Outcome and criteria 1-3; row `plans/backlog/p-2a3mlt6ufk-*.md`.
- `test/architecture.test.mjs`: its header lists checks (a)-(f); follow its style (pure check function plus a test
  over the real tree and a test over a small fixture).

## Files it may write

`test/node-files-baseline.txt`, `test/architecture.test.mjs`.

## Steps

1. Write `test/node-files-baseline.txt`: the tracked files matching `^(src|scripts)/.*\.mjs$` (`git ls-files | grep -E
   '^(src|scripts)/.*\.mjs$'`; the pathspec `'src/**/*.mjs'` without `:(glob)` drops top-level files), sorted, one
   path per line. A line may carry a trailing `# reason: ...`; the check ignores the comment when comparing paths.
   Write a two-line header comment saying what the list is and that it only shrinks.
2. In `test/architecture.test.mjs`, add check (g): a pure function `(listed, tracked) -> {unlisted, missing}` and
   one test over the real tree (tracked files from `git ls-files`) that fails with the paths and the message "new
   code is Rust; or add the path with `# reason:`" for `unlisted`, and "remove the deleted path from the list" for
   `missing`. Add the line for (g) to the header comment.
3. Add one fixture test of the pure function: an extra tracked file is `unlisted`, a listed file that is not tracked
   is `missing`, a commented line matches its path.

## Verify

`node --test test/architecture.test.mjs` passes. Pass condition: criteria 1-3.

## Rollback

Revert the phase's merge commit.
