# Phase 11: Heads record their own facts

Parked: new head grants for the `fgos backlog` write verbs await the owner; lifts: q-2ce655f3sc

Status: parked. Capability: code:implement. Decisions: A4 (the decider records the fact), D27, criterion 11.

## Inputs
- Phase 8's verbs; plan.md "Decisions taken in planning".
- `core/skills/fgos-secretary/`, `fgos-supervisor/`, `fgos-shaping/`, `fgos-lead/`, `domains/coding/skills/` (incl. `fgos-coding-planning`, `fgos-coding-shaping`).
- `packages/session-host/contracts/head-permissions.v1.json` (`backlog add` at `head`), `packages/session-host/rust/` (`permissions.rs`), `src/session-host/head-grants.mjs`.
- The owner's answer to q-2ce655f3sc.

## Footprint
- `core/skills/fgos-secretary/**`, `core/skills/fgos-supervisor/**`, `core/skills/fgos-shaping/**`, `core/skills/fgos-lead/**`, `domains/coding/skills/**`
- `packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/**`, `src/session-host/head-grants.mjs`, `test/session-host/**`
- generated renders `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`

## Steps
1. Add the grant rows the owner chose (option A: `backlog set`, `backlog link`, `backlog import` allow and `backlog show`, `backlog query` read at `head`; option B: per persona with `args` limits).
2. Secretary: life facts (create, drop as `wontfix`, merge, `paused` and its resume, `ceiling`, goal list) through `fgos backlog set|link`.
3. Supervisor: coordination facts only; reads through `fgos backlog query` instead of reading `plans/backlog.md` whole.
4. Shaper, planner, lead: progress facts and links (`source`, `discoveredFrom`) through the door.
5. Remove every instruction that hand-edits a status, stage or link in an item's frontmatter or uses `fgos session write` for a fact.
6. Test in `test/session-host/`: each persona's `can-i` answer for the five verbs matches the chosen option.
7. Run `npm run build:skills`.

## Verify
`node --test test/session-host/` and `cargo test -p fgos-session-host permissions` pass; `rg -n "status: in-flight|status: done" core/skills domains/coding/skills` finds no hand-edit instruction.

## Rollback
`git revert` the phase commit and rerun `npm run build:skills`.
