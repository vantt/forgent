# Phase 7: Integrate, docs and gate

Capability: `code:test`. Wave 4. Depends on phases 1-6.

## Inputs

- Every earlier phase file and its commit on the plan branch; this plan's `reports/sandbox-probe.md`.
- `core/skills/fgos-coach/SKILL.md` (phase 2), `references/views.md` (phase 4), `references/curation.md` (phase 5).
- `core/skills/_shared/friction-capture.md` (step 3 says friction records "sit in a git-tracked path") and
  `core/instructions/record-friction-and-metrics.md` (the same line in the always-loaded layer).
- `docs/platform/observe/spec.md`, `docs/platform/supervision/spec.md`, `docs/platform/session-host/spec.md`,
  `docs/reading-map.md`, `changelog.d/README.md`.
- `docs/platform/governance.md#decision-scope-to-holder-table` (where settled facts go).

## Files it may write (footprint)

`core/skills/fgos-coach/SKILL.md`, `core/skills/_shared/friction-capture.md`,
`core/instructions/record-friction-and-metrics.md`, `test/live/coach-run.live.mjs`, `docs/platform/observe/spec.md`,
`docs/platform/supervision/spec.md`, `docs/platform/session-host/spec.md`, `docs/reading-map.md`,
`changelog.d/261218-0100-coach-and-private-detail.md` (new), and the generated surfaces `.agents/skills/**`,
`.claude/skills/**`, `.claude/agents/**`, `plugins/fgOS/skills/**` (regenerated, never hand-edited).

## Steps

1. Link `references/views.md` and `references/curation.md` from `SKILL.md` and replace phase 2's fallback ("until the
   views land, use `fgos friction rank`") with the view list.
2. Friction duty text: in `friction-capture.md` step 3 and the matching line of `record-friction-and-metrics.md`,
   replace "friction records sit in a git-tracked path" with the fact (records may be tracked in a project; this
   repository ignores them) and name `--private-detail` for the owner's words or any private text. Keep both short
   (L8, doctrine placement in the always-loaded layer); the instruction line points to the shared fragment.
3. With Q1 answered A, add the curation case to `test/live/coach-run.live.mjs`: the fixture memory has one duplicate
   and one contradicted entry; the proposed version under `.fgos/observe/private/coach/<run>/` merges the duplicate,
   marks the contradiction with both sources and dates, and the input memory files are byte-identical afterwards.
   With Q1's default, record criterion 8 as named debt in the closing report.
4. `npm run build:skills` and commit the regenerated surfaces (the coach skill and the coach agent file).
5. Docs, settled facts only:
   - `docs/platform/observe/spec.md`: the kind `fgos.friction.unsettled`, the private detail store (path, the
     self-ignoring directory, `fgos.friction.detail_ref`, `--private-detail`), the coach views directory and its
     version-in-name rule, and the `fgos.transcript.citation` source; one line in its decision history naming the
     discussion `ds-abplbwphmm` and what it settled (views in the named-query door, private text off git, curation as
     proposed versions).
   - `docs/platform/supervision/spec.md`: the `coach-due` row kind, its two definitions and the supervisor's action.
   - `docs/platform/session-host/spec.md`: the persona `coach` beside the other personas.
   - `docs/reading-map.md`: `core/coach/`, `core/skills/fgos-coach/`.
   - `changelog.d/261218-0100-coach-and-private-detail.md`: `- Added:` bullets for the coach head and its trigger, the
     `coach.*` config keys, the `--private-detail` flag and store, and the owner-reaction hook.
6. Gate: the plan's own and affected tests, then the closing gate (host step) on the plan branch's worktree; the live
   coach run once on the activated release (criterion 7, live-proof).

## Verify

```bash
fgos coding test run --base <branch point>
fgos release check --worktree <path>          # host step, lead
node scripts/plan-contract-check.mjs --plan plans/261122-2110-coach-agent-and-observe-views
node --test test/live/coach-run.live.mjs      # live; spends tokens; after activation
```

Pass: no new red against the branch point, and `git status` shows no drift in the generated surfaces after a second
`npm run build:skills`.

## Rollback

`git revert` of this phase's commit restores the per-phase state. The coach still works from phase 2's fallback.
