# Phase 4: Integration

Acceptance criterion 6, and the user-visible record of criterion 1.

## Inputs

- The landed or merged branches of phases 1, 2 and 3.
- `changelog.d/README.md` (fragment scheme).
- `.fgos/config.yaml` `land.regenerate` (the generated skill surfaces it rebuilds).

## Footprint

`changelog.d/261129-0800-head-rights-small-fixes.md`, `.agents/skills/`, `plugins/fgOS/skills/`, `.claude/skills/`,
`plans/261129-0800-head-rights-small-fixes/plan.md`.

## Steps

1. Merge the three phase branches into one integration worktree.
2. Write `changelog.d/261129-0800-head-rights-small-fixes.md`: one `- Changed:` bullet saying that a supervisor or
   secretary head may now cancel an owner question it did not ask (the record names it and the reason; `ack` is
   unchanged), and that the supervisor mails refused work to `lead:SUPERVISOR`.
3. Run `npm run build:skills` to regenerate the skill surfaces; never edit them by hand.
4. Run the full gate: `fgos release check --worktree <path>`.
5. Mark every phase `done` in the plan's phase table and set `status: done` when it lands.

## Verify

`fgos release check --worktree <path>` passes (`npm test` and `cargo test --workspace` green on the integrated tree).

## Rollback

Revert the integration commit, then the phase commits in reverse order.
