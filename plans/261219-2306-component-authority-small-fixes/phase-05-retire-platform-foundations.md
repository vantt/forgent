# Phase 5: Retire component platform-foundations

Row p-iumxmviudu. Owner answer q-ah2p6wkbyp, option A (2026-12-19): retire the row. Capability: `code:edit`.

## Why it runs after phase 4

`fgos coding authority render` rewrites the generated blocks of `docs/platform/component-boundary.md` and
`docs/platform/architecture-map.md`, and phase 4 moves those blocks. Running this phase after phase 4 keeps the two
phases from writing the same files.

## Inputs

- `fgos questions show q-ah2p6wkbyp` (the answer and its scope: only this row and p-iumxmviudu; the laws L1-L10 and
  the T0 crates are untouched).
- `fgos backlog show p-iumxmviudu --json` (Done when: "the owner retires the row and aliases it to its successor
  through declare; `authority check --all` stays at 0 problems").
- The row as it stands: `fgos coding authority model --json`, id `platform-foundations` (`status: designed`,
  `paths: []`). On 2026-12-19, no other row of `components.yaml` or `contracts.yaml` named it as parent, owner,
  provider or consumer.
- `packages/component-authority/contracts/model.v1.json`: `status` admits `retired`.

## Files this phase may write

- `packages/component-authority/model/components.yaml` (through `declare` only, never by hand)
- The render targets of `fgos coding authority render`: `docs/platform/component-boundary.md`,
  `docs/platform/README.md`, `docs/platform/governance.md`, `docs/platform/system-overview/spec.md`,
  `docs/platform/observe/spec.md`, `docs/platform/workflow/spec.md`, `docs/platform/architecture-map.md`
  (generated blocks only)

## Steps

1. Write the row JSON from the current row, changing only `status` to `retired` and `reason` to: "Retired by owner
   answer q-ah2p6wkbyp (2026-12-19). Its shared helpers live in the T0 components durable-file, canonical-json,
   yaml-document, write-scope and process. The laws L1-L10 stay in docs/platform/platform-foundations.md, which
   remains the row's spec." Keep `id`, `canonical`, `aliases` and `spec`, so the names still resolve to the
   document that holds the laws.
2. `fgos coding authority declare --kind component --row <file> --update`. If it refuses, read the code. A refusal
   means the door does not yet accept the retirement this way, so stop and report it. Never edit the YAML by hand.
3. `fgos coding authority render`, then `fgos coding authority render --check`, which must be clean.
4. Check decision-scope routing. In `docs/platform/governance.md`, the decision-scope-to-holder table must still
   route `platform-foundations`, `platform-foundations-laws` and `core-platform-laws` to
   `docs/platform/platform-foundations.md`. AGENTS.md resolves decision narratives through that table. If render
   drops the row for a retired component, stop. Revert the declare and report the gap. Do not patch the generated
   table by hand.
5. `fgos coding authority check --all --json`: 0 violations and 0 problems.

## Verify

Criterion 10 of plan.md: the declare output, the `render --check` output, the governance row (quoted in the phase
report), and the check output.

## Rollback

Revert the phase commit. The row returns to `designed`, and the generated blocks return with it.
