# Phase 5: Quiesce counts an unreadable argv as unreadable

Capability: `code:implement`. Wave 2, after phase 3 (both edit `docs/platform/process/spec.md`). Row: `p-xqkchdr6iy`.

## Inputs

- `plan.md` Outcome 5, criterion 7, and the Risks entry "Quiesce becomes stricter".
- The row under `plans/backlog/`.
- `packages/holder-lock/rust/src/route.rs`: `quiesce_scan` (553), the `let Some(first) = first else { return false };`
  at 694, `counts_as_unreadable` (about 757-770) and its in-module tests.
- `docs/platform/process/spec.md` around 110 (`scan` counts unreadable entries) and 158; the holder-lock spec
  section 10 on internal routes.

## Files it may write

`packages/holder-lock/rust/src/route.rs`, `docs/platform/process/spec.md`,
`changelog.d/261202-0538-quiesce-unreadable-argv.md`, and its report.

## Steps

1. Make a live same-user process whose argv is still empty after the settle window count as unreadable (with a
   reason a person can act on, as `counts_as_unreadable` already gives), never as "not fgOS".
2. Add one route proof in `route.rs`'s tests for that case. Keep the existing clean and unreadable cases green.
3. Write the rule in `docs/platform/process/spec.md` next to the `scan` unreadable rule.
4. Write the changelog fragment: the stop-everything check may now ask a person to confirm where it said clean.

## Verify

`cargo test -p fgos-holder-lock` passes. Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
