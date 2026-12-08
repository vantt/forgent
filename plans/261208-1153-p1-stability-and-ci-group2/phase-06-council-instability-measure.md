# Phase 6: Measure council instability

Row: p-24dxhwq7zr (the evidence-based first step only). Capability: `code:implement`. Owning proof: `cargo test -p fgos-observe --test definition_test` for the definition files (they load and run), plus the report built from real records.

## Inputs
- `backlog/p-24dxhwq7zr-councils-cost-many-tokens-because-they-are.md`; plan `plans/261118-0936-ops-metrics` (what a `fgos.run.attempt` record carries).
- `core/observe/definitions/runs-by-category.query.json` as the file shape; `docs/platform/observe/spec.md` named-definitions section (line near 148).
- `fgos metrics query --help` (grammar: `--kind`, `--by`, `--agg`, `--ref`, `--where`, `--since`, `--min-sample`).
- Plan-time reading (main checkout, 2026-12-08): 100 `fgos.run.attempt` records, seats `producer` 97, `reviewer` 2, `red-team` 1, outcomes `pass` plus 13 `blocked` and 27 `execution-failure`, none since 2026-12-01.
- Workflow run records for councils (`wf-run-*`) under the event store or `.fgos`; find where a council seat's attempt is recorded with `rg -n "fgos.run.attempt" packages --include=*.rs -l`.

## Footprint
`core/observe/definitions/council-attempts-by-outcome.query.json`, `core/observe/definitions/council-retry-share.query.json`, `docs/platform/observe/spec.md`, `backlog/p-24dxhwq7zr-councils-cost-many-tokens-because-they-are.md`, `changelog.d/261208-1153-council-attempt-definitions.md`, `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md`.

## Steps
1. Ask the question the row asks, with the existing grammar: attempts per seat and outcome class for council runs, and the share of attempts that are a retry or fallback (`fgos.fallback`) over all attempts, with input tokens summed where present. Write them as two named definitions (`council-attempts-by-outcome`, `council-retry-share`), each with `requires` and `minSample` so a thin sample answers `insufficient`, never a number.
2. Run them on this machine's real records (host step `fgos metrics query --def core/observe/definitions --json`) and write `reports/council-instability.md`: counts, the share lost to retries, the gaps (for example no council seat names in the store, no tokens), each marked as measured or unmeasured with the count behind it.
3. From the report rank at most three causes. For each: already fixed (cite the commit or the profile line, for example the codex `hooks need review` setup marker), fixable at its source in one existing door inside this plan's footprint (then fix it and add its proof to the owning test), or a new row (list in the closing report for the secretary). Do not build a dashboard, a new record kind or a new verb.
4. Spec: one line under named definitions naming the two files. Row: `done` only if every cause is fixed or has a row; otherwise narrow its Why to what remains.

## Verify
`cargo test -p fgos-observe --test definition_test` passes; `fgos metrics query --def core/observe/definitions --json` answers for both definitions (rows or an explicit `insufficient`/`unmeasured` reason).

## Rollback
Delete the two definition files and the report; revert the spec line, row and fragment.
