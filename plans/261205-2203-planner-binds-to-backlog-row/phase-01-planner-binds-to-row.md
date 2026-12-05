# Phase 1: A planner head binds to a backlog row

Capability: `code:implement`.

## Inputs

- `plans/261205-2203-planner-binds-to-backlog-row/plan.md` (Outcome, criteria 1 and 2, the phase 1/2 interface)
- `src/session-host/head-plan.mjs` (`discussionOfHead`, `taskOfHead`, `DISCUSSION_PERSONAS`)
- `src/session-host/head-start.mjs` (`placeHead`, `defaultClaimPlanner`, `headStartRequest`)
- `test/session-host/head-plan.test.mjs`, `test/session-host/head-start.test.mjs` (the owning proofs; extend them)
- `packages/agent-start-context/contracts/start-request.v1.json` (task `itemKind` already allows `backlog`)
- `docs/platform/session-host/spec.md` "Task binding" (read only; phase 3 edits it)

## Files it may write

`src/session-host/head-plan.mjs`, `src/session-host/head-start.mjs`, `test/session-host/head-plan.test.mjs`,
`test/session-host/head-start.test.mjs`.

## Steps

1. In `head-plan.mjs`, add the row resolution inside the existing task door, not beside it: after the handle prefix is
   cut, a planner name whose key matches `^p-[a-z2-7]{10}$` resolves to the one file
   `plans/backlog/<key>-*.md` in the checkout (a `listBacklogRows(projectRoot, id)` port, default a directory read of
   `plans/backlog`). None is `row-not-found`, more than one `task-ambiguous`. Return
   `{ kind: 'backlog', dir: <id>, path: 'plans/backlog/<file>' }`, with `domain` when the row frontmatter names one.
   A shaper with such a name is refused `row-not-shapeable`. Every other name goes down the discussion path unchanged.
   Keep `taskOfHead` the one caller-facing door; update its doc comment.
2. In `head-start.mjs` `placeHead`, claim a row task too: call the claim port with `{ projectRoot, row: task.dir, planner: role }`
   for `task.kind === 'backlog'`; `defaultClaimPlanner` passes `--row <id>` in place of `--discussion <dir>` (one
   function, the flag chosen by the input). In `headStartRequest`, `itemKind` is `task.kind` for `plan`, `discussion`
   and `backlog` (today anything not `plan` becomes `discussion`).
3. Rotation: `taskOfHead` is already the rotation's task reader, so a row-bound planner's handoff portfolio starts
   with its row file; add one assertion to the existing rotation case in `head-start.test.mjs` only if no test covers
   the task path there.
4. Tests (extend the owning files, principle 8): row resolution with and without the handle prefix, `row-not-found`,
   `task-ambiguous` for two files of one id, `row-not-shapeable`, a `ds-` name unaffected; `placeHead` passes
   `row` to the claim port and the start request carries `itemKind: 'backlog'`.

## Verify

`node --test test/session-host/head-plan.test.mjs test/session-host/head-start.test.mjs` passes, and
`node --test test/session-host/` stays green.

## Rollback

Revert this phase's commit; nothing outside these four files changes.
