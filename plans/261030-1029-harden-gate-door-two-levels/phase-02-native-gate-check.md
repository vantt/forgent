# Phase 2: Native `fgos gate check`; the Node gate-bypass deciders are deleted

A pure port of `canAutoApprove` and `canAutoApproveMergedGate` into one Rust `decide_v0`, keyword floor included, so
the existing 479-line case set proves it. Phase 7 replaces the policy. With phase 1 this is drop A.

## Inputs (read first)

- `src/state/gate-bypass.mjs` (whole file: `hasOpenItems`, `stripCitations`, `canAutoApprove`,
  `canAutoApproveMergedGate`, the cost axis) and `test/state/gate-bypass.test.mjs` (the case set).
- `src/intake/risk-keywords.mjs` (`HEAVY_KEYWORDS`, `matchesKeyword`: Unicode word-boundary match) and
  `docs/knowledge/why-heavy-keywords-matching-moved-from-substring-to-word-bou/why-heavy-keywords-matching-moved-to-word-boundaries.md`.
- `src/verbs/state/read.mjs` `gateCheckUseCase`; `bin/fgos.mjs` `case 'gate-check'` and its import of
  `gateCheckUseCase`; `src/cli/command-registry.mjs` entries `gate-check` and `gate-bypass` (the latter's text names
  the retired `.fgos/gate-bypass.json`).
- The native subcommand verb pattern: `apps/fgos/src/wiring/questions.rs` (descriptors `READ_DESCRIPTOR`,
  `WRITE_DESCRIPTOR`, registered in `apps/fgos/src/main.rs`) and the `questions` annotation in
  `packages/host-runtime/contracts/command-route-annotations.json`.
- The Work view reader for Rust: `fgos_work_state::WorkSource::read_state_json` (`packages/work-state/rust/src/work_source.rs`).
- Callers of the verb: `domains/coding/skills/fgos-coding-exploring/SKILL.md` and `references/gate-mechanics.md`,
  `domains/coding/skills/fgos-coding-validating/SKILL.md` and `references/gate-auto-approve-mechanics.md`.

## Footprint

