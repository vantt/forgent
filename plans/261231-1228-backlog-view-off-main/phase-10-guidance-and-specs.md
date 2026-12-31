# Guidance and specs

Capability: `code:implement`. Decisions D1 to D5. Criterion 8 of [plan.md](plan.md), its guidance half.

## Inputs

- `rg -l 'backlog checkpoint|session write|plans/backlog' core domains/coding/skills docs/platform`.
- The contracts as phases 6 to 8 left them. Phase 9 runs beside this one and only removes.
- `docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md` before choosing further checks on skill text.

## Files it may write

The footprint of phase 10 in `plan.md`. Rendered copies (`.agents`, `.claude`, `plugins`, `AGENTS.md`) belong to phase 11. Follow the documentation write door (`fgos doc locate --intend`, `fgos doc ticket`, `fgos doc check`).

## Steps

1. `writes-to-main.md` and `work-item-door.md`: facts and row text are written to the record and are visible on every machine at once; main's copy is printed on a timer; nobody runs or waits for a print; a printed file is never edited by hand. Show the three text commands.
2. Closing: a lead sets its plan `done` and the rows close with it; a refusal names the row and the one command that settles it. A write that timed out is tried once more with the same `--key`, then the work goes on.
3. Shaping exits: ask on the branch commit; after `Approve` land once, text and final status together, then set `settled`. Pausing also lands once. Plans: the lead's last delivery carries the closing report and `status: done` in `plan.md`, then the record is set. A planner
   still lands its draft before asking, and `ready` stays a fact.
4. Reading: skills that told a head to read `plans/backlog.md` for a decision now name `fgos backlog query` or `show`; the printed index stays the page for people and for tools without fgOS.
   `head-start-ritual.md` sends every head to `fgos backlog query ready` for the work in flight, with its goldens; `sessionRotation.yaml` drops `plans/backlog.md` from what the secretary reads again.
5. `plan-contract.md`: `lead`, `planner`, `host`, `base` and running statuses are not printed into the plan; the check reads them from the record; a widen is a fact of the plan.
6. Specs: work-state section 1a (facts, door table, "Render and reverse load", locks, archive) and its decision history, with D24 and D27 of `ds-3in4yb5thk` marked as changed for row text; the supervision, session-host, land and git passages that name the checkpoint. Correct the
   old line that only supervisor and secretary may run it.
7. One changelog fragment for what a user sees: `- Changed:`, `- Added:`, `- Removed:`, with the upgrade step for every project that uses fgOS: activate the release on all its machines, then run `fgos backlog import --text` once on each.

## Verify

```bash
fgos doc check
node scripts/check-decision-citation-drift.mjs --skills-dir core/skills
cargo test -p fgos-agent-start-context
fgos coding test run --base <branch point>
rg -n 'backlog checkpoint' core domains/coding/skills
```

Pass: all but the last are green (compare a red citation check with the branch point), and the last finds nothing. A reviewer reads the shaper's, planner's and lead's flow once from the skills alone and finds no step that waits for a print.

## Rollback

Revert the phase's commits on the plan branch.
