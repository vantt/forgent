# Phase 11: Heads record their own facts

Status: ready. Capability: code:implement. Decisions: A4 (the decider records the fact), D27, criterion 11; owner answer to q-2ce655f3sc (2026-12-05): A, grant at head level.

## Inputs
- Phase 8's verbs; plan.md "Decisions taken in planning".
- `core/skills/fgos-secretary/`, `fgos-supervisor/`, `fgos-shaping/`, `fgos-lead/`, `domains/coding/skills/` (incl. `fgos-coding-planning`, `fgos-coding-shaping`).
- `packages/session-host/contracts/head-permissions.v1.json` (`backlog add` at `head`), `packages/session-host/rust/` (`permissions.rs`), `src/session-host/head-grants.mjs`.
- The owner's answer to q-2ce655f3sc: A, grant at head level (scope: allow rows for the five `fgos backlog` verbs only; no other verb, no `protectedConfigPaths` change).

## Footprint
- `core/skills/fgos-secretary/**`, `core/skills/fgos-supervisor/**`, `core/skills/fgos-shaping/**`, `core/skills/fgos-lead/**`, `domains/coding/skills/**`
- `packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/**`, `src/session-host/head-grants.mjs`, `test/session-host/**`
- generated renders `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`

## Steps
1. Add the grant rows the owner chose (q-2ce655f3sc, option A): `backlog set`, `backlog link`, `backlog import` allow and `backlog show`, `backlog query` read on the `head` persona, beside `backlog add`. Per-kind discipline (steps 2-4) stays in the skills, not in the table.
2. Secretary: life facts (create, drop as `wontfix`, merge, `paused` and its resume, `ceiling`, goal list) through `fgos backlog set|link`.
3. Supervisor: coordination facts only; reads through `fgos backlog query` instead of reading `plans/backlog.md` whole.
4. Shaper, planner, lead: progress facts and links (`source`, `discoveredFrom`) through the door.
5. Remove every instruction that hand-edits a status, stage or link in an item's frontmatter or uses `fgos session write` for a fact.
6. Test in `test/session-host/`: every head persona's `can-i` answer is `allow` for `backlog set|link|import` and read for `backlog show|query`, inherited from `head`.
7. Run `npm run build:skills`.

## Verify
`node --test test/session-host/` and `cargo test -p fgos-session-host permissions` pass; `rg -n "status: in-flight|status: done" core/skills domains/coding/skills` finds no hand-edit instruction.

## Rollback
`git revert` the phase commit and rerun `npm run build:skills`.
