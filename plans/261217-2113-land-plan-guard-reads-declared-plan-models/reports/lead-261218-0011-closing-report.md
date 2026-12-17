# Closing report: the land plan-file guard reads declared plan models

Plan `261217-2113-land-plan-guard-reads-declared-plan-models`, row `p-kf4qq3kn5x`. Branch `plan/2113-refresh`, worktree
`forgent-worktrees/2113-refresh`, base `origin/main` `1c7c18ca25`. One phase, one commit: `997d8868ab`. Status stays
`draft` (owner's instruction while coding); land and push are the owner's.

## Impact analysis (phase step 1)

`fgos dispatch decide --for impact-analysis` answered `mechanism: unavailable` (`tool.missing`: GitNexus is not on this
machine), so the proof is weak: a text search (`rg`) over `plan_file_change`, `is_plan_file`, `plan_file_change_at`,
`changed_plan_files`, `packs::parse`, `shipped_all`, `plan_check`, `AskCoding`, `install_coding_pack`. It found the
caller list in `plan.md`, plus one more reader: `domains/coding/rust/src/cli.rs` parses the embedded `pack.yaml`, so
the new key must parse there too (it does; `fgos-coding` tests green). The observe source's private `is_plan_file`
(`main_commits.rs`) is a different function and is untouched (non-goal).

## Acceptance criteria

1. [core] **met.** `rg -n 'plan-v1|Some\("plans"\)|fn is_plan_file' packages/supervision/rust/src/plan_guard.rs` prints
   nothing. The guard takes `&[PlanModel]` (`contract`, `files`); `model_for` and `PlanModel::covers` replace
   `is_plan_file`.
2. [core] **met.** `domains/coding/pack.yaml` declares `planModel: {contract: plan-v1, files: plans/*/plan.md, check:
   plan check}`. `cargo test -p fgos-host-runtime`: 48 + 58 passed; the malformed-manifest proof
   (`a_pack_manifest_loads_its_verbs_and_rows_and_each_malformed_one_is_refused_by_name`) now has 15 `planModel`
   cases (not a mapping, a missing field, an extra field, an empty or non-string id, `**/` or `*/` first segment,
   absolute, `..`, empty segment, `a**`, an unknown verb, a verb missing its sub-command, an unknown sub-command, three
   words), each refused `pack-manifest-invalid`.
3. [core] **met.** Every existing case of `packages/supervision/rust/tests/plan_guard.rs` runs under the coding model
   with the same expected code; `cargo test -p fgos-supervision`: all targets green (16 + 125 + 5 + 47 + 76 + 44).
4. [core] **met.** Same file: `a_path_that_is_not_a_plan_file_and_an_unchanged_plan_file_always_pass` passes an
   uncovered file (and a plan path with no models) with all four rules on, broken bytes and a `lead:` line;
   `a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass` refuses a covered new file carrying
   `lead:` with no `contract:` and with an unknown id (`claim-not-held`);
   `dropping_the_plan_v1_marker_refuses_and_a_legacy_plan_without_it_passes` shows a second model keeping its own
   marker (`brief-v1`), and the coding id is no marker of it.
5. [core] **met.** `a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves`
   (`supervision_verbs.rs`) and `a_heads_paths_land_that_drops_a_plans_contract_marker_is_refused_by_the_plan_file_guard_before_any_ticket`
   (`head_relay.rs`) now run on a fixture release whose coding manifest is the repository's own `pack.yaml`; the first
   also refuses `pack-manifest-invalid`, naming `'coding'` and `'other'`, for a release whose second pack declares
   `plans/**`, and the trunk does not move. Both ran (no `skip:` line with `--nocapture`). Mutation check: with
   `planModel` removed from `pack.yaml` both turn red; restored.
6. [core] **met.** `git grep -n '"coding"\|"plan", "check"' -- apps/fgos/src/main.rs apps/fgos/src/wiring/backlog_host.rs apps/fgos/src/wiring/backlog_checkpoint.rs`
   prints nothing. `pack_release` ready cases (in `--test all`, 286 passed), `backlog_checkpoint` 85 passed (fake asker
   takes the plan file), `supervision_verbs` 51 passed incl. `supervisor_widen_on_a_fast_plan_...`.
7. [core] **met.** No new land step and no process: `run_land` calls `pack_exec::shipped_all` once and hands the result
   to `derived_files` and `pack_exec::plan_models`; the consent hook receives the models. The land tests that read the
   answer's step names (`land_pushes_a_branch_...` and the rest of `supervision_verbs`) pass unchanged.
8. [core] **met.** Land spec (Must not own, Trust boundary rewritten: the unconfined `fgos land` paragraph was stale;
   decision-history line citing `q-dhuqnp3llv`), supervision spec ("Footprint escape" row), host invocation spec (pack
   manifest decision line). Schema `domain-pack.v1.json` documents `planModel`.

## Checks

- `cargo test`: fgos-host-runtime 48 + 58; fgos-supervision as above; fgos-coding 99 + 149; fgos-run-supervisor green;
  fgos `--bins` 750 passed, 1 ignored; `--test all` 286; `supervision_verbs` 51; `backlog_checkpoint` 85;
  `backlog_door` 29. 0 failed (one `pack_route` case needed its expected verb list updated: the stub manifest now
  declares `plan`).
- `cargo fmt --all --check` clean; `cargo clippy -p fgos -p fgos-host-runtime -p fgos-supervision --all-targets -- -D warnings` clean.
- `node scripts/git-one-door-scan.mjs --root . --write-census`: 0 undeclared; census re-pinned. The pack spawn site
  moved from `capture` to `capture_shipped`, so its declaration in `scripts/lib/git-one-door-declarations.v1.json`
  was re-keyed (`shipped:d75297...`).
- `verify.regenerate.run` pieces (`npm run build:skills`, `fgos coding authority render`): no change.
- `fgos coding authority check --diff origin/main`: ok, 0 new, 3 old (report only).
- `node scripts/check-decision-citation-drift.mjs`: no new findings (76 baselined).
- `node scripts/plan-contract-check.mjs --plan` on this plan: ok.

## Closing gate

- `npm run fgos:dev -- coding verify --base origin/main` refused at its first check: the dev host's pack runs the
  project's activated host (`fgos coding authority check`), and that release predates 2108, so its manifest reader
  refuses `generatedFiles` in the dev payload's `pack.yaml` (`pack-manifest-invalid: unknown key 'generatedFiles'`).
  This happens with origin/main's own `pack.yaml`; it is not this change. Recorded as friction.
- `fgos coding verify --base origin/main` (installed host) on `997d8868ab`: authority ok (0 new); fmt and citations
  ok; tests (`fgos coding test run`): Rust whole workspace 5506 passed, 0 failed, 16 ignored; node 941 tests, 935
  pass, 5 fail. The failing files all pass alone: `test/cli/fgos-workflow-propose.test.mjs` 2/2,
  `test/git/e2e-consumer-noncoding.test.mjs` 2/2 (the `git-addon-unavailable: digest mismatch` load flake 2108
  recorded), `test/scripts/doc-health.test.mjs` 12/12. The run wrote no evidence (`verify-tree-changed`) because this
  report was created in the worktree while it ran; no code changed.
- `fgos release check --worktree <path>` needs a head session (`FGOS_HEAD_REQUEST_SOCKET`); it is left to whoever
  lands.

## Deviations

- `apps/fgos/tests/pack_route.rs` expected verb lists changed (`authority, plan, verify`), because the fixture
  manifest now declares the `plan` verb its `planModel` needs. It is in the footprint.
- `supervision_verbs.rs`'s own `release()` fixture now ships any list of packs (it is a separate test target and
  cannot reuse `pack_release.rs`'s `Scene`); `head_relay.rs` (in `all`) reuses `pack_release::Scene::with_pack` via a
  new `release_vars()`.
- `packages/component-authority/model/components.yaml` still describes the coding pack manifest without naming
  `planModel` (outside the footprint; a description only).

## Follow-ups

- Live proof (no criterion asks for it): on the release that carries this change, a branch adding a claim line to a
  coding plan is still refused `claim-not-held`.
- The checkpoint, portfolio, claim render and observe sources still assume `plans/<dir>/plan.md` (non-goal).
