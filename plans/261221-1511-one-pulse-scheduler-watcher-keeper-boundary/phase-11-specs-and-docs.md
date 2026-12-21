# Phase 11: Specs, docs, supervisor skill, changelog

Discussion D1, D5, D6, D7; task §7.8; hand-off "Open points" (row 14). Criteria 9 (docs), 10.

## Inputs

- `docs/platform/supervision/spec.md` §1, §1.2, §5, "Lịch sử quyết định".
- `docs/platform/scheduler/spec.md` (phase 01), the code of phases 04-10.
- `reports/supervisor-wake-measure.md` (phase 03).
- `docs/platform/packaging-distribution/spec.md`, `.../contracts/setup-doctor-registry.md`,
  `docs/how-to/install-fgos-in-a-project-and-use-doctor.md` (timer rows).
- `changelog.d/README.md`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Supervision spec: §1/§1.2 to D1 (pulse -> scheduler -> jobs; watcher detects; keeper decides purely and its
   executor runs only door calls; supervisor judges); "keeper never acts itself" rewritten; the sweep's `journal` step
   listed (D6 a); tick flow §5 rewritten; decision history: D1-D7 of ds-5o4n4rmclt and "D1 supersedes ds-64l3h22msc
   D11 (one OS timer per job); fgosd as pulse source stays with ds-64l3h22msc" (D7). Use `fgos doc locate` first.
2. Scheduler spec: the job table contract and how a project adds a row (D3), the built-in rows, `scheduler pulse`
   and `scheduler jobs`.
3. Packaging docs: one `scheduler-timer` row in place of three.
4. Supervisor skill: change only the steps `reports/supervisor-wake-measure.md` shows a keeper rule now does; if the
   measure shows none, change nothing and say so in the commit body.
5. `fgos coding authority render`; `npm run build:skills` and the instruction render to regenerate `AGENTS.md`,
   `.fgos/instructions/**`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`.
6. One `changelog.d/` fragment: one timer, `fgos scheduler pulse|jobs`, `fgos keeper run`, branch delete in `fgos
   worktree remove`, cleanup above the floor, daily digest.

## Verify

`fgos coding authority render --check`, `npm run build:skills -- --check` (or the repo's render check),
`fgos coding test run --base <branch point>`; pass when green and no render drift.

## Rollback

Revert the phase commit.
