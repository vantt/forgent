# Closing report: tier 1 (identity, config, holder-lock one door)

Plan: `plans/261202-1059-tier-1-identity-config-holder-lock-one-door`. Written 2026-12-03 by the phase 9 closing unit.

## Outcome

Phases 1-8 are landed on main and the full release gate is green on the merged tree. The config and identity crate roots no longer
call the Git crate in code, the three held Node files hand their rule to Rust, there is one home rule, one edit distance, one shim
path and one confinement fact read from the OS, and reads never write. Nine of ten criteria are met; two of them are met only in part.

- Criterion 4 (`debt-ok`) is partly met: the Windows lock-status tests pass on CI, but the identity directory test is not proven on Windows.
- Criterion 9 is partly met: the three crate-root `T2-workspace` exceptions stay, because the stack checker reads the optional `fgos-git`
  Cargo dependency as an edge from `lib.rs`. This waits on owner question `q-o3phawkaug`. Default A applies at this close.

Of the 19 source rows, 14 are set `done` and 5 stay open with a named reason.

The gate, as the lead verified it (not re-run here): `fgos release check --worktree <this worktree>` on tip `bbb8f9319a` is green,
`npm test` exit 0 and `cargo test --workspace` exit 0. The bwrap proof `packages/identity/rust/tests/confined_from_os.rs` ran and passed
in that gate, with no skip.

CI on main was already red before this plan: CI run 46939585676 shows clippy on `fgos-git` (redundant closure), the `herdr-dashboard` cargo
test, the Windows addon jobs and a shard. This plan added two failures, and both are fixed on this branch: the facade blank-home test, and
the `process-containment.yml` step that lacked `pkm-build-env`. A runner-lock test failure on `cc37ae81bb` did not repeat on `0bb6d97a88`
(load flake). Phase 3 had made `.github/workflows/release-assets-check.yml` invalid YAML, so that workflow ran zero jobs from `c5a08f33c3`
to `cd88008fe4`, where the fix landed.

Lands on main: phase 1 `f634af16a8`, phase 2 `78bf137ff4`, phase 3 `c5a08f33c3`, phase 4 `da922d81a6`, phase 5 `423e133532`,
phase 6 `e074c87c91`, phase 7 `cc37ae81bb`, phase 8 `0bb6d97a88`, workflow YAML fix `cd88008fe4`.

## Criteria 1-10

Commands marked "now" were run in this worktree for this report.

