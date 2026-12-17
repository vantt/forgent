# Closing report: coding pack and authority (branch stage)

Branch `plan/coding-pack-impl`, rebased on `origin/main` `aa5dcdf706` (branch point of the work: `e0263f1aaf`).
Plan status stays `draft`; land, release check, rollout and the AC3-live line belong to the landing session
(host steps below).

## Commits

| Phase | Commit subject |
|---|---|
| re-plan | docs(plan): re-plan coding pack and authority against main after harden, Plan 1 and search space |
| 1 | refactor(host-runtime): envelope, call reader and pack manifest reader in the low tier; event-store owns the clone door |
| 3 | feat(session-host): the head permission table takes a domain pack's rows |
| 4 | feat(distribution): a release names its domain pack binaries; the host-binary doctor row covers them |
| 5 | refactor(context-engine): a rule unit's owner is core or a components/ or domains/ directory |
| 7 | refactor(work-item,supervision): a row's area is a free label; the core no longer reads the component model for it |
| 2, 6, 8 | feat(coding): the component authority becomes the coding pack, run as `fgos coding authority` (one compile unit) |
| 9 | docs(coding): the model, config, doctrine and specs name the coding pack's authority verb |
| 10 | test(coding): integration fixes, census, the release-tree pack case and this closing report |

## Acceptance evidence

- AC1: `cargo tree -p fgos -e normal,build,dev` names neither `fgos-component-authority` nor `fgos-coding`;
  `packages/component-authority/` holds only `contracts/` and `model/`; workspace member `domains/coding/rust`.
- AC2: after a full build, `touch domains/coding/rust/src/lib.rs` then `cargo build -p fgos -p fgos-coding -v` runs no
  `--crate-name fgos` (0 lines); `fgos` stays Fresh.
- AC3: owning e2e case `test/rust-host/release-tree.test.mjs` ("the staged release runs the coding pack it ships"):
  the staged host runs `coding authority model --json` and `coding authority check --diff HEAD --json`
  (`authority: active`). Wiring proofs: `apps/fgos/tests/pack_route.rs` (exec argv, `--dir`, host and state root;
  refusals `pack-not-shipped`, unknown verb, sub-verb, flag, empty `--dir`).
- AC4: the AC4 grep prints one line, the decision-history paragraph of `docs/platform/component-authority/spec.md`.
  `fgos authority` is an unknown verb (route removed).
- AC5: help: `help.rs` unit test `help_for_a_pack_verb_renders_the_pack_entry_with_the_manifest_renderer` and
  `test/rust-host/help-routes.test.mjs` pack case; permissions: `packages/session-host/rust/tests/permissions_packs.rs`.
  Not proven through a process: `fgos can-i` outside a head is refused by admission (`can-i.decide` is not in the
  catalog), the open row p-24hbfnvlnd; the planned `can_i` process case was dropped for that reason.
- AC6: `apps/fgos/tests/backlog_add.rs` `a_row_with_any_area_label_is_recorded`; `portfolio_check.rs`
  `an_open_rows_area_is_a_free_label_the_check_never_refuses`; `packages/supervision/rust/tests/fast_lane.rs`
  (`row-area-missing` for a blank area). Owner from directory: `owners.rs` unit test over the real tree.
- AC7: distribution crate tests (pack files in `files[]`, digest checked by release verification) and the
  `rust-host-binary-present` row (phase 4).
- AC8: `fgos coding authority check --diff e0263f1aaf` is ok, 0 new violations, 0 problems; `check --all` has the
  20 violations and 3 problems of the branch point (none in `domains/coding`). `test-tooling` is not placed (debt
  below).
- AC9: see Tests. `fgos release check --worktree` is a host step.
- AC10: `event_store_clone.rs` and the presenter's envelope code are gone (phase 1); no twin path in the AC grep.
- AC11: `cargo test -p fgos --bin fgos -- routing:: help::` green (in the full host run).

## Tests

