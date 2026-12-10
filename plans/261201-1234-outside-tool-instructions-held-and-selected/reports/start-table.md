# Start table: outside text of this repository, before and after

Measured 2026-12-10 on the integration worktree of plan 261201-1234-outside-tool-instructions-held-and-selected, with `npm run fgos:dev -- internal start-context table --json`. Tokens are bytes / 4 (the earlier table's measure, `plans/261122-1946-agent-start-context/reports/start-token-table.md`).

## How it was measured

- **Before** is the `before` measure of each tool in the table taken after capture (the bytes of the original sources of the units, as the CLI's reader rows cover them: every CLI that reads `AGENTS.md` read all ten units whole at start). `reports/before-table.json` is the table taken on the merged tree before capture: nothing was held yet, so it lists no tool rows and cannot carry the measure.
- **After** is the table on the same tree after capture, labelling and `npm run build:skills`: the units are held under `.fgos/instructions/outside/`, `AGENTS.md` carries one skill line per skill-labelled unit, and inline units are composed per start.
- Each row is a dry compose of one start kind by one agent CLI (head per persona of `core/agents/`, worker per role, hand-opened, setup). `before`/`after` are outside bytes per tool; `placed` units are named in the unit lists below. Four personas named in domain registries have no agent definition and are listed as skipped by the op.
- GitNexus is not installed on this machine, so the composer skips its unit for every start (tool absent); its "after" is 0 for that reason as well as for the label. The A4 shaper check on GitNexus is therefore vacuous here; the fixture tests (`cargo test -p fgos --test start_context`) own it.

## Per start and agent CLI (bytes, before -> after)

Rows with the same numbers are merged; members are listed.

| Start (members) | CLI | AgentKit | GitNexus | MDView | Total before | Total after | Net bytes | Net ~tokens |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 14 starts: head code-reviewer, head council-assumptions, head council-feedback-loops, head council-ship-maintain, head debugger, head docs-manager, head fgos-placeholder, head fullstack-developer, head lead, head planner, head researcher, head secretary, head shaper, head supervisor | agy | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 5 starts: worker advisor, worker helper, worker implementer, worker researcher, worker reviewer | agy | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| hand-opened | agy | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| setup | agy | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 14 starts: head code-reviewer, head council-assumptions, head council-feedback-loops, head council-ship-maintain, head debugger, head docs-manager, head fgos-placeholder, head fullstack-developer, head lead, head planner, head researcher, head secretary, head shaper, head supervisor | claude | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 5 starts: worker advisor, worker helper, worker implementer, worker researcher, worker reviewer | claude | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| hand-opened | claude | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| setup | claude | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 14 starts: head code-reviewer, head council-assumptions, head council-feedback-loops, head council-ship-maintain, head debugger, head docs-manager, head fgos-placeholder, head fullstack-developer, head lead, head planner, head researcher, head secretary, head shaper, head supervisor | codex | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 5 starts: worker advisor, worker helper, worker implementer, worker researcher, worker reviewer | codex | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| hand-opened | codex | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| setup | codex | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 14 starts: head code-reviewer, head council-assumptions, head council-feedback-loops, head council-ship-maintain, head debugger, head docs-manager, head fgos-placeholder, head fullstack-developer, head lead, head planner, head researcher, head secretary, head shaper, head supervisor | omp | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 5 starts: worker advisor, worker helper, worker implementer, worker researcher, worker reviewer | omp | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| hand-opened | omp | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| setup | omp | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 14 starts: head code-reviewer, head council-assumptions, head council-feedback-loops, head council-ship-maintain, head debugger, head docs-manager, head fgos-placeholder, head fullstack-developer, head lead, head planner, head researcher, head secretary, head shaper, head supervisor | pi | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| 5 starts: worker advisor, worker helper, worker implementer, worker researcher, worker reviewer | pi | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| hand-opened | pi | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |
| setup | pi | 16,867 -> 1,068 | 2,855 -> 0 | 742 -> 192 | 20,464 | 1,260 | -19,204 | ~-4,801 |

## Placement of each unit (after)

| Unit | placed by start kind (count of start x CLI rows) |
|---|---|
| agentkit/development-rules | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skill x5 |
| agentkit/documentation-management | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skipped x5 |
| agentkit/orchestration-protocol | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skipped x5 |
| agentkit/primary-workflow | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skipped x5 |
| agentkit/process-management | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skill x5 |
| agentkit/review-audit-self-decision | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skill x5 |
| agentkit/skill-domain-routing | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skill x5 |
| agentkit/skill-workflow-routing | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skill x5 |
| gitnexus/gitnexus | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skipped x5 |
| mdview/mdview | head:skipped x70, worker:skipped x25, hand-opened:skipped x5, setup:skill x5 |

"skipped" means the composer places nothing for that start. A `skill`-labelled unit is written once as a one-line pointer into `AGENTS.md` at setup, which every CLI reads, so it appears in `by.agentsMd` of the json (about 150 bytes each) and is counted in the "after" bytes of heads, not in `placed`.

## Checks

- **A4 (shaper):** a `shaper` head start places neither `gitnexus/gitnexus` nor `agentkit/development-rules` for any of the five CLIs; the only units it places are: none. (`development-rules` still reaches it as its one `skill` line in `AGENTS.md`, which is the label the plan asks for.)
- **A7 (clash units):** `primary-workflow`, `orchestration-protocol`, `documentation-management` are placed in 0 rows (every persona, worker, hand-opened and setup start, five CLIs): none.
- **A5 (no unit loaded twice):** the largest `copies` over every row and unit is 1.

## Unselectable row

`~/projects/.claude/rules` (the machine-level folder Claude Code reads above the project, D10): absent on this machine on 2026-12-10, so it contributes 0 bytes to every row. The table lists such a file under `aboveProject`; it is read for its size and never written.

## Skipped

- head buyer-channel-skeptic: persona-unresolved: no agent definition names it
- head offer-pricing-critic: persona-unresolved: no agent definition names it
- head solo-capacity-checker: persona-unresolved: no agent definition names it
- head value-chain-strategist: persona-unresolved: no agent definition names it
