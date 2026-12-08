# Closing report: small P2 faults, group 3

Branch `p2-small-faults-group3/main`, pushed for the fg-server2 land. Nothing was landed or released from the worker
machine.

## Done

- Phase 1 (p-ancvomg2vt): the commit-time syntax gate already existed on main (`f5fc3b7cc2`, `7b17906962`); this plan
  made a write that could not be checked (`node` missing or timed out) an infrastructure failure of the unit
  (`commit-failed:writes-unchecked`) instead of a policy refusal, kept `writes-unparsable` as the policy refusal, and
  documented both. The reason string differs from the plan's `syntax-invalid` wording.
- Phase 2 (p-5zmej72z2l): the plan check refuses a done plan whose closing report names a source row under
  `## Named debt` without listing it in `keepOpen`; plans created before 2026-12-09 are exempt.
- Phase 3 (p-5iq6tnsjdl): dropped, citing D1 of `ds-yf3vnbidi6`; 525 merges replayed, no conflict on hand-written source
  (`reports/overlap-disposition.md`).
- Phase 4: doctor baseline (`reports/doctor-baseline.md`).
- Phase 5: journal counts read no ledger entry body.
- Phase 6: one `ssh-keygen -l` per distinct key per process.
- Phase 7: mailbox measured; every signal was zero, so no cause and no fix (`reports/mailbox-measure.md`).

## Withdrawn

- Phase 8: its precondition is unmet. Row p-oltzcvhioi (release run and lead check share one gate seat) is still
  `proposed`, so no activated release contains it. The phase is withdrawn and p-gjurdvd6a7 stays open.

## Proof

- `cargo test --workspace --no-fail-fast`: 5 508 passed, 4 failed. All four are environment faults of the worker
  machine, none in files this plan changed: `authority_render_check_...` (model file missing under the main checkout's
  `.fgos/authority/model/`), `dispatch_explain_...` (no account available on this machine), and two tests that fail
  with `rule-owner-unknown` / "the project has no name" (the same refusal makes `npm run build:skills` fail here).
- `npm test`: not green on the worker machine, and not proved green. The first run had 118 failures in 6 682 tests; most
  were `ENOSPC` / `Disk quota exceeded` / `EIO` because root disk reached 99 % during the run. A rerun of the failing
  files (except `test/architecture.test.mjs`, whose 29 failures are the authority-model refusal above) after the disk
  was freed left 54 failures in 541: fixture builds that failed with `git-timeout` after 33 s under host load
  (`test/rust-host/fgctl-*`, `help-routes`), plus the authority-model refusals. No failing test is in a file this
  plan changed (`plan-contract-check`, git, identity, execution engine all pass). The fg-server2 land gate is the
  proof that owns green.
- `fgos release check --worktree <path>` was not run: the host was at load 20 to 110 and root disk reached 99 % during
  the build. The fg-server2 land gate is the owning run.
- The generated `plugins/fgOS/skills/_shared/plan-contract.md` is stale until `land.regenerate`, because
  `build:skills` fails on this machine.

## Named debt

- p-eiwz6yypdg: doctor is not at 12 s; the estimate is about 30 s. Remaining causes: `event-store-machine-id`,
  `delivered-not-on-trunk` and the 962 real `-Y verify` runs. Re-measure on a quiet host after release; the owner
  decides the target.
- p-whvn2fgyep: no measured cause; the live head-mail suite was not run.
- p-6rkfzc5n6i: the live suite and the cross-machine case were not run; they need a supervisor-held quiet window.
- p-gjurdvd6a7: phase 8 withdrawn (precondition unmet).

## For the supervisor

- Ask the supervisor (coordination-help) to withdraw phase 14 of `261207-1719-speed-stability-umbrella`; this report
  is authoritative for p-eiwz6yypdg.
- Separate finding: `.fgos/runtime/mailbox/sync.log` repeats `Read-only file system` event-store errors (last
  2026-11-28); a row may be worth opening.
- Disk: three Cargo target directories of this plan filled the root disk to 99 %. Their lanes are closed; reap with
  `fgos worktree targets --reap`.

## Owner choices

- The owner chose option A for phase 1 (unchecked writes are infrastructure).
- The 12 s doctor target and any mailbox fix come back to the owner as measured figures, not as questions here.

