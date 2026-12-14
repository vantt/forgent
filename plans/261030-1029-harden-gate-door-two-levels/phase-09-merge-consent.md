# Phase 9: Merge consent at `fgos approve` and `sync-root` on the real diff

Shape adjustment 5: declared writes can be incomplete before work, so the check on the real diff at merge is
mandatory. It may ask late; that costs rework, never safety. Merge is the one place a grant binds to an exact digest
(adjustment 3). Runs beside phase 8 (disjoint files).

## Inputs (read first)

- `src/verbs/merge/approve.mjs` (the Iron Law block around `ironLawForItem`, the clean-tree check after it, where the
  candidate ref is resolved) and `src/verbs/merge/sync-root.mjs` (the same block); RUL37 in
  `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` (one trunk boundary).
- `src/runner/iron-law-gate.mjs` (`ironLawDiffOpts`, `changedFiles` usage: the one diff read to reuse).
- `core/skills/fgos-fanout/SKILL.md` (the leaf auto-approve rule that names `HEAVY_KEYWORDS` and
  `src/intake/risk-keywords.mjs`) and `core/task-specs/fgos-fanout.md` (same rule).
- `apps/fgos-gateway/src/mcp.rs` after phase 5 (MCP-run verbs carry `FGOS_CALLER_CHANNEL=mcp`).
- Tests: `test/verbs/merge/approve.test.mjs`, `approve-leaf-and-worktree.test.mjs`, `test/cli/fgos-approve.test.mjs`,
  `test/direct/merge-gate.test.mjs`.

## Footprint

Modify: `src/verbs/merge/approve.mjs`, `src/verbs/merge/sync-root.mjs`, `src/runner/iron-law-gate.mjs` (only to
return deletions and the diff size from the one diff read it already makes), `core/skills/fgos-fanout/SKILL.md`,
`core/task-specs/fgos-fanout.md`, the renders `.agents/skills/fgos-fanout/` and `plugins/fgOS/skills/fgos-fanout/`
(`npm run build:skills` only), `test/verbs/merge/approve.test.mjs`, `test/cli/fgos-approve.test.mjs`,
`test/direct/merge-gate.test.mjs`.

## Requirements

1. In `approve` and `sync-root`, after the Iron Law block and before the clean-tree check, build the merge subject
   from the real diff: changed and deleted paths and size (the same diff base as `ironLawDiffOpts`, one read),
   `outsideReach` from the item's capability facts, and `digest` = `git patch-id --stable` of the
   candidate's diff against its merge base with the trunk (the same rebase-equivalence the drift check already
   relies on, `src/state/drift-status.mjs`). A clean rebase onto a moved trunk keeps the digest, so an unattended
   merge is not re-asked for every trunk move; any change to the content changes it. Call `gateDecide`.
2. `auto` (recorded by the door) proceeds. `ask`: `gateRequire` with the digest; a grant with the same digest
   proceeds. Otherwise `gateGrant` for the subject: from a terminal with no agent ancestor that is the owner's
   answer (`approve` itself is the consent) and it proceeds; from an agent session or the MCP channel the door
   refuses, and `approve` then asks once (`gateAsk`, visible on the dashboard) and refuses
   `merge-consent-missing`, naming the `q-` id and the three channels. The item stays `awaiting-approval`.
3. A changed candidate (a new commit, or a rebase that changes the content) has a new digest, so an older merge
   grant never carries over; a clean rebase keeps it.
4. No new flag. `--acknowledge-iron-law` keeps its meaning (test-first proof); it is not consent.
5. Fanout: leaves call `fgos approve`; `merge-consent-missing` means wait for the owner's answer (the question is in
   the store), never retry in a loop. The agent-side keyword rule and its pointer to `risk-keywords.mjs` go from the
   skill and the task spec. `npm run build:skills`.

## Steps

1. Extend the shared diff read with deletions and size (one field each on the returned object).
2. Merge subject and the door calls in `approve`, then `sync-root`.
3. Fanout prose and task spec; `npm run build:skills`.
4. Tests in the existing approve files.

## Tests

| Retired | Now owned by |
|---|---|
| none | merge-consent wiring, one case each in `test/verbs/merge/approve.test.mjs`: low-risk diff proceeds with no question; a high-risk diff from an agent caller refuses `merge-consent-missing` and asks once; an owner caller proceeds and records the grant with the digest; a new commit after the grant refuses again; a clean rebase after the grant proceeds. Callers through `test/helpers/owner-and-agent-callers.mjs`. The policy itself is owned by `packages/human-gate/rust/tests/facts.rs` and `require.rs`; the MCP refusal by `apps/fgos-gateway` `mcp` tests (phase 5) plus one case here with `FGOS_CALLER_CHANNEL=mcp` on an owner-shaped caller |

## Verify

```bash
node scripts/run-tests.mjs test/verbs/merge/approve.test.mjs test/verbs/merge/approve-leaf-and-worktree.test.mjs test/cli/fgos-approve.test.mjs test/direct/merge-gate.test.mjs test/cli/fgos-merge.test.mjs test/direct/fgos-merge.test.mjs test/cli/fgos-iron-law-gate.test.mjs test/e2e/self-improve-loop.test.mjs test/setup/skill-wrappers.test.mjs
rg -n "HEAVY_KEYWORDS|risk-keywords" core domains .agents plugins
```

Pass: green; the `rg` prints nothing.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| Unattended runs stop at merge more often (late asks) | M x M | Expected (adjustment 5); the question is durable and on the dashboard; an earlier frame grant covers most cases, only `high` facts at merge ask late |
| The digest does not describe what the land operation merges | L x H | Computed from the same candidate ref and merge base the land path uses; one test proves a clean rebase keeps the digest and a one-line content change alters it |
| The e2e self-improve loop merges a fgOS module change unattended | M x M | It now asks (the module is an `ironLaw`/`high` class); the e2e asserts that, and runs its approve as the owner helper |

## Rollback

`git revert` of the phase commit. Merge grants already written stay in the store, unused.
