# Phase 8 report: hold, label and integrate (steps 2-8)

Status: steps 2-8 done, not committed. Date 2026-12-10. Steps 1 (merge), 9 (`fgos release check`), 10 (`closing.md`) and
11 (host step on the main checkout) are the controller's. Every command ran in the integration worktree with
`CARGO_TARGET_DIR=/var/tmp/fgos-work/target-p8` (removed at the end); `fgos:dev` = `npm run -s fgos:dev --`.

## Commands and results

| Step | Command | Result |
|---|---|---|
| 2 | `fgos:dev internal outside-text scan --protocol 1` -> `before-scan.json` | 10 units, all `unheld`, all in `AGENTS.md` (AgentKit 8, GitNexus 1, MDView 1); `problems: []` (doubled `mdview:START` no longer a problem); `held: []`, `unselectable: []` |
| 2 | `fgos:dev internal start-context table --json` -> `before-table.json` | exit 0, 105 rows, but every row has `tools: []`: nothing is held before capture, so the table cannot carry the before measure. The before bytes are read from the after table (the `before` field), see `start-table.md` |
| 3 | `fgos:dev internal outside-text capture --protocol 1` | `held` 10 (was `unheld`), `unchanged/changed/refused/problems` empty, `cut: ["AGENTS.md"]`; `CLAUDE.md` carried no outside block (untouched); `AGENTS.md` 56,189 -> 35,531 bytes |
| 3 | A1 byte check (script in scratch): each held `<tool>/<unit>.md` found exactly once in the pre-capture `AGENTS.md` copy | 10/10 present byte-for-byte; 9 have `sha256 == scan digest`; GitNexus differs only because its `digest` is the comparison form (stats line dropped): its `textDigest` in `held.json` equals `sha256sum` of the held file (`3fbfd4c0...`). The scan's `span` offsets are not byte offsets (non-ASCII text), so the check used byte search, not the span |
| 4 | label door, one call per unit: `fgos:dev internal context-engine label --protocol 1` with `{root, unit, label}` on stdin, agent channel (no `--as`), `forDigest` from `held.json` | 10/10 `ok=true stored=true`, no refusal; all ten labels `writer: agent` |
| 5 | `npm run build:skills` (after capture) | rc 0, "regenerated AGENTS.md, rules.json, ledger.json"; run again later: "instruction projections already up to date", `AGENTS.md` identical |
| 5 | `scan` after build | `units: []` (zero `unheld`), `problems: []`, `held: 10`; `check` answers `units: []`, exit 0 |
| 6 | `which gitnexus ak mdview` | `gitnexus` absent (and no `.gitnexus/`); `ak` 3.0.0 and `mdview` 0.8.10 installed |
| 6 | `mdview doctor --dry-run` | reports "missing or outdated MDView block in AGENTS.md, CLAUDE.md" (the re-append `--fix` would do) plus two items outside the worktree |
| 7 | `scripts` in scratch from `table --json` after capture -> `start-table.md` | written, no absolute home path |
| 8 | `changelog.d/261201-1234-outside-tool-instructions-held-and-selected.md` | Added / Changed / Removed bullets |
| - | `docs/platform/packaging-distribution/spec.md` 9.1 | brought in line with phase 4 (see below) |

## Labels as written (A7)

| Unit | kind | load | clashesWith / requiresTool / when |
|---|---|---|---|
| agentkit/primary-workflow | clash | off | convention-paths |
| agentkit/orchestration-protocol | clash | off | convention-paths |
| agentkit/documentation-management | clash | off | documentation-door |
| agentkit/skill-workflow-routing | reference | skill | - |
| agentkit/development-rules | reference | skill | - |
| agentkit/process-management | how-to | skill | - |
| agentkit/review-audit-self-decision | how-to | skill | - |
| agentkit/skill-domain-routing | reference | skill | - |
| gitnexus/gitnexus | how-to | inline | requiresTool gitnexus; when persona in code-reviewer, debugger, fullstack-developer, lead, planner |
| mdview/mdview | how-to | skill | requiresTool mdview |

My choices where the plan left room: the five non-clash AgentKit units are all `skill` (one line each in `AGENTS.md`);
GitNexus is `inline` only for personas that edit or review code; MDView is a `skill` line (192 bytes instead of 742).

