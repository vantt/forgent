# Phase 2: Status and contract consumers checked against code

Backlog rows: `p-umgnowaomw` (status), the consumer half of `p-jue66ckosx`.

## Inputs

- `plan.md` criteria 2 and 3; spec `docs/platform/component-authority/spec.md` §2.2 (`status`: "a crate that runs makes
  the row live"), §2.5 (contract `provider`, `consumers`, `path`), §4.
- `packages/component-authority/rust/src/check/run.rs` (`check_all` at about line 355, `check_diff` at about 430,
  `coverage_problems`), `check/rules.rs` (`check_model_coverage`), `check/edges.rs`, `check/cargo.rs`.
- `packages/component-authority/rust/tests/check_rules.rs`, `apps/fgos/tests/authority_check.rs` (owning proofs of the
  check; extend them, do not add a new test file).
- `plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md` CAS-D19 (status checked by code),
  CAS-D23 (measure in report mode, block only when clean).

## Files it may write

`packages/component-authority/rust/src/check/**`, `packages/component-authority/rust/tests/check_rules.rs`,
`apps/fgos/tests/authority_check.rs`, `packages/component-authority/model/components.yaml`,
`packages/component-authority/model/contracts.yaml`, `docs/platform/component-authority/spec.md`,
`changelog.d/component-authority-model-matches-code.md`.

## Steps

1. **Status rule.** Beside `check_model_coverage` add one function that, from the files the scan already lists, finds:
   a `live` row with no file under its `paths` inside `coverage.roots`, no contract it provides and no door it owns
   (`status-without-code`); a `designed` or `planned` row with files under its `paths` (`code-without-live-status`).
   Report each as a problem, the same kind `coverage_problems` returns; `check --all` and `check --diff` (when the diff
   touches the model) fail on it.
2. **Consumer rule.** For each contract with `status: live`, each consumer must have at least one edge into the
   provider's `paths` (the Node and Rust edges the check already reads, or a crate dependency), or a file under its own
   `paths` that names the contract `path` as text. Report `consumer-without-edge` naming contract and consumer.
3. Before turning either on, run it in report mode over the tree, save the list to
   `plans/261209-1119-component-authority-every-stage/reports/phase-02-mismatches.md`, and fix each wrong row in
   `components.yaml` / `contracts.yaml` (status, a consumer that does not consume). A mismatch that is a real hidden
   dependency the code reaches some other way (a process exec, an event stream read) is listed with the reason and a
   backlog row opened with `fgos backlog add --input -`; do not add an exception field (RUL104).
4. Tests: one case per contradiction (live without code, designed with code, consumer without edge) in
   `check_rules.rs`; one CLI case in `authority_check.rs` that `--all` fails naming the problem code.
5. Spec: §2.2 `status` and §2.5 `consumers` say how they are checked; §4 lists the two problems; settled fact added to §6.
6. Changelog fragment.

## Verify

```bash
cargo test -p fgos-component-authority
cargo test -p fgos --test authority_check
npm run fgos:dev -- authority check --all --json
```

Pass: tests green; the `--all` report has no `status-without-code`, `code-without-live-status` or
`consumer-without-edge` problem other than those listed with a backlog row in the phase report.

## Rollback

Drop the branch; after land, `git revert` the land commit (model rows and check code revert together).
