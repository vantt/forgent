# Phase 3: Eval results on record v2 and definitions

Capability: `code:implement`. Wave 2, after phase 1 (verdict shape, and the shared model file). Acceptance criteria 5, 6.

## Inputs

- `docs/platform/observe/spec.md` (§ Record contract v2, § Metrics, named definitions at "Định nghĩa có tên"), `packages/observe/rust/src/record/`, `packages/observe/rust/src/query/`, `packages/observe/rust/src/definition/`.
- The journal to retire: `packages/observe/rust/src/eval_journal.rs`, `packages/observe/rust/src/metrics_cli/eval.rs`, `packages/observe/contracts/observe.eval.v1.json`; backlog `plans/backlog/p-w7xxmhttze-*.md`; friction's `migrate` subcommand in `packages/observe/rust/src/friction_cli.rs` as the precedent for a one-shot copy.
- Verdict shape from `packages/execution/contracts/check-contract.v1.json` (phase 1).
- OM-D2 (tokens, not money), OM-D5 (definitions live with the consumer; Observe does not know eval), VE-D8.

## Files it may write

`packages/observe/**`, `core/eval/observe/**`, `packages/component-authority/model/contracts.yaml` (through `fgos authority declare` / its retire path only),
`docs/platform/observe/spec.md`, `docs/how-to/compare-discussion-setups-with-metrics-eval.md`,
`changelog.d/261201-2353-eval-records-on-record-v2.md`.

## Steps

1. Declare kinds in `core/eval/observe/kinds/`: `fgos.eval.check` (subject check; fields `evalRunId`, `suite`, `case`, `trial`, `checkId`, `kind`, `verdict`, `severity`, `hardGate`, `evidenceRef`) and `fgos.eval.trial` (fields `evalRunId`, `suite`, `suiteKind`, `case`, `trial`, `k`, `subjectRev`, `baseline`, `unitRunId`, `outcome`, `hardGate`, `grader: deterministic|judge`). Deterministic ids so a rerun of the same trial does not duplicate.
2. Move `fgos metrics eval record|list` onto the record write door and record reads; the old rubric evals become `fgos.eval.check` records with `kind: judge`, `trial` absent. Add `fgos metrics eval migrate` that copies `.fgos/observe/evals/*.jsonl` into records once (idempotent by deterministic id), leaving the old files in place.
3. Delete `eval_journal.rs`, `observe.eval.v1.json` and every reader of them in the same change; retire the contract row from the model.
4. Write definitions in `core/eval/observe/definitions/`: `pass-k` (per suite and `subjectRev`: cases whose k trials all passed / cases), `pass-at-k` (cases with at least one pass / cases), `tokens-per-verified-success` (tokens of `fgos.run.attempt` joined on `unitRunId` ÷ trials with `outcome = pass`), `verifier-confusion` (judge verdict vs the case's known label: false pass, false reject, true pass, true reject). If the query language cannot group "all/any over trials", add one generic boolean group aggregate in `packages/observe/rust/src/query/aggregate.rs`; no eval-specific code in Observe.
5. Golden fixture of records with known answers; test in `packages/observe/rust/tests/eval_definitions.rs`; migration test beside the existing eval CLI test (one owning proof each).
6. Update the observe spec (journal retired, two kinds, definitions path), the how-to that used `metrics eval`, and the changelog fragment.

## Verify

`cargo test -p fgos-observe` passes, including `--test eval_definitions`;
`rg -n "observe.eval.v1|eval_journal" packages apps src` finds nothing.

## Rollback

Revert the phase merge. The old shards were not removed, so the restored journal reader still reads them; copied records are ignored by it.