## Criteria seen in this phase

- **A1 (tracked files of this worktree):** met. `scan` -> zero units, zero problems; `AGENTS.md` carries no outside block
  (no `AGENTKIT-OMP`, `mdview:` or `gitnexus:` marker; the remaining "GitNexus" mentions are fgOS's own gate text);
  `CLAUDE.md` unchanged. Not closed until the controller's host step (step 11) is in `closing.md`.
- **A4 (shaper):** met in the table: a `shaper` head places no unit for any of the five CLIs. Caveat: GitNexus is absent
  here, so its placement is `skipped` for every start by the tool-presence rule; the "shaper does not place GitNexus"
  part is proven here only by the fixture test, not by this table. `development-rules` (label `reference`/`skill`)
  still reaches the shaper as one ~150-byte skill line in `AGENTS.md`, because every CLI reads that file; the table's
  `placed` counts composed text only.
- **A5:** largest `copies` over all rows and units is 1.
- **A7:** met. The three clash units are labelled as required and are placed in 0 of 105 rows (every persona, worker,
  hand-opened and setup start, five CLIs).
- **A8:** not exercised here; owned by the fixture tests.
- **A2 live:** NOT run end to end, deviation below.

## A2 live: what was and was not run

- GitNexus: not installed here, nothing to run (`node .gitnexus/run.cjs analyze` has no `.gitnexus/`). The fixture tests
  of phases 4 and 6 still prove A2 for it.
- `ak kit install`: not run. It installs from a remote registry (network download) and rewrites `.claude/skills`
  across the project; the brief allowed only offline runs and no downloads. Recorded as not run.
- `mdview doctor --fix`: not run. `--dry-run` shows `--fix` also edits the user's global `~/.claude/settings.json`
  (a permission allow-list entry) and deletes `registry.db*` files outside the worktree; neither is mine to change.
  Its dry-run does confirm that the real tool would re-append the MDView block to `AGENTS.md` and `CLAUDE.md`
  after capture, which is exactly the case the second capture would then report.
- Therefore the second capture and "unchanged keeps label, changed pends" were not recorded live. Evidence for A2
  remains `cargo test -p fgos --test outside_text` and `node --test test/setup/outside-labels.test.mjs`.
  The controller or owner can run `mdview doctor --fix` and then `capture` if a live record is wanted.

## Packaging spec 9.1 edits

Scan answer keys (`units`, `held`, `unselectable`, `projectText`, `problems`, `writeLessSwitch`; states `unheld`,
`changed`, `held-but-present`, no `pending`), capture answer keys (`held, unchanged, changed, refused, problems, cut`,
exit 1 on `refused`, `untracked-source-not-held`, `unsafe-path`), `check` (unheld and changed, exit 1), the refusal
`outside-text-route-unavailable` and `OUTSIDE_TEXT_CAPTURE_REFUSED`, the framed line and `--protocol 1`, and that
`fgos init` prints `outsideText` / `outsideTextWarning`.

## Other findings and deviations

1. `before-table.json` is empty of tools by construction (nothing held before capture); the plan's "before" column is
   taken from the `before` measure of the after table. `start-table.md` says so.
2. The table has no per-persona difference in this tree: with GitNexus absent and only skill lines left, all 14 head
   personas, workers, hand-opened and setup show the same 20,464 -> 1,260 bytes (about -19,204, ~-4,801 tokens) for
   every CLI. `~/projects/.claude/rules` is absent on this machine (recorded in the table).
3. After capture the project head of `AGENTS.md` kept five blank lines where the blocks were; I collapsed them to one
   (head text, not a unit). A second `build:skills` left the file identical, so the projection tolerates it.
4. `node --test test/setup/instruction-projections.test.mjs` fails here for the known reason (no host binary / Node
   addon in this shell); not used as proof.
5. The scan's unit `span` is not a byte offset (character offsets on non-ASCII text); consumers needing bytes should not
   slice a file by it.
6. Files written: `AGENTS.md`, `.fgos/instructions/outside/**` (held.json, 10 units, 10 labels, untracked, not ignored),
   `.fgos/instructions/effective/rules.json` (digest changed), the packaging spec, the changelog fragment and
   `reports/{before-scan.json,before-table.json,start-table.md,phase-08-report.md}`.
