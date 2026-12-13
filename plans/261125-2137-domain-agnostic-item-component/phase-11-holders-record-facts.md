# Phase 11: Heads record their own facts

Status: done (landed 8b49696e1a). Capability: code:implement. Decisions: A4 (the decider records the fact), D27, criterion 11; owner answer to q-2ce655f3sc (2026-12-05): A, grant at head level; D2 of ds-aj3jnoasai, criterion 15.

## Inputs
- Phase 8's verbs; plan.md "Decisions taken in planning".
- `core/skills/fgos-secretary/`, `fgos-supervisor/`, `fgos-shaping/`, `fgos-lead/`, `domains/coding/skills/` (incl. `fgos-coding-planning`, `fgos-coding-shaping`).
- `packages/session-host/contracts/head-permissions.v1.json` (`backlog add` at `head`), `packages/session-host/rust/` (`permissions.rs`), `src/session-host/head-grants.mjs`.
- The owner's answer to q-2ce655f3sc: A, grant at head level (scope: allow rows for the five `fgos backlog` verbs only; no other verb, no `protectedConfigPaths` change).

## Footprint
- `core/skills/**` (the four head skills and `core/skills/_shared/plan-contract.md`), `domains/coding/skills/**`
- `core/instructions/writes-to-main.md`, and its rule renders `AGENTS.md`, `.fgos/instructions/**` (rebuilt by `npm run build:skills`)
- `packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/**`, `src/session-host/head-grants.mjs`, `test/session-host/**`
- generated renders `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`

## Steps
1. Add the grant rows the owner chose (q-2ce655f3sc, option A): `backlog set`, `backlog link`, `backlog import`, `backlog claim` allow and `backlog show`, `backlog query` read on the `head` persona, beside `backlog add`. Per-kind discipline (steps 2-4) stays in the skills, not in the table.
2. Secretary: life facts (create, drop as `wontfix`, merge, `paused` and its resume, `ceiling`, goal list) through `fgos backlog set|link`.
3. Supervisor: coordination facts only; reads through `fgos backlog query` instead of reading `plans/backlog.md` whole.
4. Shaper, planner, lead: progress facts and links (`source`, `discoveredFrom`) through the door.
4a. (D2) Planner: after the plan text lands, flip `ready` with `fgos backlog set plan:<dir> --status ready`, not a second land (`fgos-coding-planning` "No claimed item" step 4, `core/skills/_shared/plan-contract.md` §5). Lead: phase progress and `parked` through `fgos backlog set plan:<dir>#phase-<id>`. Shaper: discussion status changes other than the settled text through `fgos backlog set discussion:<ds-id>`.
4b. (D2) `core/instructions/writes-to-main.md`: a plan status change and a backlog row leave the list of what lands on main; they are store facts rendered at the next checkpoint.
5. Remove every instruction that hand-edits a status, stage or link in an item's frontmatter or uses `fgos session write` for a fact.
6. Test in `test/session-host/`: every head persona's `can-i` answer is `allow` for `backlog set|link|import|claim` and read for `backlog show|query`, inherited from `head` (`claim` is inside the q-2ce655f3sc scope: the door's own verbs, no other verb).
7. Run `npm run build:skills`.

## Verify
`node --test test/session-host/` and `cargo test -p fgos-session-host permissions` pass; `rg -n "status: in-flight|status: done|status: ready" core/skills domains/coding/skills` finds no hand-edit instruction; `npm run build:skills` leaves no diff.

## Rollback
`git revert` the phase commit and rerun `npm run build:skills`.
