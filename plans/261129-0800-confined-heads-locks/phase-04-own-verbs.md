# Phase 4: Re-prove the head's own verbs

Serves acceptance criterion 8 (backlog p-5a6z5fuoq2, p-dbh2oykqk5; evidence E12, E13). Capability: `code:test`,
then `code:implement` only where a row still reproduces.

## Inputs

- `plans/backlog/p-5a6z5fuoq2-*.md`, `plans/backlog/p-dbh2oykqk5-*.md`.
- `scripts/fgos-shell-integration.sh` (sets `has_dir=1` when `FGOS_HEAD_REQUEST_SOCKET` is set, E12) and
  `test/scripts/fgos-shell-integration.test.mjs`.
- `src/session-host/head-grants.mjs`, `packages/session-host/rust/src/forwarder.rs` (grant lookup, `verb-not-granted`).
- E13: `supervisor raise` refused `host-output-unreadable` from a worktree holding an untracked `.fgos/installation`.

## Files it may write

scripts/fgos-shell-integration.sh, test/scripts/fgos-shell-integration.test.mjs, src/session-host/head-grants.mjs,
packages/session-host/rust/src/forwarder.rs, packages/session-host/rust/tests/forwarder.rs,
plans/261129-0800-confined-heads-locks/reports/.

## Steps

1. `--dir`: confirm the shell-integration test covers "no `--dir` when `FGOS_HEAD_REQUEST_SOCKET` is set"; add the
   case to that test if missing.
2. `verb-not-granted` for a lead's `supervisor raise` / `friction record`: write the forwarder unit case for the
   lead persona; if it passes, the row is closed with that evidence; if it fails, fix the lookup.
3. E13: reproduce `supervisor raise` from a head whose worktree holds an untracked `.fgos/installation`. The verb
   is forwarded and runs on the host from the project root, so find why it read the worktree's snapshot; fix in the
   footprint or widen.
4. Write `reports/own-verbs.md`: per row, closed-with-evidence or fixed-with-test. The live part (a fresh head)
   runs in phase 7.

## Verify

```bash
node --test test/scripts/fgos-shell-integration.test.mjs
cargo test -p fgos-session-host --test forwarder
```

Pass: green; the report covers all three rows.

## Rollback

Revert the phase's commit.
