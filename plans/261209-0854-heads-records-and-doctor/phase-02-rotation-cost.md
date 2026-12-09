# Phase 2: The token cost of one rotation, measured once

Row: p-lkbkcthzmi (the one part not yet built). Criterion 5 (debt-ok). Wave 1, no dependency.
Capability: `code:review` (measurement; the only edit is one spec line). Owning proof: the report.

## Inputs

- `docs/platform/session-host/spec.md` section 8 (rotation, handoff, stop trace) and 8.3 (`sessionRotation.soft` and
  `.hard`); `core/config-standard/sessionRotation.yaml` (soft 0.4; secretary and supervisor 0.15, owner decision
  2026-11-21).
- Lineage folders `.fgos/runtime/session-rotation/<persona>-<name>/`: `latest.json`, the handoff files,
  `stop-trace.jsonl` (each line has `fraction`, `decision`, `reason`, `outcome`), `rotation.log`, `incidents.jsonl`.
- The attempts of the heads: `fgos metrics query --kind fgos.run.settled --json` (usage per settled run; a lead gets
  it through the coordination-help raise in the plan's Host steps, since no head persona holds that verb) and each
  head attempt's run directory (the session transcript the launch kept, `seatSessionDir`).
- Row p-lkbkcthzmi, "Why": a rotation reloads the whole rule set and skill list, rereads the portfolio, with a cold cache.

## Footprint

`plans/261209-0854-heads-records-and-doctor/reports/rotation-cost.md`, `docs/platform/session-host/spec.md` (one
settled-fact line in section 8, no other section).

## Steps

1. Already built, so not rebuilt (verify and write it in the report): the threshold is named in the spec and set in
   `core/config-standard`; each stop already writes `fraction`, `decision`, `reason`, `outcome` to `stop-trace.jsonl`.
   Open two real stop traces and quote one line that ended in a rotation. If no line on this machine ended in a
   rotation, say so and use the lineage's `latest.json` and handoff files as the record of the rotation.
2. Pick at least two real rotations of a long-lived head (secretary and supervisor lineages, any recent generation).
   For each, read what the successor spent before its first useful work: input tokens and cache-creation tokens of its
   first turns (from its transcript `usage` entries, or the settled run's usage), the size of the opening it was given
   (handoff file bytes plus the start context), and the predecessor's context at the rotation (the stop-trace
   `fraction` times `windowSize`). Do not start a rotation to measure one; read existing ones.
3. If the transcripts carry no usage for heads, say so, and give the opening size in characters and the estimated
   tokens (characters divided by 4, labelled an estimate) for the same rotations. A report that names what it could
   not read is a valid result (debt-ok).
4. Write `reports/rotation-cost.md`: a table of rotations (lineage, generation, predecessor context fraction,
   opening bytes, successor first-turn input and cache-creation tokens, the source of each number), the per-rotation
   figure, and the rotations per day implied by the 2026-11-23 count in the row (eight on one day for one head),
   so the owner sees tokens per day. Name the threshold values in force and state that they are unchanged.
5. Add one line to the spec, section 8 near "Stop, any head": the measured token cost of one rotation with the report
   path and the date, and "the thresholds are the owner's to change". Nothing else in the spec changes.

## Verify

The report holds numbers (or a named reason) for at least two rotations and cites its sources; the spec line links
the report. Pass: the owner can decide the threshold from the report alone. `rg 'sessionRotation' core/config-standard`
shows the same values as before the phase.

## Rollback

Delete the report and revert the one spec line.
