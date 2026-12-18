# Closing report: phase time from the work-item phase facts

Branch `plan/pt15`, rebased on `origin/main` `e4a33eea48`; branch point of the gate runs `ae3f5601a8`. All three
phases ran inline in one session. Not landed: no `fgos land` and no `fgos release check` were run (the session was told
to stop at the branch). The plan's status was not changed.

## Commits

| commit | phase | what |
|---|---|---|
| `docs(fgos-lead): the lead records when a phase starts` | 2 | step 6 records `--status running` at a phase's start; renders regenerated |
| `feat(observe): phase time from the work-item phase status facts` | 1 | source, kinds, definitions, docs, changelog, the two consumer filters |
| `chore(git): regenerate the mutation census for the phase-time change` | 3 | census, regenerated after the rebase |

## Acceptance criteria

| # | mark | evidence |
|---|---|---|
| 1 | core | `apps/fgos/src/wiring/observe_sources/phase_status.rs`; `cargo test -p fgos --bin fgos phase_status`: 1 passed. The test feeds running, a replay that lost the race, done (with an offset), a plan status, a discussion status and an item status; exactly the two phase records come out, with subject, refs, attrs, `ts` = `at` in UTC and id. |
| 2 | core | `phase-time.query.json` reads `phase-status` spans by `ref:plan, ref:phase`, `minSample: 2`. `cargo test -p fgos --test all driving_definitions`: 2 passed; phase 1 is 2400 s, phase 2 (done only) is `insufficient` with a null span. |
| 3 | core | `driving_definitions` (plan-lead-time, m1-completion unchanged with the phase records in the store) and `cargo test -p fgos-supervision --test all definitions::` (14 passed) pass. The `rg` check shows a filter on every hit. Two consumers would have changed and were fixed (see decisions). |
| 4 | core | `apps/fgos/observe-kinds.json` adds `phase-status` to `fgos.plan.change`. Refs are not declared per kind (Observe checks a ref against the global subject kinds, and `phase` is already one in `observe-names.json`), so nothing else was declared. |
| 5 | core | `rg -n 'unmeasured' .../m2-owner-wait.query.json .../m2-worker-time.query.json` finds nothing. The reasons name `plan-owner-wait` and `phase-time`. |
| 6 | core | `rg 'phase-<id> --status running'` finds one line in each of the three skill files; a second `npm run build:skills` left no diff under `.agents/skills/fgos-lead` and `plugins/fgOS/skills/fgos-lead`. |
| 7 | core | `docs/platform/observe/spec.md` (sources line, the new phase-status record line, the question kinds line, the definitions paragraph) and `domains/coding/observe/README.md` ("Where time per plan comes from"); `changelog.d/261218-1500-phase-time-from-work-item-phase-facts.md`. |
| 8 | core, live-proof: lead | Follow-up, below. |

Live read on this checkout (`npm run fgos:dev -- metrics query --def .../phase-time.query.json --json`): exit 0, no
error, 130 rows; `plans/261217-2007-macos-git-wal-port` phase 1 answers `insufficient` (only `done`). Phases that
already carry both facts answer spans (for example `261213-0816-narrow-test-evidence` phase 8: 8065 s).

## Decisions made inside the frame

- **`watcher-active` also filters out `phase-status`.** Its filter was `fgos.plan.change ne priority`, which lets the new
  records into its `latest_per subject`: a phase `running` would mark a plan running, and a phase `done` would hide a
  running plan. `eq status` is not equivalent, because the same `where` also applies to `fgos.head.state` records,
  which have no `fgos.plan.change`; a second `ne phase-status` keeps the old behaviour. Proof: a phase-status record on
  the watcher-active nomatch fixture; it failed before the fix and passes after.
- **The watcher's `status_changed_since` ignores phase facts.** This query (`apps/fgos/src/wiring/supervision.rs`)
  makes a quiet tick full on any `fgos.plan.status` record. It now passes `--where fgos.plan.change!=phase-status`.
  Proof: `a_phase_status_fact_alone_does_not_make_the_watcher_tick_full`; it failed before the fix. The plan's
  footprint did not list this file or `core/watcher/**`; both edits are needed for criterion 3. `core/watcher/README.md`
  said production does not override this method, which is stale since `b6bf696c61`; the line is corrected.
- **A store the source cannot open answers no record, not a failure.** The source shares `fgos.plan.status` with the plan
  history, so a failure would mark every plan-status definition `source-failed`. The existing test
  `the_real_binary_measures_lead_time_from_the_last_ready_in_git_plan_history` showed it (fresh state root, no machine
  id) and now passes. A stream that opens but cannot be read still fails.
