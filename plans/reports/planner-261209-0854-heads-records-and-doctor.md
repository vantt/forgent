# Planner report: heads, records and doctor (2026-12-09)

Plan: `plans/261209-0854-heads-records-and-doctor/` (plan.md plus six phase files), `status: draft`, base main `19e8d18477`.
`node scripts/plan-contract-check.mjs --plan plans/261209-0854-heads-records-and-doctor` prints `ok`; a copy set to `ready`
with a `base` also prints `ok`. `fgos resource-check --plan` finds no collision. Nothing was committed, landed or pushed;
no code or other plan was edited.

## Rows kept, and what is left of each

| Row | State found on main | What the plan does |
|---|---|---|
| p-oltzcvhioi | Holder naming built (`0b27413b57`); seat priority not built (group-1 closing report, criterion 13) | Phase 3: one waiting marker plus one per-caller rule in `take_gate`; debt-ok |
| p-eyasteoo6w, p-dy7wrhz5vr, p-pjg5arkr7q | Open. One writer (`build_unit_summary`, `packages/execution/rust/src/unit_record/mod.rs`), one reader (`packages/run-result/rust/src/projection/mod.rs`). Found a bug: reader reads `workflow.runId`, writer writes `workflow.caseId`/`activity`, read contract says `runId/stepId/unitId`; that is why `fgos.workflow` is empty on every unit record | Phase 1: category and reason copied from `derive_outcome` (reuses `fgos.run.category`/`fgos.run.reason`), re-run mark from the existing `supersedesRunId`, workflow and pattern copied onto each attempt, contract and reader aligned to the writer's keys, council definitions filter on workflow |
| p-lkbkcthzmi | Threshold already named in session-host spec 8.3 and set in `core/config-standard/sessionRotation.yaml`; reason and context level already logged by `stop-trace.jsonl` (`2c10a76a48`) | Phase 2: only the token-cost measurement and one spec line; threshold untouched |
| p-eiwz6yypdg | Memory fix in (umbrella phase 1, `afffec011d`); umbrella phase 14 done with no fix; group 3 fixes landed but doctor never re-timed | Phase 4: re-time on a release that contains group 3, bisect and fix the top remaining causes in their own rows (`event-store-machine-id`, `delivered-not-on-trunk`, `-Y verify`); 12 s stays the goal, figure goes to the owner (debt-ok) |
| p-u4gmg3dqfx | 79 of 89 already fixed by `186371db02` (status migration). 10 unreadable remain: 5 empty priority, 2 YAML-invalid front matter, 1 non-list `source`, 2 `running` plans with no phase table | Phase 5: repair front matter only; reader stays strict (one path, L10). Program board and two draft plans stay as named debt |

## Row dropped, with evidence

- p-i3wtdpfeyk: already fixed. `apps/fgos/src/routing.rs:735` lists `wake-at`, `plan`, `phase` for `session stop`; line 1007 maps them; unit test `the_other_contract_verbs_map_their_words_and_flags` asserts them; host side `src/session-host/head-request.mjs:671` accepts them with two tests in `test/session-host/head-request.test.mjs`. Commits `d06b613b3a`, `ee455dd153`, both ancestors of main. Phase 6 closes the row with this evidence.

## Overlaps and how resolved

- `261207-1719-speed-stability-umbrella` (ready): its doctor phases 1 and 14 are `done` and landed (`afffec011d`), so the M0 doctor memory dependency is already met in code; only rc, gate and close phases remain. Not placed in `blockedBy` (it would hold the record phase and others for a release step this plan does not need). Phase 4 is wave 2 and starts with a check that the activated release contains group 3; if not, it waits by name.
- `261208-1033-full-gate-green-under-load` (running): holds `head_request.rs` and cites p-oltzcvhioi in `source`; its phase 4 step 3 decided no queue. Phase 3 is wave 2, rebases on it, and builds only a marker and a rule. Phase 6 asks the supervisor to settle the row claim.
- `261208-1813-no-waiting-on-people` (draft): shares `head_request.rs` (phase 3) and `docs/platform/session-host/spec.md` (phase 2, one line); overlap warns only, met at land. I touch nothing in `packages/supervision/rust/src/*`.
- `261208-1813-release-land-no-false-fail`, `261208-1813-confinement-live-after-rc`: no shared path.
- Note: the referee's computed wave puts phases 3 and 4 in wave 1 since they have no `depends-on`; the "wave 2" in the table is the planned start order and is written as text, not enforced.

## Open questions (none block the draft)

1. Gate-seat priority (phase 3) is a new mechanism that the running full-gate plan chose not to add (RUL104). Wanted? If the owner says no, drop phase 3 and keep p-oltzcvhioi open.
2. Program board (`261017-1313-...`, `running`, no phase table) and `261018-0914-git-component-fgos-git` (`running`, no table) cannot become readable by front matter alone unless the git plan is provably `done`. Board: add a one-row phase table, or keep it as a named leftover? The two drafts `261118-1117-external-ui-integration-multica` and `261124-1026-harden-next-round` fail `--all` for body gaps; finish, withdraw or leave?
3. Phase 1 closed set: the groupable failure set is `fgos.run.category` (7 values) with `reason` from `derive_outcome` as the finer name; `policy-<code>` and `verdict-<x>` suffixes come from other vocabularies. Acceptable, or does the owner want one flat list collapsed in the record?
4. Phase 1 marks only the re-run kinds that have a real code path (`resume` via `predecessorRunId` is confirmed; `reopen` and `retry` paths were not found in the engine and are to be searched in the phase, not invented).
5. Plan 261207-1719 and plan 261208-1033 cite p-eiwz6yypdg and p-oltzcvhioi; their closing lands could close rows this plan keeps open. Supervisor has to settle that (host step in the plan); this machine has none.
6. `fgos can-i` was not run for the host steps (no supervisor here); the validator must confirm them before `ready`.

Status: DONE_WITH_CONCERNS
Summary: Draft plan with six phases written and passing the contract check; one row dropped as already fixed, two shrunk to a remainder, and a real projection key mismatch found behind the empty `fgos.workflow`.
Concerns/Blockers: Open questions above (gate-seat mechanism wanted, board and two drafts, host-step permissions unverified).
