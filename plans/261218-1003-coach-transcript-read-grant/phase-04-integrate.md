# Phase 4: Integrate: live curation case, changelog, surfaces, gate

Capability: `code:implement`. Wave 3, on the plan branch after phases 2 and 3 are merged. Serves criteria 7 and 8.

## Inputs

- `plan.md` (criteria 7 and 8, Unattended run) and the commits of phases 1 to 3.
- `test/live/coach-run.live.mjs` (the fixture project, the head start, the report wait, the stop at the end).
- `changelog.d/README.md` (fragment scheme).
- `plans/261122-2110-coach-agent-and-observe-views/reports/lead-261218-0428-closing-report.md` (live-proof follow-up,
  row `p-hytojcrndt`).

## Files it may write (footprint)

`test/live/coach-run.live.mjs`, `changelog.d/261218-1003-coach-transcript-read-grant.md`, `.agents/skills/**`,
`.claude/skills/**`, `.claude/agents/**`, `plugins/fgOS/skills/**`,
`plans/261218-1003-coach-transcript-read-grant/reports/**`.

## Steps

1. **Live curation case.** Add a second test to `coach-run.live.mjs`, same opt-in (`FGOS_LIVE_COACH=1`) and skips.
   Its fixture project sets `coach.maxTranscriptsPerRun: 2` and seeds, under `<home>/.claude/projects/<encoded fixture
   project>/`, three transcripts citing one memory name, a `memory/` directory with a duplicate pair and two memories
   that contradict each other (different dates), and a private phrase in one transcript. It removes that directory at
   the end whatever the outcome. It asserts: a memory version exists under the fixture's
   `.fgos/observe/private/coach/*/memory/`; the duplicate appears once; a `CONFLICT:` line names both sources and
   dates; the seeded `memory/` is byte-identical to before; at most 2 notes under `notes/`; the private phrase is
   absent from the report under `plans/reports/`.
2. **Changelog.** `changelog.d/261218-1003-coach-transcript-read-grant.md`: `- Added:` the coach reads this
   project's Claude transcripts and memory read-only (grant `project-transcripts`, coach persona only) and proposes
   new memory versions as private drafts; `coach.maxTranscriptsPerRun` now bounds a run.
3. **Surfaces.** `npm run build:skills`; commit the regenerated surfaces; a second run leaves no drift.
4. **Closing gate** (lead host step): `fgos release check --worktree <plan worktree>` against the branch point; red
   that also fails at the branch point is trunk red and is raised, not fixed here.
5. **Closing report** in `reports/`: criteria table with evidence; criterion 7 as one live-proof follow-up owned by
   the lead, run once on the activated release, noting that the same run can serve `p-hytojcrndt`; the secretary is
   asked to open its row.

## Verify

```bash
node --test test/live/coach-run.live.mjs
npm run build:skills && git diff --exit-code -- .agents/skills .claude/skills .claude/agents plugins/fgOS/skills
fgos coding test run --base <branch point>
```

Pass: the live file loads and skips by name without `FGOS_LIVE_COACH=1`; no surface drift; the affected tests pass.
The closing gate is the lead's host step.

## Rollback

`git revert` of this phase's commit removes the live case, the fragment and the surfaces.
