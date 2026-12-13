# Phase 2: The fast-lane door, its slot and its widen limit

Waits on owner question 1 (`reports/question-1.json`). Serves acceptance criteria 2, 3 and 4. Starts after phases 1
and 5 have landed (it reads phase 1's vocabulary and fixture, and writes `apps/fgos/src/wiring/supervision.rs` after
phase 5).

## Inputs

- `plan.md` (Outcome, criteria 2-4, Authority map); `docs/platform/supervision/spec.md` sections 1.2 (admission,
  claim ref, placement), 4 and 4.2 (widen door).
- `packages/supervision/rust/src/wake.rs` (`admit_ready`, `order`, `Admission::admit`), `supervisor.rs` (`lead_load`),
  `portfolio.rs` (plan reader, widen, `effective_footprint`), `apps/fgos/src/wiring/supervision.rs` (verb routing of
  `supervisor widen` and `footprint`, the `Admission` adapter).
- Phase 1's `plan-vocabulary.v1.json` (`lanes`, `fastLane`) and golden fixture `test/scripts/fixtures/fast-lane-plan/`.
- The work-item door for reading a row (`fgos backlog show <id> --json`; in Rust, the read the backlog wiring already
  exposes: `rg -n "fn show|backlog show" apps/fgos/src/wiring`), the convention door for the plan directory name, the
  claim door (`backlog claim plan:<dir>`).
- `packages/session-host/contracts/head-permissions.v1.json` (supervisor rows) and `src/cli/command-registry.mjs`
  (`supervisor` subcommands).

## Files this phase may write

`packages/supervision/rust/src/{fast_lane.rs,lib.rs,portfolio.rs,supervisor.rs,wake.rs}`,
`packages/supervision/rust/Cargo.toml`, `packages/supervision/rust/tests/{fast_lane.rs,wake.rs,portfolio.rs}`,
`src/cli/command-registry.mjs`, `packages/session-host/contracts/head-permissions.v1.json`,
`packages/session-host/rust/tests/permissions.rs`, `core/config-standard/supervisor.yaml`,
`core/config-schema/supervisor.schema.yaml`, `apps/fgos/src/wiring/supervision.rs`,
`apps/fgos/tests/supervision_verbs.rs`, `docs/platform/supervision/spec.md`.

## Steps

1. Portfolio reader: read the optional `lane` frontmatter value into `Plan` (validated against the vocabulary's
   `lanes`). `order` puts a ready `fast` plan before every non-fast ready plan of the same priority.
2. Config: `supervisor.fastLaneLeads` (integer, minimum 0, standard 1, `@fgos:doc` and `@fgos:why` in both files).
   `lead_load` (the one count) also returns the running fast plans; admission admits a ready fast plan while fast plans
   are below `fastLaneLeads`, or else while the whole load is below `maxLeads`; a non-fast plan counts fast plans beyond
   the reserve against `maxLeads`. Keep `leadsLive` in `supervisor plans` the total and add `fastLeadsLive`.
3. `fast_lane.rs`: a pure renderer `render(row, facts) -> {dir, plan_md, phase_md}` producing the phase 1 golden
   fixture's text (dir `<yymmdd-hhmm>-fast-<row id>` from the convention door); refusals `row-not-open`,
   `row-already-planned` (a plan that is not `withdrawn` cites it in `source`), `row-area-not-a-component`.
4. Verb `fgos supervisor fast-lane <row> [--json]` in the wiring: read the row, render, then run the same admission
   facts and holds as `admit_ready` for that one plan: admissible writes the plan `running` with `lead`, `host`,
   `base` through `Admission::admit` (one paths land, claim ref) and starts the lead through the start port; held writes
   the plan `ready` in one paths land and answers the hold code. Answer `{plan, row, admitted, hold?, lead?, commit}`.
   Add the verb to `src/cli/command-registry.mjs` (the manifest regenerates) and one `allow` row `supervisor fast-lane`
   to the `supervisor` persona of `head-permissions.v1.json` (the secretary inherits it).
5. Widen limit in `portfolio.rs`: for a `lane: fast` plan, refuse `fast-lane-not-small: <rule>` (more than
   `fastLane.maxFiles` code paths, a glob, a guarded glob, a `plans/` path outside its own directory) before recording;
   code paths exclude the plan directory and `land.regenerate.files`, the same rule as phase 1's check.
6. Tests: `packages/supervision/rust/tests/fast_lane.rs` (render equals the fixture modulo variable fields; each
   refusal), `wake.rs` (criterion 3: reserve admits a fast plan at `maxLeads`, holds a non-fast one; both full holds
   the fast one; order), `portfolio.rs` (criterion 4), `permissions.rs` (the new row for supervisor and secretary, deny
   for lead), one wiring case in `apps/fgos/tests/supervision_verbs.rs` (criterion 2: verb on a fixture row writes one
   plan dir in one commit and starts one lead; at cap writes `ready`).
7. `docs/platform/supervision/spec.md`: section 1.2 gains the fast lane (verb, reserve, order), section 4 the verb row,
   section 4.2 the widen limit. Each new test title names its behaviour and says why no existing test proves it.
8. Run the land-ready close step of `domains/coding/AGENTS.md`; commit.

## Verify

`cargo test -p fgos-supervision --test fast_lane --test wake --test portfolio`,
`cargo test -p fgos-session-host --test permissions`, `cargo test -p fgos --test supervision_verbs`,
`cargo test -p fgos-config` (new key), `node --test test/cli/subcommand-flag-drift.test.mjs`; all pass. Land with
`fgos land <branch> --test test/cli/subcommand-flag-drift.test.mjs`.

## Rollback

Revert the land commit. No fast plan exists before this phase lands; `supervisor.fastLaneLeads: 0` disables the
reserve without code.
