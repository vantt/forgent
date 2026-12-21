# Closing report: startup-tokens first-turn metric (phases 01 to 05)

All phases landed straight on main (no plan branch): 01 = 74b54b4f27, 02 = 199ba50537, 03 = fac8754481, 04 = 89c60b53ea.
Landing rule of the owner for this run: no `fgos release check`, no `fgos land`; the proof below is the plan's own
tests plus the affected tests, run on a worktree at origin/main (91450e9a62). Every check was green, so there was no red
to compare with a clean origin/main.

## Proof run (origin/main 91450e9a62)

| check | answer |
|---|---|
| `cargo fmt --all -- --check` | clean |
| `cargo test -p fgos-agent-start-context -p fgos-observe` | all suites ok (includes `transcript_records_test` and `coach_views`) |
| `cargo test -p fgos --bin fgos` | 777 passed, 0 failed, 1 ignored |
| `npm run fgos:dev -- coding authority check --diff origin/main` | ok, 0 violations, 2295 covered files |
| `node scripts/git-one-door-scan.mjs --root . --check-census` | 0 undeclared sites |

## Definition runs on the merged tree

`npm run fgos:dev -- metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json` answered
`ok: true`, definition `startup-tokens.v1`, no `unmeasured`. Seen from this cage it returned 17 sessions
(coverage matched 17, skipped 0):

| persona | agent_cli | composed_match | count | avg total | p50 | p90 | composed bytes avg |
|---|---|---|---|---|---|---|---|
| plain | claude-code | none | 16 | 61953.7 | 61774 | 62206 | unknown (null) |
| secretary | claude-code | session | 1 | 62646 | 62646 | 62646 | 12084 |

This proves the definition runs; it is not the baseline (cage-limited view).

## Evidence per acceptance criterion

1. [core] Kind `fgos.session.first_turn`, one record per session id, run-directory roots, earliest-run copy:
   owning test `packages/observe/rust/tests/transcript_records_test.rs` (first_turn cases), green in the crates run.
2. [core] Persona, agent CLI, composed bytes and `composed_match`: matcher unit tests in
   `packages/observe/rust/src/sources/first_turn.rs`, the transcript test, the agent-start-context test (launch becomes
   the ref) and the head-start test in `apps/fgos`; all green. Live: the secretary row above matched by rule `session`.
3. [core] Definition `startup-tokens.v1`: `coach_views.rs` green; the query above answers with its groups and columns.
   The estimate (bytes / 4) and remainder are derived in the baseline report, as the plan says.
4. [core][live-proof: supervisor] Baseline on fg-server after a release carrying this plan is active: NOT done here.
   One follow-up row opened: **p-t47by2z34h** (owner supervisor). Row p-by7livlrl6 (other agent CLIs) already exists
   and is not duplicated.
5. [core] `docs/platform/observe/spec.md` and `docs/platform/agent-start-context/spec.md` were updated in phases 02 and 01.

## Leftovers

- p-t47by2z34h: the live baseline (criterion 4).
- Source row p-r6jn7tmawe closes through the plan being done.
