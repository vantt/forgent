# Phase 4: Doctrine: spec, skills, changelog

Parked: the pre-commit doc check reads verbs from the activated release, which predates phase 3, so `fgos backlog` text is refused (`unknown-verb`); the checked edits wait uncommitted in worktree 261130-0940-any-agent-row-and-planner-claim-p04r; lifts: supervisor

Decisions: D1-D8. Capability: `code:implement`. Wave 3, after phases 2 and 3 are merged.

## Inputs

- The discussion, §6 (both designs).
- Phase 2 and phase 3 as merged (verb name, refusal codes, warning, route behaviour).
- `docs/platform/supervision/spec.md` (section 1.2 for planner start; the backlog index paragraph near line 268).
- Skill sources: `core/skills/fgos-supervisor/SKILL.md` ("Done plans" and "Settled discussion" sections),
  `core/skills/fgos-secretary/SKILL.md`, `core/skills/fgos-lead/SKILL.md`, `core/skills/fgos-shaping/SKILL.md`,
  `domains/coding/skills/fgos-coding-planning/SKILL.md`, `domains/coding/skills/fgos-coding-shaping/SKILL.md`.
- `changelog.d/README.md` (fragment scheme).
- The documentation write door: `fgos doc locate "<claim>"` before adding a paragraph.

## Files it may write

`docs/platform/supervision/spec.md`, the six skill sources above, the generated surfaces `.agents/skills/**`,
`plugins/fgOS/skills/**`, `.claude/skills/**` (only through `npm run build:skills`),
`changelog.d/261130-0940-backlog-add-door.md`, `changelog.d/261130-0940-planner-claim-on-origin.md`.

## Steps

1. Spec: state the row door (verb, caps, refusal codes, `createdBy` from Identity, `dup-check-skipped`, one door for
   creation, edits stay `session write`) where the spec already describes the backlog index; state the planner claim
   in section 1.2 (claim before start, reach origin or undo, `held-other-machine:<host>`, `held-claimed:<planner>`,
   no take-over, the plan does not inherit the host). Grow the existing units; do not add a new document.
2. Supervisor and secretary skills: a new row is created with `fgos backlog add --input -`; `session write` on
   `plans/backlog/*` stays for edits only. Supervisor "Settled discussion": `session start planner` claims first; a
   `held-other-machine` refusal means start nothing; a `held-claimed` refusal or a claim whose planner is gone is
   raised once with `fgos supervisor raise --kind coordination-help`, never taken over.
3. Lead, planner and shaper skills (and the secretary's): one line, "open your own row with `fgos backlog add`; mail
   the secretary only for a row that needs the owner's own wording".
4. Run `npm run build:skills`; commit the regenerated surfaces as they come out.
5. Write the two changelog fragments, each one `- Added:` bullet.

## Verify

`npm run build:skills` leaves no diff after commit; `node scripts/plan-contract-check.mjs --all` and the skill render
tests in `npm test` pass; reading the spec and skills shows every point of steps 1-3.

## Rollback

Revert the merge commit and rerun `npm run build:skills`.
