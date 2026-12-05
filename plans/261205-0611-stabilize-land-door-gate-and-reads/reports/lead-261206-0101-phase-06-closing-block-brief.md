# Phase 6 fix unit: the clean-doctor closing-block test is green again (row p-5dp7ira76a)

## Why

`npm test` has had exactly one failure in every release check since 2026-12-05 16:13, which blocks every release
and this plan's criterion 11:

`test/rust-host/closing-block.test.mjs:155` "a clean doctor ends the tail after init and one doctor run, and a rerun
of the active release says nothing to do", at its first `calls(log)` assertion (line ~165):

```
expected: ['doctor work-store-init', 'doctor check']
actual:   ['doctor work-store-init', 'doctor check', 'doctor fix', 'doctor check', 'doctor check']
```

So, after `init`, the project the fixture builds is no longer doctor-clean: some doctor row is not ok and names a fix,
so init runs `doctor --fix` and doctors again. Supervisor's reading (lead:SUPERVISOR, 2026-12-06 01:00): a doctor row
added since the fixture was written is not satisfied by the fixture (`withHostPackagingRows` / `CANNED.ok`).
Model fix: commit ad030fa0e2 (`git show ad030fa0e2`), which made the fixture carry the shell pin that the then-new
`agent-shell-pinned` row checks, the way a real install does.

## Task

1. Reproduce: `node --test test/rust-host/closing-block.test.mjs` in the worktree (build what it needs as the test
   expects; use `CARGO_TARGET_DIR=.fgos/runtime/tmp/cargo-target` for any cargo build).
2. Find the exact doctor row that is not ok in the fixture's project after `init` (print the doctor answer or the
   call log in a scratch run; do not commit debug output). Name the row id, its owning crate, and the commit that
   added or changed it (`git log -S'<row id>'`).
3. Fix the cause at the right place:
   - if the fixture lacks state a real install writes (as in ad030fa0e2), make the fixture write it the way the
     install does;
   - if the row is wrong (it fires on a clean, correctly installed project), the fix is in the row's owning code;
     that file is outside the allowed writes: stop and report it in `needsWrites` with the reason, do not edit it.
   Never weaken the assertion, skip the test, or add an env switch.

## Files it may write

- `test/rust-host/closing-block.test.mjs`

## Acceptance

1. `node --test test/rust-host/closing-block.test.mjs` passes, every case.
2. The summary names the row id, the commit that made the fixture stale, and why the fix matches what a real install
   does.

## Constraints

- Rule design-principles 8: the test is the owning proof; do not add a sibling test.
- Worker edits files and stops; the runner commits the declared writes.

End with `Status: DONE | DONE_WITH_CONCERNS | BLOCKED | NEEDS_CONTEXT`, a one-line summary, and concerns.
