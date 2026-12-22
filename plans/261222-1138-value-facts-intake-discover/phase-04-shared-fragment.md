# Phase 4: Shared value-facts fragment

Decision D10 (owner, 2026-12-22, q-lq3qxp5gkp, option C) governs this phase: the session that dispatches discover writes effort and risk with `fgos backlog set`, exploring writes them in its own session, neither asks the decision model, and no grant changes. It replaces D9, and D5 for effort and risk. Full text: `reports/decision-d10-dispatcher-writes.md`.

Write the one document that says how to judge each fact, so no skill carries its own copy (decision D4).

## Inputs

- `plan.md` decisions D1 to D5 and the phase 1 report (final mapping table, permissions, footprint cost).
- An existing fragment for the shape: `core/skills/_shared/citation-format.md`, `core/skills/_shared/owner-communication.md`.
- `domains/coding/skills/fgos-coding-discovering/SKILL.md` steps 4 and 5 (current classification text).
- `packages/work-item/.../value.rs` (vocabularies, `SOURCES`) and `core/choice/kinds.yaml`.

## Files this phase may write

`core/skills/_shared/value-facts.md`

## Steps

1. Search first for an existing fragment that already states the vocabularies or the write rules (`rg -n "mission.*tier|rigor" core/skills`); reuse it or say why it does not fit.
2. State the four facts, their vocabularies and who may judge each stage: intake (mission, tier), discover (effort, risk), exploring (refresh effort and risk).
3. State the mapping table from phase 1 (size to effort, rigor to risk) once, on a line that starts with the marker `value-facts-mapping:` so a search finds it.
4. State the procedure. Mission and tier at intake: ask the model with `fgos choose --kind row-<fact> --text <evidence summary>` as a prior, confirm or replace it by your own judgment, and record a different pick with `fgos choose settle`. Effort and risk: the skill's own judgment through the mapping, no `fgos choose`. Who writes: a confined worker cannot write the event store, so a dispatched discover returns `{effort, risk}` with evidence in its result and the session that dispatched it checks and writes them before it does anything else with the verdict; a skill running in a head or an ordinary session writes them itself. All write with `fgos backlog set` (or the `value` block of `fgos backlog add`), always with an evidence text that names the evidence level (`from text only`, `researched`, `from decisions locked`).
5. State the write rules: write only when the value differs from the one held; write nothing from insufficient evidence; an `unclear` discover verdict writes no effort or risk; a later stage with better evidence may replace a value, with its evidence.
6. State the mechanical risk input: when the footprint list holds paths, run `fgos gate risk --dir <main project root> --paths <file>` (from a linked worktree without `--dir` it answers low for every path, phase 1 report section 3) and let a `high` class set risk high; the gate `validateApprove` is not involved and does not read these facts.

## Verify

`fgos coding test run --base <branch point>` green (skill assembly and doc checks); `rg -n "value-facts-mapping" core domains` finds only this file once phase 5 is done.

## Rollback

Delete the file; phase 5 depends on it and is reverted with it.
