# Phase 1: Facts and measure

Settle the three things the plan still does not know, and measure one cost, before any skill text relies on them. Read only; writes one report.

## Inputs

- `plan.md` decisions D2, D4, D5.
- `domains/coding/skills/fgos-coding-discovering/SKILL.md`, `.agents/skills/fgos-researching/SKILL.md`, `domains/coding/registry.yaml` (block `classification`).
- `packages/session-host/contracts/head-permissions.v1.json` (rules for `backlog set`, `choose`, `gate risk`), `docs/platform/human-gate/spec.md` section 6 (`fgos gate risk`).
- Prior finding of the owner chat: `fgos gate risk --paths <json array file>` returns `riskClass` and `matched`; `fgos coding authority locate` is too noisy to be a footprint source (backlog row p-ml47padktt).

## Files this phase may write

`plans/261222-1138-value-facts-intake-discover/reports/phase-01-facts.md`

## Steps

1. Persona check: for the persona that runs discover (worker role `implementer` under a lead) and for the secretary, run `fgos can-i choose`, `fgos can-i "backlog set"` and `fgos can-i "gate risk"` from a head of each persona, or read the persona rules; record the answer per persona. If a discover worker cannot call `fgos choose`, record it as the one widened grant the plan must ask the owner about before `ready`.
2. Vocabulary check: confirm in `domains/coding/registry.yaml` that `classification.risk` is `light`, `standard`, `heavy` and that discover's `rigor` is `low`, `standard`, `high`, `critical`; confirm the mapping of plan decision D4 covers every value (critical joins high) and write the final table.
3. Footprint measure: pick five open rows of different areas that have a body. For each, ask `fgos-researching` the standing footprint question ("which files and components would this change touch, with `file:line` anchors") and record elapsed time, rough tokens and the path list returned.
4. Run `fgos gate risk --paths <file>` on each returned list and record the class and matched paths; compare with what a person would expect for the row.
5. Record whether the returned path lists are usable as is (exist in the repository, are files not prose) and the share that are.
6. Write the report: per-persona permission answers, the final mapping table, the cost per row, the risk-class results, and one recommendation line per decision D2 and D4 (keep, change, or stop and ask).

## Verify

The report exists and answers every item of steps 1 to 6; `fgos coding plan check plans/261222-1138-value-facts-intake-discover` still passes. No source file changed (`git status` shows only the report).

## Rollback

Delete the report. Nothing else was touched.
