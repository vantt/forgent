# Phase 6: Plan close lands its leftover report files

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-8 phases 3 and 8 (`261204-0825`) have landed; they write `packages/supervision/rust/src/land.rs` and `packages/supervision/rust/**`.

Capability: `code:implement`. Wave 1. The lead lifts it, with a land that sets the row to `ready`, once both have
landed. Row: `p-xeq6vfva6j` (T8, supervision).

## Inputs

- `plan.md` Outcome 6, criterion 7; the row's Done when (land each such file as a report, or remove it through the
  sanctioned door; this plan lands, never removes).
- `packages/supervision/rust/src/land.rs` near 2746 (the plan-turning-done branch), as tier-8 phase 3 left it;
  `packages/supervision/rust/tests/land.rs`.
- The scratch rule (AGENTS.md `scratch-artifacts`): drafts belong in `.fgos/runtime/tmp/`.

## Files it may write

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`, its report.

## Steps

1. When a land turns a plan `done`, add every untracked file under that plan's `reports/` to the same commit and name
   them in the land's answer. Files elsewhere are untouched.
2. Test: a plan-done land with an untracked `p05-uncommitted.patch` and a handoff under `reports/` lands both and
   names them; an untracked file outside the plan's `reports/` stays untracked.
3. The supervisor's host step in `plan.md` lands the files closed plans already left, once a release carrying this
   phase is activated.

## Verify

`cargo test -p fgos-supervision --test land`. Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
