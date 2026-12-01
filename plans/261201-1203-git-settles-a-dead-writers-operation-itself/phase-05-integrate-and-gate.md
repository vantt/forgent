# Phase 5: Integrate and gate

Parked: the integration gate on main `3734d734ea` (ticket `c-7859-1796140706783`) fails only `apps/fgos/tests/authority.rs` (2 tests expect `durable-file` at hexagon `kernel`; the model now says `infra`), from plan 261127-1247-component-authority-layerings; this plan's own tests are green. Rerun `fgos release check` on main once that is fixed; lifts: plans/261127-1247-component-authority-layerings

Capability: `code:test`. Wave 4, after phases 1-4.

## Inputs

- The four phase branches and their reports; `plan.md` criteria 1-9.

## Files it may write

`plans/261201-1203-git-settles-a-dead-writers-operation-itself/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>`.
3. Criterion 7: put the one owner argv for fg-server1 (`fgos git recover --confirm-writer-dead
   e0397c00-5319-463e-8e23-86031fbc824b`, then `fgos questions ask` as a smoke check) into the plan's single owner
   request. If the operation is already gone when this runs, record that instead.
4. Record that `p-oirxsdlu3y` is met on main (`core/skills/fgos-lead/SKILL.md` routes `land-recovery-required` to
   the supervisor, commit `3f910d1872`) so the secretary can close it.
5. Walk criteria 1-9 and record, for each, the command run and its result. A `debt-ok` criterion not met is named
   debt in the closing report, and the lead asks the secretary to open its backlog row.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
