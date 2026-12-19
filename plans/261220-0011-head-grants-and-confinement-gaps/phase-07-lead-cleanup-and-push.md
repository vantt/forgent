# Phase 07: Lead cleanup and plan-branch push doors

Parked: two grant questions open; lifts: q-u4vrdmzgfv, q-ywuqxeqprt

Rows: p-t6poctxken, p-o5q6hc72m7. Capability: `code:implement`.

## Inputs

- `core/skills/fgos-lead/SKILL.md` (the lead removes a merged phase worktree with
  `fgos worktree remove <path> --delivered-to <plan slug>/plan`).
- `domains/coding/AGENTS.md` "Refresh against the target" (rebase the plan branch between waves).
- `packages/session-host/contracts/head-permissions.v1.json` (lead has no `worktree remove` row; supervisor has
  `--delivered-to main` only; no persona has a push row).
- `packages/git/rust/src/remote.rs` (`push_refs`, `RefMapping`; the lease near line 591 serves only a delete today).
  Not `publication.rs`: its lease belongs to the mailbox mirror.
- Wiring set of a new verb: commit `8c51967e4f` (`git show --stat`): `command-routes.json`, `command-manifest.json`,
  `apps/fgos/src/routing.rs`, a wiring module, the permission table and its tests.
- The owner's answers to the two questions named above (plan.md, Owner questions).

## Footprint

`packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/**`, `packages/git/rust/**`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`,
`apps/fgos/src/routing.rs`, `apps/fgos/src/wiring/plan_branch_push.rs`, `apps/fgos/src/wiring/mod.rs`, `core/skills/fgos-lead/SKILL.md`, `domains/coding/AGENTS.md`,
`domains/coding/compiled.json` (regenerated), `.agents/skills/**`, `plugins/fgOS/skills/**` (regenerated),
`changelog.d/lead-cleanup-and-push.md`.

## Steps

1. Cleanup, per the answer: (A, recommended) add a lead row `worktree remove --delivered-to` whose `args` limit
   `--delivered-to` to `*/plan` (the verb itself refuses undelivered work); or (B) change the lead skill so phase
   worktrees stay until close and the supervisor removes them with `--delivered-to main`.
2. Push, per the answer: (A, recommended) a lead door that pushes only the head's own plan branch with
   force-with-lease, by extending `push_refs` in `packages/git/rust/src/remote.rs` with an expected-tip lease on an
   update (one transfer chain, journalled as today), and a thin verb in `apps/fgos/src/wiring/plan_branch_push.rs`
   that refuses any ref but the caller's own `<plan slug>/plan`; the permission row is a plain forward row, so the
   run supervisor needs no new route; or (B) the
   doctrine merges the target into the plan branch instead of rebasing, and no push door is added.
3. Owning tests in `packages/session-host/rust` (permissions decide): the lead's argv answers allow for its own
   plan branch and deny otherwise; `fgos can-i` with `FGOS_HEAD_PERSONA=lead` answers the same.
4. Regenerate renders: `npm run build:skills` and the domain compile that writes `domains/coding/compiled.json`.

## Verify

`cargo test -p fgos-session-host permissions` (and `-p fgos-git` for a push door) pass;
`fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit; the table is compiled in, so a revert removes the grant with the next release.
