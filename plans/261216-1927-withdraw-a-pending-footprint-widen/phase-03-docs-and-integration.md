# Phase 3: Specs, skills and integration

Runs on the plan branch after phases 1 and 2 are merged.

## Inputs

- `plan.md` of this plan and the merged code of phases 1 and 2.
- `core/skills/_shared/write-door.md` (the documentation door) and `domains/coding/AGENTS.md` (pre-land verification).

## Files this phase may write

The phase's footprint in `plan.md`, and nothing else. The copies under `.agents/skills/` and `plugins/fgOS/skills/` and
the mutation census are generated: never edit them by hand.

## Steps

1. **Supervision spec.** The verb table row of `supervisor widen`. Section 4.2: the withdraw call (who, at which status,
   what it refuses, its answer, the lock), the two new refusal codes, the same-wave refusal, and "Settled by the
   checkpoint": a breaking widen is kept on an open plan and removed on a closed one. One dated entry in section 8 with the
   reason: a wrong widen had no way back except a hand delete.
2. **Work-state spec.** The `checkpoint` row and its section: `warnings` also names each widen that was held or removed.
3. **Run-supervisor spec.** Where head requests and tickets are described: a refusal keeps all its lines, up to 1024
   characters.
4. **Skills.** `fgos-lead`: add `widen-breaks-plan` to the refusal table (widen the phase that owns the path, or order the
   two phases), and name `--withdraw` where the widen is explained. `fgos-supervisor`, "Running plans": the supervisor may
   withdraw for any plan, and a checkpoint warning that names a held widen goes to that plan's lead, or is withdrawn by
   the supervisor when the plan has no live lead.
5. **Changelog.** `changelog.d/261216-1927-withdraw-a-pending-footprint-widen.md`: one `- Added:` bullet for the withdraw
   and one `- Fixed:` bullet for the checkpoint and the refusal text.
6. **Integrate.** Follow the pre-land verification of `domains/coding/AGENTS.md` on the plan branch, including
   `verify.regenerate.run` from `.fgos/config.yaml`, and commit what it changed.

## Verify

```bash
node scripts/doc-health.mjs
node scripts/check-decision-citation-drift.mjs
node scripts/test-affected.mjs run --base origin/main
fgos release check --worktree <path>
```

Pass: no red that the branch point does not have. Record the result of each acceptance criterion in
`reports/` (path from `fgos convention path --kind report`).

## Rollback

Revert the land commit of the plan branch.
