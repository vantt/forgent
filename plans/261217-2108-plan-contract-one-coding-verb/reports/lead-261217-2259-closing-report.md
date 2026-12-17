# Closing report: the plan contract check as one coding-pack verb

Plan `261217-2108-plan-contract-one-coding-verb`, row `p-swtkbr2abm` (kept open: `keepOpen`). Branch `plan/pc-int`,
worktree `forgent-worktrees/pc-int`, on `origin/main` `3df2897953`. Status stays `draft` (owner's instruction while
coding); land and push are the owner's.

| phase | commit | what |
|---|---|---|
| 1 | `fc90bfa459` | `fgos coding plan check` in `domains/coding/rust/src/plan/` |
| 2 | `1b4e2afb1f` | `backlog set ... --status ready` and the fast-lane widen ask the pack; `fast_lane_not_small` deleted |
| 3 | `9fdc6bbded` | the land door reads the generated-files key from the pack manifest (`generatedFiles`) |
| 4 | `2af536eb15` | integration: docs, model, changelog, loose ends |

## Acceptance criteria

1. [core] **met.** `cargo test -p fgos-coding` (the `all` target holds `plan_check`): 149 passed, 0 failed
   (`plan_check.rs` has 39 tests); lib 99 passed.
2. [core] **met.** `node reports/plan-check-parity.mjs <debug fgos-coding>` at the phase-4 tree: 294 plans compared,
   0 differ; `--all` exits 1 in both (legacy plans). Recorded in `reports/plan-check-parity.txt`. No difference to list.
3. [core] **met.** `diff_with_no_plan_file_in_the_change_exits_zero_and_starts_no_child_process`
   (`domains/coding/rust/tests/plan_check.rs`), green in the run of criterion 1.
4. [core] **met.** `cargo test -p fgos --test all pack_release`: 3 passed (refused `plan-contract-failed` naming five
   errors, no event; phase address unchecked; `planCheck: "not-shipped"`). Whole `--test all`: 286 passed.
5. [core] **met.** `git grep -n fast_lane_not_small -- '*.rs'` prints nothing.
   `cargo test -p fgos --test supervision_verbs supervisor_widen_on_a_fast_plan`: 1 passed; the whole target 51 passed.
6. [core] **met.** `git grep -n 'verify\.regenerate\.files' -- apps/fgos/src` prints nothing.
   `a_generated_file_both_sides_changed_lands_by_the_key_the_pack_manifest_names_and_starts_no_pack` in
   `pack_release.rs` (green above): the land delivers with the key named, the stub pack's argv file is never written,
   and with a manifest that names no key the same land is refused `land-base-overlap`.
7. [core] **met by `fgos coding verify`; `fgos release check` not runnable here** (see Closing gate).
8. [core][live-proof: secretary] **follow-up**, see below.

## Other checks (phase 4)

- `cargo test`: fgos-coding 99 + 149; fgos-supervision 16 + 125 + 5 + 47 + 76 + 44; fgos-host-runtime 48 + 58;
  fgos bins 750 passed, 1 ignored; fgos `--test all` 286, `supervision_verbs` 51, `backlog_checkpoint` 85,
  `backlog_door` 29 (`backlog_door_schema` and `pack_route` are modules of `all`). 0 failed after the fix below.
- `cargo fmt --all --check` clean; `cargo clippy -p fgos -p fgos-coding -p fgos-host-runtime -p fgos-supervision
  --all-targets -- -D warnings` clean.
- `npm run build:skills`: no file changed.
- `node scripts/git-one-door-scan.mjs --root . --write-census`: 0 undeclared sites; census rewritten.
- `fgos coding authority check --diff origin/main`: ok, 0 new, 5 old (report only).
- `node scripts/check-decision-citation-drift.mjs`: no new findings (76 baselined).
- `node scripts/plan-contract-check.mjs --plan` on this plan: ok; the verb agrees (parity above).
- Timing (debug build, warm): `coding plan check <ready plan> --as ready` 0.23 / 0.24 / 0.23 / 0.23 s (first run
  0.23 s); `--diff HEAD` with no plan file changed 0.51 (cold) / 0.30 / 0.27 / 0.29 s. Far under the 10 s bar; no slow
  read to fix.

