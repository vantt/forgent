# Phase 2 closing: package tests install executables through one door

Branch `plan/lp2`, rebased on `origin/main` `58d7d7064a` (after phase 1 landed). Plan and phase status untouched (draft).

## What changed

- **Sites.** `rg 'from_mode\(0o7..\)|mode\(0o7..\)'` over `packages/`, `domains/coding/rust/` and
  `apps/fgos-gateway/` (without `packages/process/rust`, the door) found 198 lines in 94 files. 47 of them write a
  file a test then runs (a fake or logging `git`, a hook, a host stub, a wrapper). All 47, in 22 files, now go through
  `fgos_process::test_support::install_script`; every assertion is kept.
  `packages/run-supervisor/rust/tests/controller_launch.rs` (record #2) is among them.
- **Not sites, left as they are:** directories (`0o700` state roots and the like); files given a mode only so a test
  can read or commit that mode and never run (`safe_restore.rs` `b`, `worktree.rs` `executable`, `head_request.rs`
  `dir/a/run.sh`, `release_rows.rs`, `bin_cache.rs`, `timer.rs`, `herdr-fgos-common` `fgos.rs`, `activation.rs`,
  `external_provider_manifest_and_registry.rs`, `config` `detect_path.rs`); production writers
  (`holder-lock` `borrow_vectors::write_hook`, `run-supervisor` `supervise/terminal.rs`, `distribution` `shim.rs`,
  whose tests keep `retry_on_busy` because production code wrote the file). `apps/fgos-gateway` has no
  write-then-run site (its only match is a token directory).
- **Dependencies.** The coding domain, event-store, holder-lock, identity and land crates take
  `fgos-process` with feature `test-support` under `[dev-dependencies]`. `Cargo.lock` gains two edges
  (event-store, land). No crate was refused, so there is no `reports/phase-02-left.md`.
- **Retry removed.** `distribution` `agent_config` tests used `RetryOnBusy` only for scripts they wrote themselves;
  they now use the plain `BoundedRunner`. `agent_hooks`' `RetryOnBusy` stays for the pin script production writes.
- **Census.** `packages/git/contracts/mutation-census.v1.json` regenerated after the rebase (digests only). It also
  re-digests 28 event-store files that the macOS event-store land (`2147ce3cf6`) changed without regenerating it.

## Commits

- `07266be846` test(packages): install every executed test script through fgos-process (p-egzfva5zkx)
- `9ed6de2209` chore(git): regenerate the mutation census for the moved test sources (p-egzfva5zkx)
- this report and `phase-02-stress.md`

## Gates

| Gate | Exit | Note |
|---|---|---|
| `cargo fmt --all --check` | 0 | after the rebase |
| `cargo clippy -p <9 touched crates> --all-targets -- -D warnings` | 0 | after the rebase |
| `fgos coding authority check --diff b5362f0939`, again `--diff origin/main` after the rebase | 0 | 0 violations, 0 new |
| touched tests, once, after each rebase | 0 | 18 groups, all green; full `head_request` binary 123/123 |
| stress: 20 runs per touched group beside `cargo test --workspace --exclude fgos` | 1 red in 360 runs | load (git-timeout), `phase-02-stress.md` |
| `cargo test --workspace --exclude fgos -- --skip ten_thousand` (before the rebase, under load 15 to 320) | 101 | 5128 passed, 10 failed; classified below |
| `node scripts/git-one-door-scan.mjs --root . --write-census` | 0 | 0 undeclared sites |
| census tests (`git-mutation-census`, `e3-census`, `census-drift`) | 0 | 15/15 |
| `fgos coding plan check plans/261218-1525-land-gate-failure-causes` | 0 | ok |
| `fgos coding test run --base origin/main --only node` | 1 | 107 files run (24 heavy deferred), 857 of 862 pass; 4 red (3 tests, 1 file that stopped early), red again on the door's rerun; classified below |

## Reds classified

Every Rust red below passed when run alone, except the human-gate pair, which is the worktree's own setup.

- **Load (pass alone):** event-store `kill_append::eight_real_processes...` and `reader_seal_stress::seeded_interleavings_smoke`
  (`EventStoreLockTimeout`); engine `run_loop::a_batch_throws_the_failure_that_came_first_in_time...` (time
  order under load); git `refs_remote::queued_worktree_add_child` (`Timeout { waited_ms: 5000 }`),
  `refs_remote::worktree_add_queued_on_admin_cannot_attach_after_delete`,
  `land_crash_matrix::sigkill_at_every_acknowledged...` (its child failed `git-floor-probe-failed: git-timeout`);
  workflow `case_state::reading_the_advance_status_never_makes_an_advance_see_the_lock_held` (loops overlapped).
  None is a file these tests write and run; none is in a file this phase changed except `unit_run.rs`, whose
  failing test is not one of the touched ones.
- **Worktree setup (fails alone, not this change):** human-gate `facts::every_class_pattern_in_use...` and
  `risk::every_former_module_rules_path...` read `.fgos/config.yaml` at the checkout root; the provisioned worktree
  has every `.fgos/` path skip-worktree and absent, so they see no classes. No file they read is in this change.
- **Node reds, not this change:** `committed-config-render` and `verify-regenerate-formats-rust` read
  `.fgos/config.yaml` (absent in this worktree, `ENOENT` / `config.verify` undefined). The two
  `instruction-projections` tests find the `AGENTS.md` managed block stale against a fresh render; this change touches
  no `AGENTS.md`, `CLAUDE.md`, `core/`, `.fgos/`, `scripts/` or `test/` file (`git diff --stat origin/main` on those
  paths is empty), so the red is the trunk's or the worktree's, not the change's.
- **Stress red:** see `phase-02-stress.md` (git-timeout, not text file busy).

## Follow-ups

- Production writers that a test runs right after (`borrow_vectors::write_hook`, `supervise/terminal.rs`'s
  launcher script) keep the ETXTBSY window for any test that calls them; `retry_on_busy` covers only the call
  sites that use it. Not in this phase's scope (test sites); worth a note in the closing report.
- The git-timeout red under load (floor probe and `refs_remote` waits) belongs to plan
  `261218-1529-land-git-timeout-traced-and-named`.
