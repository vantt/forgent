# Phase 1: Session-host §8.9 lead workflow rows

Row `p-ddnlv3ebgt`. Wave 1.

## Inputs
- `packages/session-host/contracts/head-permissions.v1.json` lines about `workflow propose|status|start|gate` (lead persona).
- `packages/run-supervisor/contracts/head-request.v1.json` entries `workflow start`, `workflow gate` (what each does, refusals).
- `docs/platform/session-host/spec.md` §8.9 table; `docs/platform/run-supervisor/spec.md` decision history entry of 2026-12-18 (the facts already stated there).
- Run `fgos doc locate "lead workflow propose status start gate head relay verbs"` first and grow the unit it names; create no new document.

## Footprint
`docs/platform/session-host/spec.md`

## Steps
1. Read the four permission rows: `propose` and `status` are `read: true`; `start` and `gate` carry `policy: node` (through the relay).
2. Add rows to the §8.9 table: `workflow propose`, `workflow status` (reads, not tickets) and `workflow start` (answers at once within the verb limit), `workflow gate` (ticket, as `land`). Who: lead only. Link the run-supervisor spec rather than copying the arguments.
3. State the one-line own-worktree rule (`<plan dir>-plan`, `<plan dir>-p<NN>`) by link, not by copy.

## Verify
`rg "workflow (propose|status|start|gate)" docs/platform/session-host/spec.md` shows the four rows; the rows' access matches the JSON (read by eye against the file, then `fgos coding test run --base <branch point>` for affected tests; docs checks run there).

## Rollback
Revert the commit.
