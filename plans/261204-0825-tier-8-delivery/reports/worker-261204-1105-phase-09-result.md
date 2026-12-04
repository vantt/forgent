# Phase 9 result: T8 model rows

Status: DONE_WITH_CONCERNS

## Changed

`packages/component-authority/model/components.yaml`
- supervision: `land.rs` is now an `infra` exception (spawns `sh`); `pending.rs` is `infra` (std::fs records);
  `scripts/plan-contract-check.mjs` is `infra`. `owns` names plan admission, the pending widen records and the land
  door. `mustNotOwn` no longer says "code land decisions"; it now says git mutation primitives and the merge-slot lock
  (owned by git and holder-lock). Paths gained `core/watcher/`, `core/skills/fgos-supervisor/`,
  `core/config-standard/{supervisor,watcher}.yaml`, `scripts/plan-contract-check.mjs`. Tier 7 settled that coverage
  roots do not need `core/` (closing report: group-thinking sits there with the tests green), so listing them in
  `paths` is the same shape.
- work-state: `docs/platform/work-state/` added to paths. `work.mjs` (was kernel), `intake/plan.mjs` (was use-case)
  are now `infra` because they import `node:fs`. New `infra` exceptions: `decision-question.mjs`,
  `retrospective-doors.mjs`, and the Rust `lib.rs`, `work_source.rs`, `event_reader.rs` (std::fs).
- documentation: reason says plan `261127-1003` is still a draft.

`packages/component-authority/model/contracts.yaml`: the nine "(component path prefix did not cover this file)"
notes are removed (portfolio 3, supervision 2, work-state 4).

`test/architecture.test.mjs`: no change; no fixture names the old values (not confirmed by a run, see below).

## Verification

- `test/scripts/doc-health.test.mjs`: 12/12 pass (run after the components.yaml edits, before the contracts.yaml
  note removal, which edits prose only).
- `test/architecture.test.mjs`: **not verified**. It needs `FGOS_HOST_BIN` (the model is read through
  `fgos authority model --json`), and this sandbox refused any command that sets that variable or runs
  `target/debug/fgos` (built by the first test run). The lead must run, with the host binary set:
  `node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`. Hexagon choices were checked by grep of
  the imports of each file, not by the test.
- `fgos authority declare update` and `authority render` were not used: the same approval refusal. If the generated
  views derive from these YAML files, the lead should run `authority render` after the check passes.

## Review fix round

- `src/state/work.mjs` stays `kernel` and `src/state/decision-question.mjs` stays `domain` (their layering position, since
  domain files import them). Each exception reason now says the file reads the file system (node:fs), so the tag is a
  known gap, not a claim of purity. No importer was retagged.
- Reasons for `src/intake/plan.mjs`, `src/state/decision-question.mjs` and `src/state/retrospective-doors.mjs` now say
  they only read (plan.mjs: existsSync, statSync), not read and write.
- Verification: `test/scripts/doc-health.test.mjs` passes 12/12. `test/architecture.test.mjs` was NOT run to completion:
  it fails at `loadModel` with "Rust host binary unavailable (FGOS_HOST_BIN unset)", and this sandbox refused every
  command that sets `FGOS_HOST_BIN` (direct and via `env`) and refused reading `.fgos/installation/activation.json`.
  The lead must run, with the host binary set (`target/debug/fgos` exists in this worktree):
  `node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`.

## Concerns

- `queue.rs` (domain) calls `std::fs::symlink_metadata` at line 383; it was left as is (outside the listed gaps), so
  the architecture check may flag it. Same for any Rust file the test newly scans.
