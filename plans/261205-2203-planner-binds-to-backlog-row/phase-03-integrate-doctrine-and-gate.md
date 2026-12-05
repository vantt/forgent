# Phase 3: Doctrine, docs and the full gate on the integrated tree

Capability: `code:implement`.

## Inputs

- `plans/261205-2203-planner-binds-to-backlog-row/plan.md` (criteria 4 to 6, Unattended run)
- Branches of phases 1 and 2
- `core/instructions/head-first-step-planner.md` (the planner's opening first step)
- `packages/agent-start-context/goldens/opening/planner-task*.txt` and `packages/agent-start-context/rust/tests/goldens.rs`
- `core/skills/fgos-supervisor/SKILL.md` "Standing order: the next step's planner"
- `core/skills/fgos-secretary/SKILL.md` (the routing table rows for a settled topic)
- `domains/coding/skills/fgos-coding-planning/SKILL.md` "No claimed item: the plan path"
- `docs/platform/session-host/spec.md` "Task binding"; `changelog.d/README.md`

## Files it may write

`core/instructions/head-first-step-planner.md`, `packages/agent-start-context/goldens/opening/planner-task*.txt`,
`core/skills/fgos-supervisor/SKILL.md`, `core/skills/fgos-secretary/SKILL.md`,
`domains/coding/skills/fgos-coding-planning/SKILL.md`, `docs/platform/session-host/spec.md`,
`changelog.d/261205-2203-planner-binds-to-backlog-row.md`, `plans/backlog/p-7voq66pfrn-*.md`, and this plan directory.
Generated surfaces (`.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`,
`.fgos/instructions/effective/rules.json`, `AGENTS.md`) are rebuilt by `land.regenerate`, never edited.

## Steps

1. Merge the phase 1 and 2 branches into one integration worktree.
2. `head-first-step-planner.md`: "Read the discussion or the backlog row you are bound to, write ..."; update the
   planner goldens to the new text (regenerate them the way `goldens.rs` documents; never hand-edit other goldens).
3. Supervisor skill, standing-order step: when the step names a backlog row that is `proposed` and has a `Done when`
   section and no settled discussion, start `fgos session start planner --name <row id>` (after the same
   `fgos session list` live-planner check); keep the `coordination-help` raise only for a step whose row lacks a
   `Done when` (it needs shaping). Treat `held-claimed` and `row-not-proposed` as the existing claim refusals.
4. Secretary skill: a request that is a clear row with a `Done when` needs no shaper; raise it as ready work, and the
   supervisor starts its row planner. One line, no new procedure.
5. Planning skill "No claimed item": step 1 reads the settled discussion or the bound backlog row; `source:` lists the
   row id.
6. `docs/platform/session-host/spec.md` "Task binding": a planner also binds to `plans/backlog/<id>-*.md` by the name
   `p-<id>` (refusals `row-not-found`, `task-ambiguous`, `row-not-shapeable`), claimed by
   `internal claim-planner --row`. Add one dated line to its "Lịch sử quyết định" naming the owner's answer id.
7. `changelog.d/` fragment per `changelog.d/README.md`.
8. Run the host steps in the plan's Unattended run: the release check, then the live proof start of
   `planner --name p-7voq66pfrn` (its opening must show `# Task` with the row path, and the row on origin must carry
   `planner` and `host`), then ask the supervisor to stop it.
9. Set row `p-7voq66pfrn` to `done` with the plan dir in its notes, in the land of this phase.

## Verify

`fgos release check --worktree <integration worktree>` passes (`npm test` and `cargo test --workspace`), and the live
proof shows the row path in the planner's opening. `grep -n "p-<id>\|backlog row" core/skills/fgos-supervisor/SKILL.md`
shows the new step.

## Rollback

Revert the integration merge commit on main; the row's `planner`/`host` keys are harmless extra frontmatter.
