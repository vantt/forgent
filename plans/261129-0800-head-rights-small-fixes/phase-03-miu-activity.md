# Phase 3: Prove why Miu acts less, and fix a charter or skill cause

Decision: HR-D4 of `plans/discussions/ds-5uimz4g5yu-head-rights-small-fixes/DISCUSSION.md`. Acceptance criterion 5.

## Inputs

- The charters and skills: `core/agents/secretary.yaml`, `core/agents/supervisor.yaml`,
  `core/skills/fgos-secretary/SKILL.md`, `core/skills/fgos-supervisor/SKILL.md`; `src/session-host/head-grants.mjs`
  (`GRANTS`).
- Activity evidence, read-only: `plans/reports/supervisor-2611*` and `plans/reports/secretary-2611*` (497 vs 12 on
  2026-11-28); `git log --format='%h %ad %s' --date=iso` on main filtered by `head:secretary-` and `head:supervisor-`
  commit subjects; the watcher and keeper records (`fgos watcher status --json`, `.fgos/runtime/keeper/`); the
  supervision queue (`fgos supervisor queue --json`) and help events; `fgos session list --json`.
- Backlog rows `p-7yffe3obap` and `p-dgs2lsfudr` (the secretary tick that stops for hours), and plan
  `plans/261129-0719-stop-wake-never-fire/phase-07-diagnoses.md` (it owns the secretary-tick diagnosis).

## Footprint

`plans/261129-0800-head-rights-small-fixes/reports/miu-activity-evidence.md`, `core/skills/fgos-secretary/SKILL.md`,
`core/agents/secretary.yaml`.

## Steps

1. Choose one window of at least three days that both heads lived through (state it with its start and end).
2. For each head count, in that window: wakes (starts or ticks that reached the session), acts (commits on main, landed
   rows, events handled, owner questions asked or relayed, sessions started or stopped) and reports. Give every count
   with the command that produced it.
3. Name the cause with the evidence for it, as one of: (a) tick or wake (the secretary is not woken, or its tick
   stops); (b) charter (the secretary's charter tells her to keep powers asleep in peace, so idle by design); (c) skill
   (her skill lacks a step the supervisor's has, or blocks one). More than one may hold; rank them.
4. Write `reports/miu-activity-evidence.md`: window, counts table, cause(s), and the decision below.
5. A cause (b) or (c) that is a defect, not the intended "asleep in peace" design, is fixed here in
   `core/skills/fgos-secretary/SKILL.md` or `core/agents/secretary.yaml`, with the smallest change that removes it and
   no new verb or mechanism. If the low activity is the charter working as designed, say so and change nothing.
6. A cause (a) is handed off: the lead sends one `fgos mailbox send --to head:secretary-miu` naming the note and plan
   `261129-0719` phase 7, and records the send in the note. No file of that plan is edited.

## Verify

`reports/miu-activity-evidence.md` exists, names the window, gives each count with its command, and names the cause.
If a skill or charter file changed, `npm run build:skills` succeeds and `node --test test/skills*.test.mjs` (the skill
drift checks, whichever exist) passes.

## Rollback

Revert the phase commit; the note is a record and the skill or charter returns to its earlier text.
