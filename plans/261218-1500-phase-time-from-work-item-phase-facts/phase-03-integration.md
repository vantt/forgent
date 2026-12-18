# Phase 3: Integration: the combined tree passes the closing gate

Capability: `code:test`.

## Inputs

- `plan.md` of this directory: every acceptance criterion, Unattended run, Risks (the query-cost proof point).
- The plan branch with phases 1 and 2 merged.

## Footprint

`packages/git/contracts/mutation-census.v1.json`,
`plans/261218-1500-phase-time-from-work-item-phase-facts/reports/`.

## Steps

1. Refresh the plan branch against `main` per the coding doctrine (`domains/coding/AGENTS.md`, pre-land
   verification). On a conflict in the mutation census or a skill render, take the target's copy and regenerate.
2. Run `verify.regenerate.run` once on the combined tree and commit what it changed (the census, the renders).
3. Run every verify command of phases 1 and 2 on the combined tree exactly as written. Each test command must report
   more than 0 passed.
4. Check criterion 3: `rg -n '"fgos.plan.change"' core/watcher core/attention domains/coding/observe/definitions`.
   Every hit must sit in a `where` that compares it with `status`, `priority` or `phase-status`.
5. Query-cost proof point: time `npm run fgos:dev -- metrics query --def domains/coding/observe/definitions --json`
   on the branch point and on the combined tree, three runs each, and record the medians.
6. Write `reports/lead-<stamp>-closing-report.md` (name from `fgos convention name`). It holds the criteria table
   with evidence, the timings of step 5, and the live-proof follow-up of criterion 8 with owner `lead`, which the lead
   asks the secretary to note on `p-jt5odgcguq`.
7. Run the closing gate (Unattended run, Host steps) and, when it shows no new red against the branch point, land the
   plan branch.

## Verify

```bash
fgos release check --worktree <plan worktree>
```

Pass: no new red compared with the branch point (D-ADR0086), and every phase verify green on the combined tree.

## Rollback

Before land: drop the plan branch's merge commits. After land: revert the merge commit on `main`.
