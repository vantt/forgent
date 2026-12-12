# Phase 12: Integration kit: schema and guide block

Parked: code done on branch domain-agnostic-item-component/p12 (tip 957ac33d8d); the AGENTS.md managed block and .fgos/instructions/effective/rules.json need a render that needs the native addon, which no head sandbox loads; lifts: q-eiocqdtu5u

Status: ready. Capability: code:implement. Decisions: D27 (4) narrowed by D33 (gateway MCP out, row 54), criterion 9.

## Inputs
- Phase 8's `fgos backlog --help --json`; phase 4's contracts.
- `core/instructions/` (how a unit is declared and rendered into AGENTS.md and `.fgos/instructions/effective/rules.json`).

## Footprint
- `packages/work-item/contracts/backlog-door.v1.json`
- `core/instructions/work-item-door.md`, `core/instructions/index.yaml` (or the file that declares units, found in step 1)
- generated `AGENTS.md`, `.fgos/instructions/**`

## Steps
1. Find where instruction units are declared and rendered; if the index is another file, record it in the report and use it (the footprint's `index.yaml` stands for it).
2. Write `backlog-door.v1.json`: each verb, its arguments, its JSON answer and its refusal codes, generated from or checked against `fgos backlog --help --json` by a test, so the two cannot drift.
3. Write `core/instructions/work-item-door.md`: a short guide for any agent: read facts with `fgos backlog show|query`, write with `set|link`, never hand-edit rendered fields; without fgOS, edit markdown and the reverse load imports it at land.
4. Declare the unit with the existing mechanism and regenerate AGENTS.md and the effective rules.
5. A test that the schema's verb list equals the help's.

## Verify
The schema test passes; `rg -n "work-item-door" AGENTS.md` finds the rendered block.

## Rollback
`git revert` the phase commit and regenerate the instructions.