| # | Mark | Verdict | Evidence |
|---|---|---|---|
| 1 | core | met | now: `grep -n fgos_git packages/config/rust/src/lib.rs` returns nothing. now: `rg -n 'fn (distance\|edit_distance)\b' --glob '*.rs' packages apps` returns one function, `packages/host-runtime/rust/src/cli_args.rs:13 pub fn edit_distance`. The plan names the facade as only `nativeDoor().config` calls; the lead verified that and the phase 1 report records it, and I did not re-read `src/config/facade.mjs` here. Config, host-runtime, distribution and observe tests and the msvc `--tests` check are covered by the green gate (the lead's fact; not re-run). |
| 2 | core | met | now: `grep -n fgos_git packages/identity/rust/src/lib.rs` returns nothing. now: `ci.yml:423-424` runs `cargo check --locked -p fgos-identity --no-default-features --tests` and the same with `--features directory`. The owning proof of "an identity read writes nothing" is the CLI test `identity_register_publishes_and_resolve_answers_a_session_of_another_machine` in `apps/fgos/tests/cli_tests.rs`. It compares the cache bytes before and after a read. The lower-layer crate test was deleted because the CLI test owns the behaviour (phase 2 report). The plan's wording named a test in `packages/identity/rust/tests/`; the proof sits one layer up. |
| 3 | core | met | now: `rg -n 'HOME\|USERPROFILE' packages/config/rust/src/machine.rs packages/holder-lock/rust/src/state_root.rs` shows the home rule only in `state_root.rs` (`home_from`, lines 47-58: `HOME` then `USERPROFILE`, blank counts as unset). `machine.rs:101-102` `home_dir` calls `fgos_holder_lock::state_root::home_from`; its `HOME_VAR` is only the name a message prints. `changelog.d/261202-1059-one-home-rule.md` exists. `BorrowStdio::Files`, the bounded scan and the msvc check are covered by the green gate (the lead's fact). |
| 4 | debt-ok | partly met | Met: run https://github.com/vantt/forgent/actions/runs/47007674632, job https://github.com/vantt/forgent/actions/runs/47007674632/job/143917068755 (`windows git custody`, windows-latest): step 'holder-lock unit tests (the whole lib ...)' succeeded. It runs `fgos-holder-lock --lib`, including the five lock-status tests. Not proven: the identity directory test on Windows, because `focused tests (windows-latest)` fails at 'Build workspace (release)', as it did before this plan (run 46939585808). Named debt with that link. |
| 5 | core | met | now: `rg -n spawnWithLocks src test` returns nothing. `node --test test/holder-lock/` and `cargo test -p fgos-holder-lock` are covered by the green gate (the lead's fact). |
| 6 | core | met | now: `rg -n '"installation"' packages/herdr-fgos-common` returns nothing. now: `fgos.rs:379-380` uses `fgos_host_runtime::activation::workspace_shim_path` and `installation_root`; `shim.rs:14,19` takes `PROJECT_SHIM_RELATIVE` and the shim path from `fgos_host_runtime::activation`. now: `convention.golden.v1.json:286` is the golden case "discussion with an empty slug names --slug", with `expectedError` "invalid-slug: --slug is empty after normalization ...". `changelog.d/261202-1059-convention-slug-refusal.md` exists. |
| 7 | core | met | The owning proof is `packages/identity/rust/tests/confined_from_os.rs` (real bwrap worker with the marker unset, classed confined). It ran and passed with no skip in the lead's gate. The phase 7 worker's own sandbox skipped it by name (nested namespace), so the gate run is the evidence. `session.rs` takes the identity fact first (phase 7 report: `Some(true)` is confined, otherwise the marker decides). `changelog.d/261202-1059-confined-from-the-os.md` exists. The marker stays only as a named fallback where no OS fact exists. |
| 8 | core | met | now: `grep -h '^retiredBy' packages/component-authority/model/doors/*.yaml` filtered for lines whose value does not start with a `p-` id, a phase label (`S7`, `S6b`) or `<plan>#T<n>` returns no line. The `NAMED_DOOR_DEBT` guard and the secrets spec "Implementation" line (names `fgos-secrets` and its consumer `packages/execution/engine/Cargo.toml`, `docs/platform/secrets/spec.md:8`) are covered by the green gate and my read of that line. I did not check by hand that no `retiredBy` points at a closed plan; the guard and the phase 6 report own that. |
| 9 | core | partly met | now: `grep -n 'T2-workspace' packages/component-authority/model/components.yaml` still shows the exceptions on `packages/config/rust/src/lib.rs` (line 196-197), `packages/identity/rust/src/lib.rs` (377-378) and `packages/herdr-fgos-common/rust/src/lib.rs` (1569-1570). The held-file exceptions for `facade.mjs`, `directory-store.mjs` and `hot-guard.mjs` are gone: the only `facade.mjs` mentions are an `owns` entry and a status `reason`. The `herdr-transport` row's `spec` is `docs/platform/herdr-web-dashboard/spec.md`, which exists. The exceptions stay because the stack checker reads the optional Cargo dependency edge (config feature `host-provider`, identity feature `directory`) from `lib.rs`; the roots hold no `fgos_git` use. See Debt and `q-o3phawkaug`. |
| 10 | core | met | 14 rows `done` with their commits, 5 open with reasons (table below). Gate green: see Outcome. |

## The 19 rows

| Row | Disposition | Reason |
|---|---|---|
| p-xtawpgzvjy | done | phase 1, `f634af16a8` |
| p-koivzbpenm | done | phase 1, `f634af16a8` |
| p-rckt2abpqe | done | phase 2, `78bf137ff4` |
| p-dygylbfj5r | done | phase 2, `78bf137ff4` |
| p-hcwmgb6gkg | done | phase 3, `c5a08f33c3` |
| p-2uvsezinns | done | phase 3, `c5a08f33c3` |
| p-n22bigucgp | done | phase 3, `c5a08f33c3` |
| p-vp347fcigr | done | the five lock-status tests passed on windows-latest (job link in criterion 4) |
| p-mlfz6seyx3 | done | phase 4, `da922d81a6` |
| p-gh4e2vqm64 | done | phase 4, `da922d81a6` |
| p-rypvkc3kai | done | phase 5, `423e133532` |
| p-5myxgsdesh | done | phase 5, `423e133532` |
| p-gikx34d7bh | done | phase 6, `e074c87c91`; owner of the installation-shim row named in `423e133532` |
| p-5qpb7pas5b | done | phase 6, `e074c87c91` |
| p-fzuhplcgan | open | code split done; crate-root T2 exception remains for the optional `fgos-git` Cargo edge; `q-o3phawkaug` |
| p-4vrkzdsrop | open | same |
| p-5tpnkvzorq | open | same |
| p-2bs36vzzlc | open | fixed in phases 2 and 3; the directory test is not yet proven on Windows because `focused tests (windows-latest)` fails at its release build |
| p-fimvrao5qk | open | Rust and the Node facade decide confinement from the OS fact since phase 7 (`cc37ae81bb`); still open for `src/session-host/head-request.mjs:36` and `bin/fgos.mjs:3284`, which read `FGOS_CONFINED` directly |

## Debt

1. **Criterion 4, identity directory test on Windows.** Not proven. `focused tests (windows-latest)` fails at 'Build workspace (release)',
   as it did before this plan (run 46939585808). Link for the proven half: job 143917068755 above. Row: p-2bs36vzzlc stays open.
2. **Crate-root exceptions** on config, identity and herdr-transport (criterion 9), pending `q-o3phawkaug`. Default A applies: keep them with
   corrected reasons and track the split (p-fzuhplcgan, p-4vrkzdsrop, p-5tpnkvzorq stay open).
3. **Node readers of `FGOS_CONFINED`:** `src/session-host/head-request.mjs:36` and `bin/fgos.mjs:3284`. A new row for them was refused as a
   near duplicate of p-fimvrao5qk, so that row carries them.
4. **Node doctor path** still judges the identity directory from the cache (`packages/git/node-addon/src/session_identity.rs`
   `judge_directory`) while the Rust doctor folds fresh.
5. **Rows opened during the run, outside the footprint:** p-bf524ylx3o (`src/git` copies of the hot-lock exec rule), p-23svpbx35t
   (`holder-lock-cross-platform` workflow lacks `pkm-build-env`), p-uph42aohh5 (two `apps/fgos` readers bypass the home rule),
   p-eizmugbkd7 (holder-lock status test fails inside an fgOS session), p-rjuyelsins (two mailbox modules repeat the shared-view fold).
6. **Worktrees handed to the supervisor:** the superseded branch `261202-1059-tier-1-identity-config-holder-lock-one-door/p08` (its one
   commit, a docs render, was redone on p08b and landed) and the release-check checkout
   `/home/vantt/projects/forgent-worktrees/release-check-chk-c-97386-1796259376099` (its removal failed). Nothing was deleted here.
7. **Executor note.** Gemini accounts were quarantined and deepseek's streamed output hit the 10 MiB `maxOutputBytes` in about 12 minutes on
   every unit, so every unit ran on claude by soft preference. Raised to the supervisor as event `77b64b47f503fb8f`.

## Decisions taken inside the frame

- The confinement fact only raises the class. An fgOS gate that is pid 1 of a non-initial PID namespace is confined; otherwise the
  `FGOS_CONFINED` marker decides. So containers are not misclassed, and the secretary head (host PID namespace, peer-sessions grant)
  stays confined by its marker.
- CLI tests that need the unconfined class skip by name only when the test process itself runs under the fgOS gate.
- Addon contract versions are now `sessionIdentity` 4, `config` 6 (source, sessionClass) and `holderLock` 4.
- Gate fixes on this branch (tip `bbb8f9319a`): the confinement proof parses its probe; the facade blank-home test removes `USERPROFILE`
  that `scripts/run-tests.mjs` sets; `process-containment.yml` gets `pkm-build-env`.

## For the secretary

Open backlog rows for the two items that have none:

- **D-T1-5**: the identity two-machine proof (a live proof that a session of another machine resolves).
- **D-T1-6**: `config-format-legacy-json` becomes a failure once every machine is converted (the config spec gates the switch on that).

## Additions for the owner (RUL104 (better, not bigger))

These are new checks, a new rule and a new approval source. None was built. Each needs an owner pick. Reasons and benefits are from the row files.

| Row | Reason (the real problem) | Benefit |
|---|---|---|
| p-umgnowaomw | A component row carries a status (live, designed, planned, retired); nothing compares it with the code, so a row can say `live` with no code, or `planned` with code. | `fgos authority declare`/`check` refuses a status that contradicts the code; wrong rows are corrected. |
| p-jue66ckosx | The door ledger and the contract ledger are written by hand; a door or consumer can be declared with no code edge behind it and nothing reports it. | A check fails on a declared door or consumer with no real import, crate dependency or contract reference; present mismatches are fixed. |
| p-gyn72duyeg | The model has both subcomponents and path exceptions and no rule for which to use, so two similar cases get modelled differently. | One rule in the component-authority spec, applied at the declare door. |
| p-43k6sgxn66 | `authority declare --approved-by` accepts only an answered question id, so a decision already settled in a discussion (a D-ID) made `q-5sog3pzmqn` re-ask the owner for two settled decisions. It would also widen who may approve a declare. | Settled decisions are not asked twice; the owner is spared repeat questions. |
| p-8da4b370 | `worktreeSetup.commands`, `invariantChecks.commands` and executor command values come from the committed project file and run on the next `fgos run` or merge gate with nobody approving them. The confinement half is closed; the digest approval of those commands stays open. It is a new trust mechanism, and runner policy rather than config. | Changed command values do not run until approved on that machine; a candidate touching a command key is parked, not auto-landed. |

## Tier-1 closing note (checks of `ds-mqxkeqf44j` section 6)

Section 6 says a tier is stable and done when every scanned item has an accepted disposition and it is applied; no plan of the tier runs
without a live lead; no unowned unmerged branch touches its paths; its owning tests pass on main and its doctor rows are clean; the
component-authority gate reports no violation on its components; and its real-work items are done or recorded as debt the owner accepted.

| Check | State |
|---|---|
| Every scanned item has a disposition, applied | Yes for this plan's items: 14 rows done, 5 open with reasons above. The items left out on purpose keep the reasons in `plan.md`; the five RUL104 additions await the owner. D-T1-5 and D-T1-6 await the secretary's rows. |
| No tier-1 plan running without a live lead | This plan has a lead (`head:lead-forgent-261202-1059-tier-1-8fac4`). I did not enumerate other tier-1 plans. |
| No unowned unmerged branch on tier-1 paths | Not fully clean: branch `.../p08` is superseded and the release-check checkout remains. Both are handed to the supervisor. Other branches I did not enumerate. |
| Owning tests pass on main | The gate is green on this branch's tip `bbb8f9319a` (merged tree), not on main itself. Main CI was red before this plan, in CI run 46939585676, on items outside this plan's footprint; this plan added two failures and both are fixed on this branch. |
| Doctor rows clean | **Not checked.** I did not run `fgos doctor`. |
| Component-authority gate clean on the tier's components | `test/architecture.test.mjs` is inside the green gate with the stack rule blocking. The three crate-root exceptions are named exceptions, not violations. I did not run the hexagon report by hand. |
| Real-work items done or recorded debt the owner accepted | Done, except the debt listed above. The owner has not yet accepted that debt, and `q-o3phawkaug` is open. |

Verdict: the tier-1 code work is landed and gated; the tier is not fully closed against section 6 until the owner answers
`q-o3phawkaug`, the Windows directory test is proven or accepted as debt, `fgos doctor` is read and the two leftover worktrees are removed.

## For the planner of 261124-1026

Its phase 0 (door-row owners) is met here, in phase 6 (`e074c87c91`). Every door row's `retiredBy` starts with exactly one owner. The four
generic door names are now specific, and the installation-shim row's owner is named in `423e133532`. Do not repeat that work.

## Unresolved questions

- `q-o3phawkaug` (open): keep the three `T2-workspace` exceptions on the config, identity and herdr crate roots because the stack checker
  reads the optional `fgos-git` Cargo path dependency as an edge from `lib.rs`? Recommended and default A: keep them with corrected reasons
  and track the split. The default applies at this close if no answer has come.