## Handed to fg-server2 (this machine has no supervisor and could not carry them)

Everything below needs the machine that lands, or a supervisor. Nothing here was run on the worker machine.

1. **Full gate.** `fgos release check --worktree <path>`, `npm test` and `cargo test --workspace --no-fail-fast` on the
   branch tip. On the worker machine they were not proved green (host load, root disk at 99 %).
2. **Confirm the worker-machine failures fail on `main` too.** Run these on a clean worktree of `main`; each that also
   fails there is not caused by this plan:
   - cargo, `-p fgos`: `wiring::context_engine::owners::tests::the_real_model_names_a_component_and_a_domain_as_owners_and_refuses_an_unknown_one`,
     `wiring::session_rotation_hook::tests::a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context`,
     `authority_render_check_finds_every_view_of_this_repository_in_sync_with_the_model` (`--test authority`),
     `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node` (`--test cli_tests`).
   - node: `test/architecture.test.mjs` (29 cases, "the retired-names row exists and allows no file"),
     `test/rust-host/fgctl-upgrade.test.mjs`, `fgctl-init.test.mjs`, `fgctl-init-download-sources.test.mjs`,
     `help-routes.test.mjs` (fixture build `git-timeout`), `test/state/runtime-coordination.test.mjs`,
     `test/state/store.test.mjs`, `test/setup/instruction-projections.test.mjs`,
     `test/scripts/mailbox-live-confined.test.mjs`, `test/workflow/workflow-runner-resume.test.mjs`,
     `test/verbs/merge/approve.test.mjs`.
   The test of this plan's own files (`plan-contract-check`, the git `incidents` and `wal` tests, the identity
   `signing` tests, the execution-engine tests) passed on the worker machine.
3. **Regenerate generated files at land.** `plugins/fgOS/skills/_shared/plan-contract.md` is stale and
   `packages/git/contracts/mutation-census.v1.json` was regenerated on the worker machine only for the files of this
   branch; `npm run build:skills` fails there with `rule-owner-unknown`. `land.regenerate` must run after the merge.
4. **Doctor re-measure (rows p-eiwz6yypdg).** After the release that contains this branch is activated, run
   `fgos doctor --json` three times on a quiet host under `systemd-run --user --scope -p MemoryMax=4G`, record wall time
   and per-row time, and replace the estimate in `reports/doctor-final.md` with the figures and the 12 s verdict.
5. **Supervisor request (coordination-help).** Withdraw phase 14 of `plans/261207-1719-speed-stability-umbrella` as
   measured and delivered here; this report is authoritative for p-eiwz6yypdg.
6. **Live head-mail suite (rows p-whvn2fgyep, p-6rkfzc5n6i).** In a supervisor-held quiet window with idle heads:
   `FGOS_LIVE_HEADS=1 node --test test/live/mailbox-heads.live.mjs`, plus `FGOS_LIVE_HEADS_REMOTE_PEER` if a second
   machine is up. Add the per-case result to `reports/mailbox-measure.md`.
7. **Phase 8 (row p-gjurdvd6a7).** Withdrawn here because p-oltzcvhioi is still `proposed`. If it lands and its
   release is activated, two `fgos release check --worktree` runs started together would take the measurement.
8. **Impact analysis.** `detect_changes` of GitNexus was not run (no such tool in the worker session); the diff was read
   by hand. Run it before the land if the capability is full.
9. **Rows at the closing land.** The land door closes p-ancvomg2vt and p-5zmej72z2l and leaves the four `keepOpen`
   rows `proposed`; check with `rg '^status:' plans/backlog/p-eiwz6yypdg-*.md`. p-5iq6tnsjdl is already `dropped` in
   the branch; `plans/backlog.md` and `docs/history/backlog-execution-reconciliation/RECONCILIATION.md` still list it
   as proposed and are regenerated or updated by the land.
10. **Cleanup.** `fgos worktree targets --reap` for the closed Cargo lanes of this plan (the target directories were
    already cleaned on the worker machine), and `fgos worktree remove` for the worktree after the land.
11. **Separate finding for a new row.** `.fgos/runtime/mailbox/sync.log` repeats `Read-only file system` event-store
    errors (last written 2026-11-28).