Create: `packages/human-gate/rust/src/decide.rs`, `packages/human-gate/rust/src/subject.rs`,
`packages/human-gate/rust/tests/decide.rs`, `apps/fgos/src/wiring/human_gate.rs`.
Modify: `packages/human-gate/rust/Cargo.toml` (a `regex` dependency only if the boundary match needs it),
`packages/human-gate/rust/src/lib.rs`, `apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/main.rs`,
`apps/fgos/tests/cli_tests.rs`, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-route-annotations.json`,
`command-routes.json` and `command-manifest.json` (regenerated), `test/rust-host/command-routes.test.mjs`,
`test/node-files-baseline.txt`, `packages/component-authority/model/components.yaml` (remove the
`src/state/gate-bypass.mjs` exception of `work-item`), the four skill files above and their renders under
`.agents/skills/` and `plugins/fgOS/skills/` (`npm run build:skills` only), `Cargo.lock`.
Delete: `src/state/gate-bypass.mjs`, `test/state/gate-bypass.test.mjs`, `gateCheckUseCase` and its import in
`src/verbs/state/read.mjs`, `case 'gate-check'`, its import and the dead `.fgos/gate-bypass.json` comments in
`bin/fgos.mjs`.

## Steps

1. `subject.rs`: `Subject { kind, work: Option<WorkFacts{title, description, size, footprint}>, artifact_text, plan_text,
   child_specs, cost }` for this phase (phase 3 widens it). `decide.rs`: `decide_v0(subject, level) -> Decision {
   decision: Auto|Ask, reasons }`, one function for both gates, haystacks per kind exactly as the Node code builds
   them, open-items check, cost axis monotone toward asking, keyword floor with the same word-boundary rule.
2. Port the Node case set as tables in `tests/decide.rs` (one test per behaviour, cases as rows, Vietnamese words
   included); run it against the port before deleting anything.
3. `apps/fgos/src/wiring/human_gate.rs`: native verb `gate`, subcommand `check <id> --gate <contextApprove|validateApprove>
   [--artifact <path>] [--plan <path>] [--children <file>] [--cost <REVERSIBLE|EXPENSIVE>] [--json]`, same
   validations and messages as `bin/fgos.mjs` today; reads the item through `WorkSource::read_state_json` and refuses
   `work-item-unknown` for a missing id; reads the level through `level.rs`. Envelope `data.canAutoApprove`
   (kept, the skills read it) plus `data.decision` and `data.reasons`.
4. Registry: replace the `gate-check` entry by a `gate` entry (subcommand `check` with its flags; help text);
   annotation `gate` native, `owner_path: apps/fgos`, `subcommands: true`; correct the `gate-bypass` description
   (no legacy file). Run `node scripts/export-command-selectors.mjs`.
5. Skills: `fgos gate-check` becomes `fgos gate check` in the four files; `npm run build:skills`.
6. Delete the Node file, the use case, the bin case and imports; remove the file's line from
   `test/node-files-baseline.txt` and its exception from the model; `fgos authority check --diff 74d843425c`.

## Tests

| Retired | Now owned by |
|---|---|
| `test/state/gate-bypass.test.mjs` (whole file: level read, size coverage, open items, keyword floor, merged-gate haystack, cost axis) | `packages/human-gate/rust/tests/decide.rs` (cases as table rows); the level cases already live in `tests/level.rs` (phase 1) |
| `gate-check` rows of `test/rust-host/command-routes.test.mjs` | the same file, `gate` row |

New wiring proof, because no test proves a native `gate check` today: `apps/fgos/tests/cli_tests.rs`
`gate_check_answers_natively_with_no_node_child` (envelope fields and zero Node child processes, like the
gate-bypass spy test).

## Verify

```bash
cargo test -p fgos-human-gate --test decide
cargo test -p fgos --test cli_tests gate
cargo clippy -p fgos-human-gate -p fgos -- -D warnings
node scripts/export-command-selectors.mjs --check
node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs test/cli/command-registry.test.mjs test/architecture.test.mjs test/setup/skill-wrappers.test.mjs
rg -n "readGateBypassLevel|canAutoApprove\b|canAutoApproveMergedGate|gateCheckUseCase|gate-bypass\.mjs|gate-check" src bin core domains packages apps
```

Pass: tests green; the `rg` prints only `data.canAutoApprove` lines in skills (a field name, kept).

While the `human-gate` declare is still pending (phase 1 step), the only finding `fgos authority check --diff`
may report is that `packages/human-gate/**` and `apps/fgos/src/wiring/human_gate.rs` have no owner; record it in
the phase commit message. Phase 13 runs the declare first and then requires a clean check.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| Unicode word-boundary match differs between the JS regex and the Rust port | M x M | Port the boundary as `\p{L}\p{N}_` look-around emulation; the Vietnamese cases are table rows |
| The Rust Work view differs from Node's `listWork` for the fields used | L x M | One test reads a real event-log fixture through `WorkSource` |
| A running agent on an old skill render calls `gate-check` | M x L | Installed releases carry their own skill renders; the unknown-verb error lists `gate` |

## Rollback

`git revert` of the phase commit. No on-disk format change.

## Deviations (implementation, 2026-12-14)

- `--children` stays an inline JSON array (as `gate-check` took it and the skills pass it), not a file path; malformed
  JSON is now a validation refusal (`--children is not valid JSON`, exit 4) instead of an unexpected exit 1. An unknown
  `--gate` is refused before the item is read. An unreadable `--artifact`/`--plan` exits 1 as before.
- The item is read from the Work cache of the project's main checkout (`WorkSource::read_state_json` on
  `fgos_git::main_checkout_root`), which every Work write persists. An item synced from another machine and not yet
  folded by a local Work write is not seen (`work-item-unknown`); Node's `listWork` folded the stream itself.
- `decide_v0` returns every reason that asks, in check order (`work-facts-missing`, `risk-keyword:<word>`,
  `size-not-covered`, `open-items`, `cost-not-reversible`); the Node code stopped at the first. The keyword boundary uses
  Rust's `is_alphanumeric` (Alphabetic and Numeric), not exactly `\p{L}\p{N}`: they differ only on a few combining
  marks in `Other_Alphabetic`. Phase 7 removes the keyword floor.
- No `regex` dependency: the four JavaScript patterns are ported as character scans; the Vietnamese and heading edge
  cases were checked against the Node functions before they were deleted.
- Also edited, outside the listed footprint: `packages/host-runtime/rust/src/catalog.rs` (a `gate.check` catalog entry:
  admission refuses an operation the catalog lacks), `apps/fgos/src/cli_projector.rs` and `apps/fgos/src/routing.rs`
  (the projector arm and the `gate` sub-command table), `test/cli/fgos-gate-approve.test.mjs` (its seven `gate-check`
  CLI tests are retired: decisions are owned by `packages/human-gate/rust/tests/decide.rs`, the wiring and refusals by
  `apps/fgos/tests/cli_tests.rs` `gate_check_answers_natively_with_no_node_child` and
  `gate_check_refuses_an_unknown_item_or_gate_and_missing_inputs`), `test/cli/command-registry.test.mjs` (the
  `canAutoApprove*` registry-prose guard is retired: no such function exists any more),
  `test/setup/helpers/setup-checks-harness.mjs` (an unused re-export of `DEFAULT_LEVEL`),
  `domains/coding/task-specs/lock-decisions.md` and `fgos-coding-planning/references/approach-and-shape.md` (prose
  naming the deleted file), and `packages/git/contracts/mutation-census.v1.json` (regenerated).
- The two `test/state/gate-bypass.test.mjs` CLI cases (malformed `--children`, bad `--plan`) are owned by the
  refusals test above; its level cases are owned by `tests/level.rs` (phase 1).
- `fgos authority check --diff 74d843425c` reports only `unowned-file` for `packages/human-gate/**` (the pending
  declare); no new layering violation.
