# Phase 1: Measure authority recall, first-query time and per-worktree index

Decisions honored: SS-D2 (measure before building), SS-D6 (Markdown stand-in only for the measure), SS-D8.

## Inputs

- `plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md` §3 (F9, F14, F19-F22), §7 task "đo recall".
- `packages/component-authority/model/components.yaml` (the rows; count `- id:` at measure time).
- `packages/component-authority/rust/src/locate.rs` (today's text ranking).
- `packages/documentation/rust/src/pkm.rs` (how doc locate builds its pkm session; reuse the same options).
- `docs/platform/documentation/subcomponents/document-identity/spec.md` section "Regression set" (how the doc recall
  gate was built; copy its method).

## Footprint

- `plans/261210-1810-semantic-search-space/reports/measure-authority-recall.md` only. Scratch corpus, profile and
  databases go under `.fgos/runtime/tmp/authority-recall/` (outside the tree, untracked); nothing in the repo changes.

## Steps

1. Write a gold set: at least 40 plain-language sentences a planner would pass to `fgos authority locate`, each with
   the component row id(s) it should find. Take half from real `authority locate` sentences in recent plans'
   Authority maps (`rg -n 'authority locate' plans/*/plan.md`), half written fresh. Store it in the report.
2. Text baseline: run `fgos authority locate "<sentence>" --json --limit 10` for each and record the rank of the
   expected id.
3. Hybrid: render one Markdown note per row (id, canonical, aliases, meaning, summary, owns, mustNotOwn) into
   `.fgos/runtime/tmp/authority-recall/vault/`; index it with pkm v0.7.1 (`pkm` CLI from the pinned tag, or a scratch
   binary outside the repo) with the same model and options doc locate uses; query each sentence, record the rank.
4. Record top-3 and top-10 recall for both side by side, and the cosine of the top hit for misses (input to a future
   `authority` threshold).
5. Time the first query on a cold index (build plus query) and a second query; record both.
6. Check whether each linked worktree builds its own doc-locate index: create a scratch worktree with
   `fgos worktree create`, run `fgos doc locate "x"` there, and observe which `.fgos/runtime` the index lands in;
   remove the worktree with `fgos worktree remove`.
7. Conclude: keep `p-peokivdmox` if hybrid top-3 beats text top-3 by at least 10 points, else drop it; state the rule
   and the numbers.

## Verify

The report holds the gold set, the two recall tables side by side, the two timings, the worktree finding and the
keep/drop conclusion. Pass: every gold sentence has a rank (or "miss") under both methods.

## Rollback

Delete the report; remove `.fgos/runtime/tmp/authority-recall/`. Nothing else changed.
