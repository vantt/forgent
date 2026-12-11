# Phase 8: Hold this repository's outside text, label it, integrate and gate

Capability: `code:test`. Wave 6, after phases 1-7.

## Inputs

- The eight phase branches (1-7 and 9) and their reports; `plan.md` criteria 1-10.
- Discussion O5 (the AgentKit units that clash; three have an in-force rule to name, two are `reference`) and F10 (the ten units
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
3. Capture: `npm run fgos:dev -- internal outside-text capture`. The worktree has no `.claude/rules` (gitignored, `.gitignore:65`), so AgentKit's eight units come from the `AGENTKIT-OMP:engineer` block of `AGENTS.md` (`:571`); the main checkout's folder copies are captured by the host step in step 11 through their held twins. Expect ten units: MDView 1, GitNexus 1 (sources
   `AGENTS.md` and `CLAUDE.md` if the worktree's `CLAUDE.md` carries it), AgentKit 8. Check byte-for-byte equality
   against the before spans (A1).
4. Label the ten units inline in this session through the label door (this session is the in-process labeler). Use
   `--prompt` per unit and write each label through `label`. The three O5 units whose clash target is an in-force rule get kind `clash`, each naming it (A7): `primary-workflow` with `convention-paths`, `orchestration-protocol` with `convention-paths`, `documentation-management` with `documentation-door`. `skill-workflow-routing` and `development-rules` name no in-force rule (`fgos-routing` is a skill, no co-author-trailer rule exists), so they get kind `reference`, load `skill`. Use the ids the label door accepts as in-force. Standing labels are the owner's alone; this session labels as the agent channel. GitNexus depends on tool `gitnexus` with a `when:` that keeps it off for personas that never edit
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
   CLI, per tool, before and after bytes and tokens. It also lists the unselectable `~/projects/.claude/rules` row with its size (D10; the file is absent on this machine, 2026-12-10: record that). Reports are committed: write home paths as `~/...`, never an absolute home path. Check A4 (shaper) and A7 (no clash unit placed for any persona, `worker` or `setup` start).
8. Write the changelog fragment (user-visible: outside instructions are held and selected; the doctor row; the SessionStart line; `detected_harnesses` no longer lists bee and the manifest drops `agentsMdReadError`).
9. The lead runs `fgos release check --worktree <integration worktree>`.
10. Walk criteria 1-10 and record, for each, the command and its result in `reports/closing.md`. A `debt-ok`
    criterion not met is named debt, and the lead asks the secretary to open its row. Also record that `p-7eb9e65b`
    may narrow to hooks and `settings.json` (D11), for the secretary.
11. After land, the host step: the supervisor runs
    `fgos internal outside-text capture --root /home/vantt/projects/forgent` for the main checkout's gitignored
    AgentKit `.claude/rules` copy. The lead raises `coordination-help` for the permission row first. Recheck F11 (dirty `AGENTS.md`/`CLAUDE.md` in main; clean at validation) just before the land and raise it the same way if present. The host step is a named closing condition of A1: `reports/closing.md` carries its output, and A1 is not marked met without it.

## Verify

The gate passes on the integrated tree, `scan` answers zero `unheld`, and `reports/closing.md` lists every criterion
with its evidence.

## Rollback

`git checkout <base> -- AGENTS.md CLAUDE.md`, remove `.fgos/instructions/outside/`, recompile
(`npm run build:skills`). For the main-checkout host step, copy the held AgentKit files back into
`.claude/rules/`, or run `ak kit install` again.

<!-- Updated: Validation Session 1 - wave 6, A7 targets, worktree AgentKit source, redaction, closing condition -->
