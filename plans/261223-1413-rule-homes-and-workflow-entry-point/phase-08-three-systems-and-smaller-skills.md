# Phase 8: Three systems, and smaller skills

Capability: code:implement

## Inputs

- Discussion §6 "Ba hệ điều phối" and "Kích thước skill và doctrine", §3 rows 26, 29, 30, 32.
- `core/skills/fgos-supervisor/SKILL.md` (30 KB), `fgos-secretary/SKILL.md` (20 KB) and every other `SKILL.md` above 10 KB.
- `core/skills/_shared/{plan-contract,owner-communication,executor-dispatch-fallback}.md`.

## Files it may write

The footprint of phase 8 in `plan.md`.

## Steps

1. State the boundary once in the workflow spec and point to it from the supervision and work-state specs: triage answers which work is
   worth most; the orchestrator (keeper, watcher, supervisor) answers whether there is room and starts sessions; the
   workflow answers what this work does next. Say where the code does not match yet and that row `p-ccrjnfiha7` owns it; add
   the findings of §3 rows 26 and 30 to that row through the secretary (`coordination-help`).
2. `fgos-supervisor`, `fgos-secretary`, `fgos-routing`: delete any retelling of the stage chain or of how value is computed.
   `fgos-secretary`: a discussion it opens names its row; its ceiling list says `shape`.
3. Shrink in this order: delete duplicates and misplaced sentences; then move what only one situation needs to
   `references/`, with a line in `SKILL.md` that says when to open it. Split `fgos-supervisor` by kind of event. Prohibitions
   and boundaries stay in `SKILL.md`. Then the other skills above 10 KB and the three shared fragments.
4. Measure criteria 11 and 15 with the commands in `plan.md`. Write any `SKILL.md` that stays above about 10 KB, with its reason,
   into `plan.md` under a heading "Skills above the size guide".
5. Update the tests that name a removed skill or a moved sentence.

## Verify

`fgos coding test run --base <commit before this phase>`: green except rendered copies. The size command of criterion 11 prints less
than 604,035. A reviewer checks the removal table.

## Rollback

Revert the phase commit.
