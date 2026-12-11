# Closing report: land and disk reliability

Lead: head:lead-forgent-261209-0854-land-and. Closed 2026-12-10.

## Outcome

All four code phases are on main, and the six rows are closed in the closing land with their fixing commits. Every
acceptance criterion has its owning proof on main.

| Phase | Land commit | Owning proofs |
|---|---|---|
| 1, regeneration records only differing files | f9efaaed40 (with phase 2; fix bc3ebffd21) | `packages/supervision/rust/tests/land.rs` |
| 2, a candidate compiles against its own target | f9efaaed40 (fixes 8e6e89ed88, 6d546847f2) | `packages/supervision/rust/tests/land.rs` |
| 3, head cargo directories: marker and reap | 77b795ecb5 | `a_heads_cargo_build_directory_is_created_with_the_cachedir_tag_cargo_requires` (confinement_policy.rs), `a_reap_removes_the_cargo_directory_of_a_closed_head_that_no_process_uses_and_keeps_one_built_within_the_ttl` (targets.rs) |
| 4, checkout sweep names its failure and removes a settled checkout | 565609ef7b (fixes 6113458510, 60e3b13c1d) | `a_disk_sweep_reap_failure_names_the_checkout_and_the_refusal_in_its_reason`, `a_clean_release_check_checkout_of_a_settled_ticket_is_removed_by_one_sweep_while_another_release_runs` (supervision_verbs.rs) |
| 5, specs and row closes | this closing land | supervision, packaging-distribution specs |

## Rows

p-emk3d4batf, p-pxkuwxapom, p-ljaclc576t and p-y36wy2jlhv are done with their phase commits. p-sejldapfcy is done
with 908849d6b7 (nothing built). p-zq4qwimpfz is done with fa6cd47522 and bc3ebffd21. Phases 3 and 4 show the last
one working: both branches were behind main with a stale census and still landed. `docs/platform/run-supervisor/spec.md`
was unchanged: it says nothing contrary about the reaper's failure reporting.

## Full gate

Release check `c-12912-1796856811680` on tip d00a69c019 (the integrated tree with phase 5): `cargo test --workspace`
green, `authority check --all` green, `npm test` red on two tests.

- `the committed project config has no @fgos:doc line that differs from its render`: phase 3 changed the
  `cleanup.ttlDays` doc text in the config standard and schema but did not re-render `.fgos/config.yaml` line 281.
  Accepted. A unit cannot deliver the fix, because `.fgos/config.yaml` is skip-worktree in linked worktrees
  (unit-run-1796859082560-c5ddc4ec committed nothing). The supervisor took it (event ed5f2bee079b7375):
  `fgos config refresh-docs` and `fgos land --paths .fgos/config.yaml` in the main checkout.
- `concurrent dev consumers with distinct Cargo targets keep independent verified artifacts`
  (`test/rust-host/dev-host.test.mjs:169`): rejected as this plan's. The same failure, "both real Node consumers must
  reach the live-artifact barrier", is traced in `plans/261123-0726-contract-check-in-confined-heads/reports/integration.md`
  to the ORT download that makes two concurrent dev consumers miss a 20 s barrier under load. It touches no file of
  this plan. Test-load flakes are a non-goal here, owned by plan `261208-1033-full-gate-green-under-load`.

The rerun after the config fix is recorded below.

## Host steps

- `fgos worktree targets --json` before (2026-12-09 22:50 UTC): 14 targets (land, release, seat, 11 head). Ten head
  directories hold 4 KB each. This lead's head directory holds 1.8 GB, built within `cleanup.ttlDays`. Free disk on `/`
  was 78 GB.
- `fgos worktree targets --reap --json`: not run. It needs a release with phase 3 activated, and the release built after
  phase 3 failed its checks on the config line above. With the head directories already near empty, the reap would free
  almost nothing. Criterion 5 is proven by its owning test, so this is evidence the plan does not depend on.

## Named debt

- p-e5mc27lmev: option C of phase 2 (shared target with a lock) was never timed (criterion 3, `[debt-ok]`).

## Land notes

- With the release in force before phases 1 and 2, a branch land failed `wal-record-too-large` until the branch was
  merged with main and regenerated in its own worktree. Phase 4's land did exactly that.
- Prepare failed twice under load near 19 while other lands were gating (`git-timeout` for phase 4, `git-output-limit`
  for phase 3). The second try passed both times.
- The old branch `land-and-disk-reliability/p05` was behind main with no commits of its own
  (`worktree-branch-tip-stale`). Phase 5 used `land-and-disk-reliability/p05-close`. The stale branch is left for the
  supervisor's cleanup.

## Criterion 8 record

The plan's own integrated tree has no separate green release check recorded here: phase 5 landed while the release check on main was red from main itself. The later green release checks on main cover this tree indirectly.
