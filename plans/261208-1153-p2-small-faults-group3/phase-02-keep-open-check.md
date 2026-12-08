# Phase 2: A done plan must list its named debt in keepOpen

Row: p-5zmej72z2l. Capability: `code:implement`. Criterion 2 (core). Owning proof: one test in
`test/scripts/plan-contract-check.test.mjs`.

## Inputs
- `scripts/plan-contract-check.mjs` (the check the land door runs on every landed plan; constants such as
  `UNATTENDED_RUN_REQUIRED_FROM`, `doneBacklogRows`, the frontmatter read through the YAML door).
- `test/scripts/plan-contract-check.test.mjs` (fixture helpers and the date-cutoff tests to copy the pattern from).
- `core/skills/_shared/plan-contract.md` section 2 (frontmatter keys) and section 3 item 8.
- `packages/supervision/rust/src/land.rs` `close_cited_items_in` and `docs/platform/supervision/spec.md` "Plan close and
  the landed branch": the door already skips every `keepOpen` row; this phase changes no Rust.
- `plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/lead-261207-2312-closing-report.md` section
  "Named debt" (the shape in use: a `## Named debt` heading with one bullet per item that names a row id).

## Footprint
`scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`,
`core/skills/_shared/plan-contract.md`, `changelog.d/261208-1153-p2-small-faults-keep-open-check.md`.

## Steps
1. Document in `plan-contract.md` section 2 the `keepOpen` key (list of source backlog ids the plan keeps open at
   close; the land door leaves them untouched) and in section 3 the closing-report shape: a `## Named debt` heading
   whose list items name source rows by id; every source row so named must be in `keepOpen` before the plan is `done`.
2. In the check, for a plan with `status: done` and `created` on or after 2026-12-09 (a named cutoff constant, like
   the others): read the plan's `reports/*closing*.md`; collect backlog ids under `## Named debt`; every id that is
   also in `source` and not in `keepOpen` is an error naming the id and the file. No closing report, or no such
   heading, is no error.
3. Test (title names the behaviour; says why no test covers it: the check never read reports): a done plan with a
   source row named under Named debt and no `keepOpen` fails; the same plan with `keepOpen` listing it passes; an
   older plan is exempt; a Named-debt id that is not in `source` is ignored.
4. If the shared fragment is projected into generated skill or plugin copies, regenerate them through the repo's
   render door (`land.regenerate` covers it at land); do not hand-edit a projection.
5. Changelog fragment (`- Changed:`).

## Verify
`node --test test/scripts/plan-contract-check.test.mjs`, then
`node scripts/plan-contract-check.mjs --plan plans/261208-1153-p2-small-faults-group3`. Pass: the new and old cases
pass, and this plan itself passes (it has no closing report yet).

## Rollback
`git revert` the phase commit.
