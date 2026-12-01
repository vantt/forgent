# Phase 1: Check contract and eval suite schemas

Parked: `fgos run` through the lead request socket answers `busy` with no detail and no ticket (event a20e3a242fc5c88c); lifts: supervisor

Capability: `code:implement`. Wave 1, no dependencies. Acceptance criterion 1.

## Inputs

- `plan.md` (section "Names chosen here", Authority map), `plans/discussions/ds-ydthwymix3-verification-eval-harness/DISCUSSION.md` §6.4 (parts 1-3, 6), VE-D2, VE-D5, VE-D6.
- How record v2 merges three kind sources and refuses duplicates: `docs/platform/observe/spec.md` (lines around "payload của release" / `.fgos/observe/kinds/`) and its loader under `packages/observe/rust/src/record/`. Reuse its source walk (depth 12, no symlinks) by calling or lifting it into the lowest shared crate, never by copying (design principle 1, 2).
- Existing contract style: `packages/execution/contracts/*.json`, `packages/run-result/contracts/fixtures/`.

## Files it may write

`packages/execution/contracts/check-contract.v1.json`, `packages/execution/contracts/eval-suite.v1.json`,
`packages/execution/contracts/fixtures/check-contract/**`, `packages/execution/rust/src/check_contract/**`,
`packages/execution/rust/src/lib.rs`, `packages/execution/rust/tests/check_contract.rs`,
`packages/component-authority/model/contracts.yaml` (through `fgos authority declare` only),
`changelog.d/261201-2353-check-contract.md`.

## Steps

1. Run `fgos authority locate` for "declared check contract" and "eval suite freeze"; if it still fails (V10), use `npm run fgos:dev -- authority locate`. Record the answer in the phase report.
2. Write `check-contract.v1.json`: checks `{id, kind ∈ command|assert|trace|state|judge|human, params, required (bool), severity (low|medium|high|critical), hardGate (bool)}`, policy `{repairRounds, onExhausted: escalate|fail, onMissingEvidence: inconclusive}`; per-kind `params` (command: `run`, `timeoutMs`, optional `verdictJson`; assert: `artifact`, one of `schema|regex|jsonPath`; trace: `mustCall[]`, `mustNotCall[]`, `writesWithin[]`; state: `adapter` command + assertion; judge: `rubric[]` dimensions, `allowUnknown: true` fixed; human: `question`). Write the verdict shape (`pass|fail|inconclusive|not-applicable`, `expected`, `observed`, `evidence`, `severity`, `hint`, `reason` required for `not-applicable`).
3. Write `eval-suite.v1.json`: `{id, kind: capability|regression, subjects[] (repo-relative globs of the skill or rule files), k, passK (0..1), cases[] {id, prompt, fixture?, shouldTrigger?, contract (check contract id or inline), hardGate}}`.
4. Implement `check_contract` in `fgos-execution`: parse both, validate, load from the three sources (release `core/**/checks/*.json`, `domains/**/checks/*.json`, `core|domains/**/eval/suites/<id>/suite.json`; project `.fgos/checks/*.json`, `.fgos/eval/suites/<id>/suite.json`), refuse with named codes: `check-kind-unknown`, `check-field-missing`, `check-id-duplicate`, `suite-k-invalid`, `suite-contract-unknown`, `source-duplicate`. Contents are untrusted input: no field is ever interpolated into a shell string here.
5. Add `freeze_digest(suite, resolved contracts, grader files)`: a sha256 over canonical JSON (`canonical-json` crate) plus file bytes, so phase 4 can freeze and compare.
6. Golden fixtures: one valid contract per kind, one broken contract per refusal code, one suite; test in `tests/check_contract.rs` (one owning proof per behaviour; test names describe behaviour, no plan ids).
7. Declare the two contracts with `fgos authority declare --kind contract --row <file>` (rows: provider `execution-core`, consumers `workflow`, `observe`).
8. Changelog fragment per `changelog.d/README.md`.

## Verify

`cargo test -p fgos-execution --test check_contract` passes; `cargo test -p fgos-execution` stays green;
`fgos authority model --json` (or the dev door) lists both contracts.

## Rollback

Revert the phase merge; nothing reads the new module yet.
