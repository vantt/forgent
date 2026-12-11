# Phase 6 report: setup relabels a changed digest through the run door

Status: done, not committed. Date 2026-12-10.

## What changed

- `src/setup/outside-labels.mjs` (new): `relabelPending(projectRoot, captured, { write })` and `parseLabelJson`.
  - Pending = units in the capture answer's `held` and `changed` lists whose `<unit>.label.json` does not already carry
    `forDigest` equal to the unit's digest. `unchanged` units are never listed, so an unchanged digest is never re-run (A2).
    No pending unit: returns at once, nothing is asked.
  - Asks `fgos dispatch decide --for review --json` once. On `out-of-process`: per pending unit, sequentially, gets the
    prompt (`internal context-engine label --prompt <ref>`), runs `fgos run "<prompt>" --capability review --json
    [--provider <executorId>]` (no `--writes`, read-only, the run door's own timeout), reads
    `data.results[-1].runResult.agentClaim.summary`, parses the label JSON (whole text, fenced block, or outer braces),
    drops any `writer` field, and writes it through the label door with no `--as` (agent channel, so an agent label
    cannot make a unit standing).
  - Any other answer (or no host): writes nothing and prints one line per pending unit:
    `outside unit <tool>/<unit> awaits a label: fgos internal context-engine label --prompt <tool>/<unit>`.
  - A failed run, an unparsable answer or a refused label leaves the unit pending and prints one reported line; the
    function never throws on labelling, so setup still succeeds (pending units load as skill lines, D6).
- `test/setup/outside-labels.test.mjs` (new, 5 tests) with a stand-in host script (records calls, answers the three
  doors): unavailable prints lines and runs nothing; out-of-process runs once per held/changed unit, read-only, agent
  channel, writer stripped, unchanged unit untouched; a unit already labelled for its digest asks nothing; bad answer and
  refused label stay pending and are reported; label JSON parsing.

## Callers evidence (rg; GitNexus absent, impact-analysis degraded, evidence weak)

New symbols only; no existing symbol changed. `rg relabelPending src` finds only its definition.

## Verify

- `node --test test/setup/outside-labels.test.mjs`: 5 passed.
- `node --test test/setup/instruction-projections.test.mjs`: 6 pass, 19 fail, all from the missing Node native addon in
  this shell (`git-addon-unavailable`, documented in phase 4 report); that file and its subject are untouched by this phase.
  Not re-run through the scratch launcher (no cargo build, disk tight); phase 4 recorded 25 green with it.

## Open: call site (needs widening, NEEDS_CONTEXT)

Phase 4 did not leave the call: `computeInstructionProjection` in `src/setup/instruction-projections.mjs` (line ~426) runs
`captureOutsideText` but never calls `relabelPending`. The phase allows widening by that one line through
`fgos supervisor widen`: after `const outside = ...captureOutsideText(projectRoot)`, call
`if (outside) relabelPending(projectRoot, outside);` (import from `./outside-labels.mjs`). Order matters: label before
`compileRuleSet`, so labels land in the same compile. Until then the module is proven by its own tests but not wired.
Note `compute` is also used by `materialize`/`build:skills`; with the default `write` the lines go to stdout.

## Deviations

1. Pending is decided by reading the label file's `forDigest` (a read of ACE's store layout, `toolDir` rule duplicated in
   JS: `unknown:x` -> `unknown-x`), because the capture answer lists `held-but-present` units too and would otherwise
   re-run a unit labelled in an earlier setup.
2. The decide answer is read as `data.mechanism` / `data.executorId` of the `--json` envelope (or top level); not
   confirmed against a live host here.

Status: DONE_WITH_CONCERNS (call site needs the one-line widening in instruction-projections.mjs)
