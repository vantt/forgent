# Phase 6: Setup relabels a changed digest through the run door

Capability: `code:implement`. Wave 5, after phases 2 and 4. Runs beside phase 7.

## Inputs

- Phase 2's label door (`fgos internal context-engine label`, `--prompt <tool>/<unit>`); phase 4's capture answer
  (which units are pending).
- The run door contract and the dispatch decide door (AGENTS.md sections "Run Door Contract" and "Dispatch Decide
  Door"): `fgos dispatch decide --for review --json`, then `fgos run "<prompt>" --provider <executorId> --capability
  review --json` only when the answer is `out-of-process`. Read the result at
  `data.results[-1].runResult.agentClaim.summary`.
- `src/setup/instruction-projections.mjs` (phase 4's capture call; `runHostRoute`).

## Files it may write

`src/setup/outside-labels.mjs`, `test/setup/outside-labels.test.mjs`.

Phase 4 owns `instruction-projections.mjs`. This phase exports one function, `relabelPending(projectRoot, captured)`.
Its one call site sits in `computeInstructionProjection` right after capture. If phase 4 did not leave that call,
widen by that one line through `fgos supervisor widen` (a direction, not an owner question).

## Steps

1. `relabelPending` takes the capture answer's pending units. It asks `decide` once for `review`. On `out-of-process`
   it runs one read-only `fgos run` per pending unit with the door's prompt, parses the label JSON from the summary,
   and writes it through the label door as the agent channel (never `--as owner`; an agent label cannot make a unit standing). The run is read-only and answers a fixed schema. A refused or unparsable label leaves the unit pending and is reported. On
   any other answer it writes nothing and prints one line per pending unit:
   `outside unit <tool>/<unit> awaits a label: fgos internal context-engine label --prompt <tool>/<unit>`. An agent
   session labels inline from that line.
2. Bound the run: at most the pending units of this capture, sequential, each with the run door's own timeout. Setup
   still succeeds when labelling fails, because pending units load as skill lines (D6).
3. **Tests** (`test/setup/outside-labels.test.mjs`), with the existing fake-host fixture pattern of
   `test/setup/instruction-projections.test.mjs`, which stands in for the host binary, not for the logic:
   - `decide` answers `unavailable`: nothing runs, and lines are printed.
   - `decide` answers `out-of-process`: one run per pending unit, labels written, and an unchanged digest is never
     re-run (A2).
   - A bad label stays pending.

## Verify

`node --test test/setup/outside-labels.test.mjs test/setup/instruction-projections.test.mjs` green. Pass: green.

## Rollback

Revert the phase merge. Pending units keep loading as skill lines.

<!-- Updated: Validation Session 1 - wave 5, agent channel only -->