- `cargo fmt --all -- --check`: clean. `cargo clippy --locked --workspace --all-targets -- -D warnings`: clean.
- `cargo test --locked --workspace --no-fail-fast`: 6266 passed, 0 failed, 16 ignored.
- `npm test`: first run 1590 of 1598 passed with 6 real failures, all fixed in phase 10 (the `coding` manifest entry
  lacked `deprecated: null`; the doctor how-to table was stale; two door rows (`fn overlaps` in the permission table,
  renamed `prefixes_meet`; the pack lane's payload read, allowed on the packaging door); three fixtures that copy a
  checkout without `domains/` or stage no pack binary). Second run: 1593 passed, 3 failed, 2 skipped; the three
  (`native-addon.test.mjs` write error, `fgctl-stage.test.mjs` EDQUOT -122, `harness.test.mjs` git-spawn-failed under
  load) pass alone: 41 of 41.
- Dev host (`npm run fgos:dev`): `coding authority check --diff origin/main` ok, 0 new; `--help coding` lists the
  pack verbs with `(pack coding 0.1.0)`; `doctor` row `rust-host-binary-present` passes.
- `fgos coding authority render --check`: in sync. `node scripts/doc-health.mjs`: 0 findings.
- Mutation census: 0 undeclared sites after declaring the three configured binaries (pack exec, pack capture, the
  pack's host approvals).

## Deviations from the plan

- Pack model: the authority adapters are a subcomponent `component-authority-adapters` (infra) instead of path
  exceptions, and the authority module root and `verb.rs` belong to `coding-pack` (entry): new exceptions need a
  backlog row each (`exception-no-row`), and these are permanent ring placements, not debt.
- The pack does not depend on `fgos-distribution`: the machine model folder resolver moved down to
  `fgos_holder_lock::state_root::model_root` (beside `release_root`), every caller moved, the old function deleted.
- Route shape: the `coding` route carries `pack: coding` (no `route_kind`, which harden removed); the Node registry
  files of phase 8 no longer exist.
- The host context-engine test now uses `rule-when-value-invalid`: once an owner is a directory, a unit always sits in
  its owner's directory, so the host's tree can no longer raise `rule-owner-unknown` (the crate's vectors still
  own it).
- The old real-host approval cases of `apps/fgos/tests/authority.rs` are replaced by a host stub module
  (`domains/coding/rust/tests/authority_verb.rs`, `project_without_a_model`) and an activated-host case.

## Named debt

- `test-tooling` component (AC8, `scripts/run-tests.mjs`, `test-affected.mjs`, `scripts/lib/test-*.mjs`): not added.
  `scripts/` is not a coverage root, so a `live` component there fails `status-without-code`; covering `scripts/`
  adds 74 unowned files. Needs a decision: cover `scripts/` and place every script, or let a component be live
  through uncovered paths.
- `fgos can-i` process proof of a pack row (AC5) waits on p-24hbfnvlnd.
- Two tracked-path paging loops remain (the pack's `Checkout::tracked` and `outside_text.rs` in the host).

## Host steps for the landing session

1. Closing gate: `fgos release check --worktree <worktree of plan/coding-pack-impl>`. Expected new red: only the
   `release.checks` entry `fgos coding authority check --all --record` (the activated host predates the route; Q4).
2. Land: `fgos land plan/coding-pack-impl`.
3. Roll out by hand, not `fgos release run` (its checks run the renamed entry on the old host):
   `cargo build --release --workspace`, `node scripts/build-rust-distribution.mjs --out <dir>`,
   `fgctl upgrade --from <dir>`; then through the installed shim `fgos coding authority check --diff origin/main`,
   `fgos doctor` (row `rust-host-binary-present`), `fgos release check` on main (AC3-live). Rollback: `fgctl repair`
   to the previous release and `git revert` of the land commit.
4. In-flight branches: `fgos supervisor raise --kind coordination-help --ref plan:261215-1236-coding-pack-and-authority --reason "rebase onto main: fgos authority is now fgos coding authority"`.
5. AC3-live (live-proof, owner: the plan's lead): record the first green `fgos coding authority check --diff origin/main`
   and the first confined seat's `verify.regenerate` run on the activated release.

## Side effects outside the worktree

Dev-host and plain `fgos` runs from this worktree appended fault records to the main checkout's ignored
`.fgos/logs/invocation-faults.jsonl` (unknown-verb and bad-flag probes); nothing tracked changed.
