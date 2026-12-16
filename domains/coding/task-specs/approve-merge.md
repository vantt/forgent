# task-spec: approve-merge

domain: coding | role: reviewer | reason: review | authority: hard-gate | requires-skill: fgos-coding-validating

## Input
- An item at `awaiting-approval`, review already rendered by `review-item`.

## Output
- `approve`: the item's verify re-checked through the pre-land
  verification of `domains/coding/AGENTS.md`, then `fgos land <branch>`
  (the land runs no check of its own; merge consent is the human gate's,
  `fgos gate require`), then `fgos backlog set <id> --status delivered
  --base <version>`.
- `reject`: `fgos backlog set <id> --status todo --reason "<why>" --base
  <version>` (a red verify: `--status blocked --reason "<check>"`).

## Gates
- CTR005 — hard, one-way (D5): once approved and merged, this is not
  reversible by re-crossing the gate; rework after merge is a new item.

## Verify-template
- The item's own `verify`, re-checked as part of the merge path — never
  redesigned here.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| No trigger — this task carries `authority: hard-gate` (D10/D12); only an agent-type/human whose `claims`/role grants that authority may exercise it, and it makes no calls of its own | — | | | |
