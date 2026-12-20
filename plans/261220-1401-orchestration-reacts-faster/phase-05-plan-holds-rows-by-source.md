# Phase 05: A plan holds a row only through source

Row: p-7hr52jdvbi. Capability: `code:implement`.

## Inputs

- `domains/coding/rust/src/plan/rules.rs` (footprint rules near `footprint_missing`), `read.rs` (frontmatter).
- `packages/supervision/rust/src/standing_order_source.rs` `named_by_plan` and `fast_lane.rs` (read only): both judge
  a held row by `source:` alone, which stays the one rule.
- `core/skills/_shared/plan-contract.md` section 2 (`footprint` and `source` rows).
- Row evidence: keeper start seq 18715 (2026-12-09) for p-6rrwwlke77, held by footprint by plan
  261207-1719-speed-stability-umbrella.

## Footprint

`domains/coding/rust/src/plan/rules.rs`, `domains/coding/rust/tests/plan_check.rs`,
`core/skills/_shared/plan-contract.md`, the regenerated renders under `.agents/skills/**`, `plugins/fgOS/skills/**`,
`.claude/skills/**`, `changelog.d/261220-1401-plan-rows-by-source.md`.

## Steps

1. Run `fgos coding plan check --all` and note the result.
2. New rule for plans at `draft`, `ready` or `running`: every footprint entry under `plans/backlog/` names a row id
   (the `p-...` prefix of the file name or glob) that is in `source:`; otherwise an error naming the id. Plans
   created before 2026-12-20 warn instead of fail, as other dated rules do.
3. Contract text: the `source` row of section 2 says a plan holds a backlog row only by listing it in `source:`.
   Run `npm run build:skills` to regenerate the renders; never edit them by hand.
4. Tests in `domains/coding/rust/tests/plan_check.rs`: footprint row in source passes; footprint row missing from
   source fails a new plan and warns an old one.
5. Run `fgos coding plan check --all` again: no new error.
6. Changelog fragment (`- Changed:`).

## Verify

`cargo test -p fgos-coding --test plan_check` pass; `test/setup/skill-wrappers.test.mjs` passes;
`fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green.

## Rollback

Revert the phase commit and run `npm run build:skills`.
