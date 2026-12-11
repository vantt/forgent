# Phase 5: The composer places outside units; start table

Capability: `code:implement`. Wave 3, after phase 2, alone in its wave. Phase 4 (wave 4) follows it because it splices this phase's `outsideBlocks[]`.

## Inputs

- Phase 1's ASC spec additions and `start-context.v1.json` changes; phase 2's compiled `origin`.
- `packages/agent-start-context/rust/src/compose.rs` (`selects`, `matches`, budget, record), `ports.rs` (port
  traits), `ace.rs` (reader), `request.rs` (start kinds).
- `apps/fgos/src/wiring/start_context.rs` (the one op `compose`, host adapters, record sink),
  `apps/fgos/tests/start_context.rs`.
- `packages/distribution/contracts/instruction-readers.v1.json` and `outside-tools.v1.json`, read by the host adapter
  only, never by the crate.
- `core/agents/*.yaml`, the personas the table iterates.
- Impact: `impact-analysis: degraded` (gitnexus missing, `tool.missing`, 2026-12-10). List every caller with `rg` and put the list in the phase report; mark that proof weak. `selects` is called at `compose.rs:174` and `:243` and at `head.rs:50`; `agent_file.rs` composes too; `ace.rs:28-37` is the one constructor of the port `Rule` (`ports.rs:10-18`), which has no `origin` yet.

## Files it may write

`packages/agent-start-context/rust/**`, `packages/agent-start-context/goldens/**`,
`apps/fgos/src/wiring/start_context.rs`, `apps/fgos/tests/start_context.rs`.

## Steps

1. **Placement** inside the one selector (`selects` grows a placement result; no second selector). For a rule with
   `origin`:
   - load `off`: placed only for a `hand-opened` start with no `persona` fact whose `when:` matches (assumption 3); never for `setup`, `worker`, `head` or `agent-file`;
   - load `inline`: placed like any rule (standing only at setup, else `when:` must match), and only when
     `ToolPresence` says its `requiresTool` is present;
   - load `skill`: one skill-line block per unit (`- <job>: read <heldPath> when it applies`), standing at setup, else
     when `when:` matches;
   - any outside unit whose twin the start's CLI already reads from an unselectable source is not placed (A5).
   Outside blocks are optional for the budget (never `law`), dropped like other optional rules. The port `Rule` gains an optional `origin` (tool, version, digest, load, job, heldPath), copied in `ace.rs`; every `selects` caller (`compose.rs`, `head.rs`, `agent_file.rs`) moves in this change. For a `setup` start `compose` returns `outsideBlocks[]` (text and source of each standing and skill-line block): the one place that text is rendered.
2. **Ports.** `ToolPresence { present(tool) -> bool }` and `UnselectableSources { twins(agentCli) -> set of (tool,
   unit, digest) }`. The host adapters in `start_context.rs` read the adapter data presence probes and walk the
   ancestor and global reader rows for the start's `agentCli`, read only. A start with no `agentCli` (`setup`, `agent-file`) takes the union of twins over every reader row, so a standing unit written into `AGENTS.md` is not duplicated by an ancestor or project `.claude/rules` twin.
3. **Record.** Each outside block's source is `outside:<tool>/<unit>`. The per-start summary (tool, inline bytes, skill bytes, skipped bytes, unselectable bytes) is declared as Observe attributes and measures in `packages/agent-start-context/rust/observe-kinds.json` and written by `start_context.rs` beside the existing attrs (`:236-290`); `apps/fgos/src/wiring/observe_declarations.rs` loads the file. It is not a field of `start-context.v1`.
4. **Op `table`** on `fgos internal start-context` (`--json`). Rows are start kind (`head`, `worker`, `hand-opened`, `setup`) by persona or role by `agentCli` in the reader data. Head rows iterate the personas of `core/agents/` that the host resolves (`HostPersonas`, `start_context.rs:315-326`); one it cannot resolve (`fgos-placeholder`) is skipped with a named reason. Each row is a dry compose through the same function (the record sink is a no-op for this op). Per tool: before = bytes of every outside unit the CLI reads whole when nothing is held (every held unit's sources the CLI's reader rows cover, counted per source, plus unselectable bytes, capped at the CLI's `maxBytes` per file); after = placed inline + skill lines + the standing and skill lines the setup projection writes into `AGENTS.md` (counted once per CLI that reads it) + unselectable. Tokens = bytes / 4.
5. **Tests.**
   - Crate tests: each placement rule once; a clash unit is never placed for a `setup` or `worker` start; the A3 skill line for an unknown pending unit; clash off for a persona
     start and on for a start without persona; a missing tool skips an inline unit.
   - Goldens under `goldens/` for one outside-carrying opening.
   - `apps/fgos/tests/start_context.rs`: the A4 table for a fixture (a `shaper` places neither a GitNexus-dependent
     edit unit nor `development-rules`), and the A5 fixture (Claude Code in a main-like checkout with an ancestor
     `.claude/rules` holding AgentKit's files, and in a linked worktree). Every held unit is counted at most once
     across the files it reads after capture, the unselectable sources and the composed text. Codex, pi and agy are
     counted by their reader rows.

## Verify

`cargo test -p fgos-agent-start-context && cargo test -p fgos --test start_context` green. Pass: green, and every
existing golden is unchanged except the new outside one. A set with no outside unit composes byte-identical openings.

## Rollback

Revert the phase merge. With no held unit, compose output is unchanged, so nothing else to undo.

<!-- Updated: Validation Session 1 - placement gate by start kind, Rule port origin, outsideBlocks, Observe summary, table rows -->
