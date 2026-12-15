# task-spec: fgos-fanout

domain: core | role: orchestrator | capability: wave-dispatch | requires-skill: fgos-fanout

## Input
- `parentId` — already-decomposed parent item ID.
- `candidateIds` — candidate child item IDs (or milestone targets).

## Output
- Wave schedule calculated via `computeSchedule(view, candidateIds)`.
- Dispatched Agents running `/fgOS:pick <id>` (up to 5 per batch, lane-pool report via `fgos slots --json`).
- Auto-approved leaf items (`fgos approve <id>`) that reach `awaiting-approval`; an approve refused `merge-consent-missing` is reported as waiting for the owner's answer to the `q-` id it names.
- Final status report of all candidate child items.

## Gates
- Soft: Batch size `min(5, batch.length)`; `lanes.free` from `fgos slots --json` is reported, the gate is at seat start (`lane-pool-full` after `workerSlots.laneWaitSec`). Candidate dispatch protocol consult (`decide --work <id>`) before dispatch. Skill-layer self-recovery on worktree-isolation races via `EnterWorktree`.
- Hard: Auto-approves leaves only; parent item gate (`parentId`) is NEVER auto-approved by fanout. Whether a merge needs a person is the human gate door's decision on the real diff inside `fgos approve`, never a word check by this skill; `merge-consent-missing` is never retried in a loop.

## Verify-template
- Every child item's own `verify` command must run green during its pick/return cycle.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| Candidate ready for in-process dispatch | dispatch-agent (sync) | worker agent | pick-task | returned leaf item state |
| Leaf reaches awaiting-approval | auto-approve (sync) | merge engine | approve | merged branch, or `merge-consent-missing` naming the owner's question |
| Approve refused `merge-consent-missing` | wait (async) | human | merge-consent | the owner's answer in the question store |
| No trigger matches | — dispatch next ready wave — | | | |