## Closing gate

- `fgos coding verify --base origin/main` on commit `2af536eb15` (tree `531931538073`): green, evidence recorded.
  authority 0.9 s, fmt 4.3 s, citations 0.6 s, tests 683 s (`fgos coding test run --base 3df2897953`: node 948
  tests, 947 pass, 0 fail, 113 files run, 24 heavy deferred to the full run; Rust whole workspace 6374 passed,
  0 failed, 16 ignored).
- The first verify run was red on four tests that all pass alone (load flakes, recorded as friction
  `test-flake-under-load`): Rust `mailbox_body::tests::a_body_is_read_from_the_senders_mirror_...`
  (`git-driver-io`), node `e2e-consumer-noncoding.test.mjs` x2 (`git-addon-unavailable: digest mismatch`) and
  `execution-outcome-exit-codes.test.mjs` "workflow status on a failed run always exits 0". The rerun was green.
- `fgos release check --worktree <path>` refuses outside a head session (it needs `FGOS_HEAD_REQUEST_SOCKET`); this
  work ran in a plain session, so the closing gate is left to whoever lands (a lead). The verify above covers the same
  affected tests against the branch point; the closing report adds this commit (a plan-directory file only).

## Deviations

- **Out-of-cell files, now recorded.** Phase 2 edited `apps/fgos/src/main.rs` (installs the coding-pack asker) and
  `apps/fgos/tests/backlog_door_schema.rs`; phases 1 and 2 both re-pinned `scripts/lib/git-one-door-declarations.v1.json`
  and `packages/git/contracts/mutation-census.v1.json` (wave 1, resolved at integration); phase 3 edited
  `apps/fgos/src/pack_exec.rs` (the shared walk below); phase 4 edited `apps/fgos/src/help.rs`,
  `apps/fgos/src/wiring/{backlog_checkpoint,supervision}.rs`, `apps/fgos/tests/supervision_verbs.rs` and
  `domains/coding/rust/src/{cli,main}.rs`. All are in the frontmatter footprint now. The two shared wave-1 files are in
  phase 4's cell, because listing them in both wave-1 cells makes the referee refuse the plan
  (`exclusion-in-one-layer`); that collision did happen and was merged by hand.
- **Phase 3, one walk.** The land door's read of the shipped packs uses `pack_exec::shipped_all`, which
  `load_pack_rows` now uses too (no second enumeration). An invalid pack manifest refuses the land with the pack's
  own code (`pack-manifest-invalid`, `pack-manifest-missing`).
- **Widen not-shipped (plan Risks).** Phase 2 left it out; done in phase 4: `widen_refusal` returns the pack's
  verdict, and the widen door's answer carries `planCheck: "not-shipped"` for a fast plan no pack checked. The
  checkpoint keeps only the refusal (it has no per-plan answer to carry it).
- **Phase 1 miss.** `help.rs`'s test still listed the pack's verbs as `authority, test, verify`; fixed to include `plan`.
- **Stdin reader.** The pack had two 1 MiB stdin readers (`main.rs` for `authority check --plan`, `cli.rs` for the plan
  check). Now one, `cli::read_stdin_bounded`, in the pack crate; no layering question arises (same crate). The host's
  own reader (`apps/fgos/src/main.rs`) is the host's and is not reachable from the pack (T7 may not link the host).
  The authority reader now reports a read error instead of ignoring it.
- **Step 5 (rebase).** `origin/main` had not moved past `3df2897953`; nothing to rebase. `verify.regenerate.run` was
  covered by `npm run build:skills` and `cargo fmt` (no change).

## Follow-ups

- **Live proof (criterion 8), owner: secretary.** On the activated release that carries this plan, set a broken scratch
  plan `ready` with `fgos backlog set plan:<dir> --status ready` and see it refused `plan-contract-failed`. The
  secretary is asked to open the backlog row.
- **Next plan.** `261217-2109-plan-contract-node-check-retired` (blocked by this one): after a release, move
  `verify.checks`, the skills and the hook to the verb and delete `scripts/plan-contract-check.mjs`.
- **Idea for the owner (unchanged from the plan).** A hand-written `status: ready` that lands is still reverse-loaded by
  `fgos backlog checkpoint` without the check.
