# Phase 15: Specs record the settled behaviour

Parked: first part written (disk-floor refusal, head budget, lead start refusal); the sweep, seat holder, land formats, land gate environment and idle wake specs wait for phases 8, 9, 10, 12-14; lifts: lead

Capability: documentation. Definition of Done question 6: a settled fact goes into the exact area spec, and a settled
decision narrative into its decision-history section. One writer for the four specs, after the code is settled, so no
phase edits a spec while another does.

## Inputs

- Each code phase's land message, its report and its changelog fragment; `docs/platform/governance.md#decision-scope-to-holder-table`
  for which spec holds which decision.
- `docs/platform/supervision/spec.md` (tick sweep, idle wake, lead start refusal), `docs/platform/git/spec.md` (the
  start gate on land, the free of candidates by the tick, the land formats Rust if phase 10 shipped),
  `docs/platform/run-supervisor/spec.md` (the release gate start gate, the seat's named holder),
  `docs/platform/agent-confinement/spec.md` section 9.6 (head cargo directory now has a budget and `reap` keeps it).
- The documentation write door: `fgos doc locate` for each claim, grow the unit that carries it.

## Footprint

`docs/platform/supervision/spec.md`, `docs/platform/git/spec.md`, `docs/platform/run-supervisor/spec.md`,
`docs/platform/agent-confinement/spec.md`.

## Steps

1. For each claim, `fgos doc locate "<claim>"`, edit the located unit; a claim with no unit is requested through the
   admission step, not added as a new file.
2. Write the behaviour (refusal codes, the sweep order and its delivered-worktree rule, the head budget key and the
   reap change, the seat refusal text, the wake rule, the lead start refusal) and one decision-history line per settled
   decision (why the sweep is on the tick, why a head directory is kept by reap, why the format is the land's).
3. Check every code name, path and key against the source before saving; verify links.

## Verify

`node scripts/doc-health.mjs` (or the repository's doc-health test, `test/scripts/doc-health.test.mjs`) passes; each
named test exists (`rg` for it). Owning proof: the doc-health test.

## Rollback

Revert the commit.