- `m2-owner-wait` and `m2-worker-time` carry `row.kind` equal to their name instead of `unmeasured`, as
  `plan-lead-time` does. No reader uses `row.kind` of these two.
- Phase-status records are written inline in `driving_definitions.rs`, not added to `test/fixtures/observe/driving/plan-status.jsonl`, which is outside the footprint.

## Proof commands named in the plan that do not run as written

- `cargo test -p fgos --lib phase_status`: `fgos` has no library target. Ran `cargo test -p fgos --bin fgos phase_status`.
- `cargo test -p fgos --test driving_definitions` and `cargo test -p fgos-supervision --test definitions`: both files
  are modules of the aggregate `all` target. Ran `--test all driving_definitions` and `--test all definitions::`.

## Gates

| gate | exit | note |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | |
| `cargo clippy -p fgos -p fgos-supervision --all-targets -- -D warnings` | 0 | |
| `cargo test -p fgos --bin fgos phase_status` | 0 | 2 passed (the source test and the watcher tick test both carry the name) |
| `cargo test -p fgos --bin fgos a_phase_status_fact_alone` | 0 | 1 passed |
| `cargo test -p fgos --test all driving_definitions` | 0 | 2 passed |
| `cargo test -p fgos-supervision --test all definitions::` | 0 | 14 passed |
| `cargo test --no-fail-fast -p fgos --test '*'` | 0 | every integration target green |
| `cargo test --no-fail-fast -p fgos-coding -p fgos-supervision` | 0 | |
| `fgos coding test run --base ae3f5601a8` | 1 | red classified below |
| `npm run build:skills` twice | 0 | no diff on the second run |
| `fgos coding authority check --diff origin/main` | 0 | 0 violations |
| `fgos coding plan check <plan>` | 0 | |
| `node scripts/git-one-door-scan.mjs --root <wt>` | 0 | census regenerated with `--write-census` and committed |
| `node scripts/check-decision-citation-drift.mjs` | 0 | no new findings |

After the rebase on `e4a33eea48`: fmt check, the three proof tests, the census test, the authority check and the plan check were run again, all exit 0.

### Red in the affected run, classified

- Node, 50 of 843 failed in the parallel run (concurrency 23, loaded machine). Rerun alone on the tip: 45 pass, so
  they were load (most failed with `git-addon-unavailable: digest mismatch`).
- `test/setup/git-mutation-census.test.mjs`: mine (the census did not match the payload once `fgos-lead/SKILL.md`
  changed). Fixed by the census commit; passes.
- `instruction-projections` (2 tests), `committed-config-render`, `verify-regenerate-formats-rust`: fail the same way
  at `ae3f5601a8` in this worktree. They read ignored files a linked worktree does not have (`.fgos/config.yaml`,
  the outside instruction texts). Environment, not trunk red.
- Rust, `fgos --bin fgos`: `mailbox_body::a_body_is_read_from_the_senders_mirror...` passes alone (load).
  `session_rotation_hook::a_session_opened_by_hand_gets_the_rules...` fails alone. It reads
  `$CARGO_MANIFEST_DIR/../../.fgos` (ignored files a linked worktree lacks), in a file this change does not touch.
  Environment.

## Query cost (risk proof point)

`npm run fgos:dev -- metrics query --def domains/coding/observe/definitions --json`, debug build, loaded shared machine,
three runs each: branch point 50.7 / 39.6 / 45.3 s (median 45.3 s); this tip 60.1 / 50.5 / 50.8 s (median 50.8 s).
About 5 s more per full query, which is the work-item stream folded once. The plan history walk still dominates. The
watcher's ticks read `fgos.plan.status` too, so they pay the same fold.

## Follow-ups

- **Criterion 8 [live-proof: lead].** On the activated release that carries this plan, once five plans reached `done`
  with their leads following step 6, read `fgos metrics query --def domains/coding/observe/definitions` and confirm a
  `plan-owner-wait` row (when it asked), a `phase-time` row per phase and an `m2-worker-time` row when it ran a unit.
  Owner: lead. The secretary should note it on `p-jt5odgcguq`.
- **The plan's proof commands name targets that do not exist** (`--lib`, `--test driving_definitions`,
  `--test definitions`). A plan check or the planner skill could resolve test target names against `Cargo.toml`.
- **Projection cost on the watcher tick.** If the extra fold shows in watcher tick time after activation, the source
  could be skipped for queries whose `where` excludes `phase-status`. That is an Observe change and needs its own row.
