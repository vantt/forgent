# Phase 5c: Porting store moves into the distill skill

Decided D (owner, 2026-12-15, chat): porting state goes back to the distill skill; the platform stops carrying it. Q-C's (b) assumed a host event door a script could append through, which does not exist (`reports/phase-05c-blocked.md`). The events stay the truth (L3), now as the skill's own append-only JSONL file.

Layer: T7 Work (porting). Size: 0.5 agent session(s). Depends on: 0. Wave 16.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §1 porting rows, §5 Q4
- docs/platform/distillery/spec.md:160
- `reports/phase-00-recount.md` §7 Q-C

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/state/porting.mjs`
- `src/state/porting-store.mjs`
- `core/skills/distill/scripts/`
- `package.json`
- `docs/platform/distillery/spec.md`
- `packages/event-store/contracts/consumers.v1.json`
- `test/state/porting.test.mjs`
- `test/state/porting-store.test.mjs`
- `test/skills/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5c.md`
- `core/skills/distill/`
- `test/skills/distill-move.test.mjs`
- `packages/component-authority/model/components.yaml`
- `docs/platform/event-store/spec.md`
- `docs/platform/architecture-map.md`

## Steps

1. Move the transition table and its precondition/compare-and-set logic into `core/skills/distill/scripts/porting.mjs`, which also owns the record: one append-only `docs/distillery/porting-events.jsonl` in the learning area beside `porting-log.md`, written under one lock file; `distill.mjs move` appends there and renders porting-log.md's Status column from the fold.
2. One-time migration: `core/skills/distill/scripts/migrate-porting-events.mjs` (replaces `migrate-porting-state-backfill.mjs`) imports the events of `fgos events export --stream project:porting`, then seeds every log row still missing.
3. Delete from the platform: `src/state/porting{,-store}.mjs`, the `forgent/state/porting{,-store}` package exports, `packages/work-state/contracts/porting-event-streams.v1.json` (its `package.json` files entry and authority contract row), the porting row of `consumers.v1.json` and its cache file name in `src/convention/fgos-file-registry.mjs`, and the `components.yaml` exception. The Rust event-store registers porting types only through that manifest, so no Rust code changes; the legacy `porting/` read path stays so old events remain exportable.
4. Move the lifecycle spec to `core/skills/distill/references/porting-lifecycle.md`; `docs/platform/distillery/spec.md` keeps a pointer and the decision-history line. Fix the references in the event-store, work-state and system-overview specs.
5. Retire `test/state/porting.test.mjs` and `test/state/porting-store.test.mjs`; their behaviours (transition table, compare-and-set, first add stands, cross-process race, log resync) are owned by `test/skills/distill-porting.test.mjs`. The view-cache, consumer-gate and git-clean cases are retired with the mechanism.
6. Not done here, left as follow-ups: the `porting-events` hot-lock resource (holder-lock registry, `hot_record::RESOURCES`, `src/state/hot-lock.mjs`) has no user any more and goes with 5m or a holder-lock change; the outside project forgent-workshop imports `forgent/state/porting-store` and must switch to the skill script.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- the distill porting proof passes (`node --test test/skills/distill-porting.test.mjs`)
- `cargo test -p fgos-event-store -p fgos-holder-lock`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format: the `project:porting` stream keeps its events, and `.fgos/cache/porting-state.json` is left untouched (no reader any more).
