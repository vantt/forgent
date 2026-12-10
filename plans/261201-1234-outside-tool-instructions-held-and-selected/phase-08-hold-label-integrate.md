# Phase 8: Hold this repository's outside text, label it, integrate and gate

Parked: owner answer q-bymeisyqf3, this plan is run by fg-server, not fg-server2, so its lead here was stopped; lifts: secretary

Capability: `code:test`. Wave 5, after phases 1-7.

## Inputs

- The seven phase branches and their reports; `plan.md` criteria 1-8.
- Discussion O5 (the five AgentKit units that clash, each with the fgOS rule it clashes with) and F10 (the ten units
  and their sizes).
- `plans/261122-1946-agent-start-context/reports/start-token-table.md`, the earlier table's format and measure.
- `changelog.d/README.md` (fragment scheme).

## Files it may write

`AGENTS.md`, `CLAUDE.md`, `.fgos/instructions/outside/**`, `.fgos/instructions/effective/**`,
`changelog.d/261201-1234-outside-tool-instructions-held-and-selected.md`,
`plans/261201-1234-outside-tool-instructions-held-and-selected/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order. Build the dev host
   (`npm run fgos:dev -- <verb>` runs working-tree code; rule `legacy-node-cli-boundary`).
2. Record "before": `npm run fgos:dev -- internal outside-text scan --json` and
   `npm run fgos:dev -- internal start-context table --json` on the merged tree before capture. Save both to
   `reports/before-scan.json` and `reports/before-table.json`.
3. Capture: `npm run fgos:dev -- internal outside-text capture`. Expect ten units: MDView 1, GitNexus 1 (sources
   `AGENTS.md` and `CLAUDE.md` if the worktree's `CLAUDE.md` carries it), AgentKit 8. Check byte-for-byte equality
   against the before spans (A1).
4. Label the ten units inline in this session through the label door (this session is the in-process labeler). Use
   `--prompt` per unit and write each label through `label`. The five O5 units get kind `clash`, each naming its fgOS
   rule (A7): `primary-workflow` with `convention-paths` / the plan contract, `orchestration-protocol` with
   `convention-paths`, `skill-workflow-routing` with `fgos-routing`'s stage order, `documentation-management` with
   `documentation-door`, and `development-rules` with the co-author trailer rule. Use the ids the label door accepts
   as in-force. GitNexus depends on tool `gitnexus` with a `when:` that keeps it off for personas that never edit
   code. MDView depends on tool `mdview`.
5. Compile and render: `npm run build:skills`. `AGENTS.md` keeps only fgOS's managed block (with any standing outside
   unit and skill lines) and the project head. `CLAUDE.md` keeps its own lines and the import. Then `scan` answers zero
   `unheld` (A1).
6. A2 live: where `gitnexus`, `ak` and `mdview` are installed on this machine, run `node .gitnexus/run.cjs analyze`
   (it re-appends its block), `ak kit install` with the targets this checkout already uses, and `mdview doctor --fix`,
   in the integration worktree. Then run capture again and record the report (unchanged units keep labels, changed
   ones pend and are labelled again in this session). A tool not installed is recorded as such; the fixture tests of
   phases 4 and 6 still prove A2.
7. Write `reports/start-table.md` from `table --json` after capture, in the earlier table's format: per persona and
   CLI, per tool, before and after bytes and tokens. It also lists the unselectable `~/projects/.claude/rules` row
   with its size (D10). Check A4 (shaper) and A7 (no clash unit placed for any persona).
8. Write the changelog fragment (user-visible: outside instructions are held and selected; the doctor row; the
   SessionStart line).
9. The lead runs `fgos release check --worktree <integration worktree>`.
10. Walk criteria 1-8 and record, for each, the command and its result in `reports/closing.md`. A `debt-ok`
    criterion not met is named debt, and the lead asks the secretary to open its row. Also record that `p-7eb9e65b`
    may narrow to hooks and `settings.json` (D11), for the secretary.
11. After land, the host step: the supervisor runs
    `fgos internal outside-text capture --root /home/vantt/projects/forgent` for the main checkout's gitignored
    AgentKit `.claude/rules` copy. The lead raises `coordination-help` for the permission row first. If F11 (dirty
    `AGENTS.md`/`CLAUDE.md` in main) is still present when the land is attempted, raise it the same way before
    landing.

## Verify

The gate passes on the integrated tree, `scan` answers zero `unheld`, and `reports/closing.md` lists every criterion
with its evidence.

## Rollback

`git checkout <base> -- AGENTS.md CLAUDE.md`, remove `.fgos/instructions/outside/`, recompile
(`npm run build:skills`). For the main-checkout host step, copy the held AgentKit files back into
`.claude/rules/`, or run `ak kit install` again.
