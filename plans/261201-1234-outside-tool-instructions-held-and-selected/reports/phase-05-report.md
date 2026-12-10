# Phase 5 report: the composer places outside units; the start table

Status: done, not committed. Date 2026-12-10.

## What changed

- Crate `fgos-agent-start-context`:
  - `ports.rs`: `Rule.origin: Option<RuleOrigin>` (tool, version, digest, load `inline|skill|off`, job, heldPath,
    requiresTool); ports `ToolPresence` and `UnselectableSources` (`twins(agentCli | none) -> (tool, unit, digest)`),
    both optional fields of `Ports` (none = every tool present, no twins). `ace.rs` copies `origin` (the one
    constructor of the port `Rule`).
  - `outside.rs` (new): `place` (the outside half of the one selector), the skill-line format, `OutsideBlock`,
    `OutsideSummary` (per tool inline / skill / skipped / unselectable bytes and the outcome per unit), `summarize`.
  - `compose.rs`: `selects(rule, request, ports)` now answers a `Placement`; `rule_candidate` builds the block (`rule:<id>`
    for an fgOS rule, `outside:<toolDir>/<unit>` for a unit, optional for the budget); a setup start answers
    `outside_blocks` and keeps held units out of `blocks`/`matched`; `StartContext.outside` and `StartRecord.outside`.
    `head.rs` moved to the new `selects`. `agent_file.rs` calls no selector (it carries no rule) and is unchanged; an agent
    file never places outside units.
  - `observe-kinds.json`: attr `fgos.start.context.outside` and four measures `outside_{inline,skill,skipped,unselectable}_bytes`.
- Host (`apps/fgos/src/wiring/start_context.rs` plus a new folder `start_context/`):
  - `run` split into `compose_start` (one composition used by a real start and the table's dry compose), the answer adds
    `outsideBlocks` for a setup start only, the Observe sink writes the outside attr and measures only when the set holds
    an outside unit.
  - `start_context/outside.rs`: `HostPresence` (probes of `outside-tools.v1`: command through `fgos_process::spawn::resolve_program`,
    or project file), `HostTwins` (the outside-text scan's unselectable files, per CLI, union when no CLI), reader rows of
    `instruction-readers.v1`. Both adapters are built only when the rule set holds an outside unit.
  - `start_context/table.rs`: op `table [--json] [--root]`.
- Tests: `tests/outside_placement.rs` (7, new module), `goldens.rs` (+1, golden `goldens/opening/shaper-plain-outside.txt`, note in
  `goldens/NOTES.md`), `apps/fgos/tests/start_context.rs` (+3). Existing goldens and vectors are unchanged.

## Placement rules as built (and where they differ from the spec text)

| Label | Setup start (AGENTS.md projection) | Any other start |
|---|---|---|
| inline | only when `when:` is empty (standing; only an owner label can make it so) | only when `when:` is non-empty and matches |
| skill | always (one line) | never |
| off (clash) | never | inline, only for `hand-opened` with no `persona` fact, and its `when:` must match |

Then, for every placed unit: missing tool (`ToolPresence`) -> skipped; a twin the CLI reads from a source above the project
(same tool and unit for a known tool, same digest for `unknown:*`) -> unselectable. `agent-file` never places.

Deviations to settle (spec edits are outside this phase's files):

1. **Skill lines are written at setup only.** Spec 3.1 and the phase text say "standing at setup, else when `when:` matches".
   Doing both would put the same line in AGENTS.md (every CLI reads it) and in the start, which breaks A5 (no unit loaded
   twice). The phase 1 vector `setup-outside-blocks.json` already expects a skill unit with a `when:` in a setup answer,
   which only this reading satisfies. Inline units are likewise disjoint: empty `when:` at setup, non-empty elsewhere. So a
   skill unit's `when:` is never evaluated. ASC spec 3.1 table needs that one-line change.
2. **A clash unit, once its gate opens, is placed inline** (like any rule), not as a skill line. Reversible by one arm of `place`.
3. The skill line is the vector's format `- <job> (held outside text of <tool>; read <heldPath> when it applies)\n`, not
   the phase text's `- <job>: read ...`; the contract vector is the authority and `compose` is the only renderer.

## Table op

`fgos internal start-context table [--json] [--root <dir>]` (plain output without `--json`, not a framed line; reads no stdin).
Rows: start kind (`head` per persona of the agent-definition tiers, `worker` per live role, `hand-opened`, `setup`) by agent CLI of
`instruction-readers.v1` that has an adapter. Each row is a dry compose (record sink no-op, no contributors). Per tool:
before = held units' sources the CLI's reader rows cover (per source, cut at `maxBytes` per file, `AGENTS.md` imported by
`CLAUDE.md` counts for Claude) + files above the project; after = placed inline + skill lines + AGENTS.md lines once for a CLI
that reads `AGENTS.md` + files above the project + any unit still in a project file; tokens = bytes / 4. Each unit lists
`placed` and `copies` (composed, agentsMd, aboveProject, projectFiles); the A5 test asserts `copies <= 1` for every row.
A persona the host cannot read or compose is in `skipped` with its reason (the test uses an unreadable definition: in this
tree `fgos-placeholder` resolves, so it is listed as a normal row).

Approximations: a file above the project reports its size, not each unit's, so its bytes are split evenly among the units
found in it; `maxBytes` is applied to held units only, not to those files. A missing `AGENTS.md` is treated as present
(the setup projection writes it).

## Callers evidence (rg; GitNexus absent, impact-analysis degraded, evidence weak)

- `selects`: `compose.rs` (generic) and `head.rs` (opening); both moved. `agent_file.rs` never called it.
- port `Rule` constructors: `ace.rs`, tests `compose_vectors.rs`, `goldens.rs` (moved, `origin: None`). No other crate builds one.
- `Ports { .. }` literals: `apps/fgos/src/wiring/start_context.rs` (now in `compose_start`), the two crate test files (moved).
- `StartContext` / `StartRecord` constructors: `compose.rs` only; readers `start_context.rs`, table.

## Verify (CARGO_TARGET_DIR outside the repo; removed at the end)

- `cargo test -p fgos-agent-start-context`: green (compose_vectors 5, goldens 4, outside_placement 7).
- `cargo test -p fgos --test start_context`: 6 green. `cargo test -p fgos-agent-context-engine`: green.
- `cargo fmt --check`, `cargo clippy -p fgos-agent-start-context -p fgos --tests`: no warning in these files.
- `FGOS_HOST_BIN=<built fgos> node --test test/architecture.test.mjs`: 85 pass, 1 fail (A4 boundary guard, needs the Node
  native addon, same failure phase 2 recorded). The door rows flagged my first draft (a PATH search and a `core/agents` listing
  in the host); both now go through the process door's `resolve_program` and the host's persona list.
- Existing goldens unchanged; a rule set with no outside unit composes byte-identical openings and writes no extra record field.

## Deviations and notes

1. New files under `apps/fgos/src/wiring/start_context/` (`outside.rs`, `table.rs`) rather than only the one listed file, to
   keep the module under size; same module, no other file touched.
2. `instruction-readers.v1` rows are parsed again in the host (`Readers` in `outside_text.rs` keeps its rows private and that
   file is outside this phase). An accessor there would let the host drop the second parse.
3. Plan files not edited here but stale after this phase: ASC spec section 3.1 (point 1 above); section 8.1 should say the op
   answers plain text or `--json`, not a framed line.
