# Integration report (2026-12-07, run on fg-server, not landed)

Branch `confinement-to-rust/main`, pushed for fg-server2 to land. The land and release gates are stuck on this machine, so nothing here ran through them.

## What changed
| Phase | Result | Evidence |
|---|---|---|
| 1 diagnosis | One cause: no writable cargo build directory in the head cage. Nothing needs `.fgos`. Friction, mail and `questions answer` rows are already `done` on main. | `cage-diagnosis.md` (reproduction in a real bwrap, not a live head) |
| 2 twins | `workspace-paths.mjs`, `resources.mjs`, `drivers/bwrap.mjs` and the policy recorder deleted; door allowance removed; new host op `prepare-confinement` (owner confirmed 2026-12-07). | `node-twins.md` |
| 3 cage | Resource `head-cargo-target`: per-role writable build directory plus `CARGO_TARGET_DIR`. | `cage-loosen.md`, spec §9.5 |
| 4 pid namespace | Branch 3: a peers head cannot run under `--unshare-pid` (pid 2 vs host liveness, SO_PEERCRED); grant unchanged, `p-oqs75qwyco` stays open. | `cage-pid-namespace-spike.md` (code reading and bwrap reproduction, not an end-to-end Claude Code run) |
| 5 | changelog.d fragment; regenerated the `component-boundary` view. | commits on the branch |

## Test results on this machine (compared with main)
- Green: `cargo test -p fgos-execution-engine --test confinement_policy --test confinement_driver --test confinement_request` (24, 33, 11); `fgos --test authority` (7); architecture, mutation-census, mailbox-live-confined and credential tests.
- `cargo test --workspace --no-fail-fast`: the four remaining failures are not from this change.
  - `dispatch_explain_lays_out_the_binding...` fails identically on main (`pool-unusable` vs `no-account-available`).
  - `release_check_and_release_run_that_panic_in_live_supervisor...` (head_request.rs) fails on main too.
  - `session_rotation_hook ... hand_opened` needs `.fgos`, which a linked worktree lacks (skip-worktree).
  - `a_build_that_succeeds...` (gateway_control) is a "Text file busy" race and passes alone.
- `npm test` (full run: 156 failures, 6685 tests) compared failure by failure:
  - The 15 non-`rust-host` files that failed in the full run all pass when run alone (386 of 386): contention in the full run, not a defect.
  - The 12 `test/rust-host/*` files fail 83 of 89 here and 85 of 89 on main; every test that fails here also fails on main (`comm` of the two failure lists, nothing only in the worktree). `fgctl-stage` fails 14 of 14 on main. This is the machine the plan notes as having stuck gates.
- Exported `CARGO_TARGET_DIR` breaks the release-tree tests (they expect the default Cargo output); run them without it.
- Hypothesis tested (owner chose it 2026-12-07): `rust-host` needs the Cargo output inside the checkout. With `CARGO_TARGET_DIR=<worktree>/target` the 12-file group passed 86 of 89 on its first run (2 failures were `ETXTBSY` "text file busy" races on `target/release/fgos`; 1 is the skipped `cmd.exe` test). Two reruns of the same command passed only 3 of 89 and `fgctl-stage` alone failed 14 of 14 ("Refusing to stage release tree inside checkout directory"), so the result is real but not repeatable on this machine. Treat the in-checkout target directory as necessary and not sufficient here.
- Conclusion: no failure traced to this change; criterion 3 is still to be confirmed green on fg-server2, where `rust-host` can run.

## For fg-server2 before land
1. `cargo test --workspace` and `npm test` on the integrated branch; compare any failure with main.
2. Live rows: `node test/live/head-grant-probe.live.mjs` in a confined supervisor and secretary; cargo and npm smoke in each head (the head cargo target must now work); `friction record`, `mailbox send`, `questions answer` from Miu; two-session peer run per the spike report.
3. After land: supervisor reconciles `p-fsg6aolefe` (marked done while this plan was not) and keeps `p-oqs75qwyco` open.

## Open items for the owner
- No size budget for `head-<role>` build directories (cold build about 46 GB; `fgos worktree targets --reap` removes it when idle).
- The in-cage `mailbox-record` bind looks removable (RUL104 candidate, not removed).
- A peers head keeping its own pid namespace needs a new run-supervisor verb for peer liveness plus a Claude Code change.

## Land on fg-server2 (2026-12-08)

The branch landed on main as `180703e57d` (`land confinement-to-rust/p05`), after the formatting fix `43d384dcce`.
The earlier land ticket `c-13588-1796669808325` ended `runner-gone` when the root disk filled; it merged nothing.

Failure comparison of the release checks on fg-server2, branch against main:

| Check | Branch result | Main result | Reading |
|---|---|---|---|
| Release check `c-1180-1796663930085` on `28f4439023` | cargo test and authority check green; npm 2 of 6668 failed: `test/runner/loop.test.mjs` (SIGKILL at 600 s) and `mailbox-live-confined.test.mjs:281` run-trap | main `c406043470`, release run `c-3840904`, failed exactly these two | Not from this change |
| Release check `c-9788-1796666887530` on `563fe3d7e0` (after the review fix) | authority green; cargo 1 failure: `fgos-holder-lock` `predecessor_gate_is_killed_before_the_next_holder_proceeds`, round 13 "acquired while the gate was still alive"; npm 1 failure: `loop.test` 2498 `git-spawn-failed`; run-tests reported leftover temp dirs | the holder-lock test passed in `c-1180` and earlier gates; this branch does not touch `packages/holder-lock` | Load from parallel gates (supervisor's attribution); the holder-lock failure has its own backlog row |
| Focused tests of the fix unit `c-8608-1796666461917` | `confinement_policy` 26, `confinement_driver` 33, `confinement_request` 11 pass; the 162 Node tests named for the land pass | - | Green |

Criterion 3 therefore holds only as "no failure traced to this change": no single full run was green on either the
branch or main (backlog `p-llul5d2tzw`).

The live after-table rows of criterion 4 (declared verify commands, `friction record`, mail send and `questions answer`
from Miu, each inside a confined head on the activated release) did not run: they need a confined head started on a
release that contains `180703e57d`, and a lead never starts a session. They are recorded as debt in the closing report.

## After table: live rows (2026-12-08, release v0.2.0-rc.15, contains `180703e57d`)

Run by `plans/261208-1813-confinement-live-after-rc` in confined supervisor and secretary heads on fg-server. Evidence:
[activation](../../261208-1813-confinement-live-after-rc/reports/activation.md),
[no-cage baseline](../../261208-1813-confinement-live-after-rc/reports/no-cage-baseline.md).

| Live item | Supervisor | Secretary | Reading |
|---|---|---|---|
| Head-grant probe, no `failed` row | 5 failed ([report](../../261208-1813-confinement-live-after-rc/reports/live-rows-supervisor.md)) | 5 failed ([report](../../261208-1813-confinement-live-after-rc/reports/live-rows-secretary.md)) | Same five in both heads: `session save`, `release check`, `supervisor widen` have no planned call in the probe (probe gap); `watcher tune` uses a non-tunable key (probe gap); `session start` identity timeout also happens outside the cage (20.2 s against a fixed 20 s limit), so not cage-caused |
| `cargo test -p fgos-execution-engine --test confinement_request --locked` | exit 0, 11 passed | exit 0, 11 passed | Pass; each head writes its own `targets/head-head_<role>-live-after-rc` (not the `targets/head-<role>` the plan text names) |
| `npm test -- test/scripts/check-decision-citation-drift.test.mjs` | exit 1, no test ran: `EROFS` on `.fgos/runtime/git-addon` | exit 0 but "no test was run": same `EROFS` | **Cage-caused**: outside the cage 26 pass. The runner needs a writable git-addon directory under `.fgos/runtime` |
| `fgos friction record` | written | written | Pass (needs `--subject --layer --error-class --disposition --producer --detail-stdin`) |
| `fgos mailbox send` | sent to the secretary | not sent: no supervisor head was live then | Pass one way; the reverse was not run |
| `fgos questions answer` | denied as expected (`verb-not-granted`) | ask, answer, cancel all exit 0 | Pass |
| Two-peer spike | LIVE, from a host shell (nested bwrap is refused inside the cage) | - | Run 2026-12-09 on Claude Code 2.1.340 with a throwaway logged-in `CLAUDE_CONFIG_DIR` pair sharing one `sessions` directory: with and without `--unshare-pid` B lists A and the message round trip works both ways (B's `pidDomain` differs under `--unshare-pid`). LIVE contradicts the CODE prediction; `unreachable-namespace` is still in the bundle (count 4). `p-oqs75qwyco` stays open until a rerun with the real peers head launch; verdict reported to the supervisor. See [spike](../../261208-1813-confinement-live-after-rc/reports/two-peer-spike.md) |

Named debt (owner answer to `q-wq56vloqrf`, 2026-12-09, option A): three rows close on recorded failures, each owned
by its own fix row with its own recheck. The npm smoke in the cage (`EROFS` on `.fgos/runtime/git-addon`) and the
secretary-to-supervisor mail are rechecked in confined heads by `p-sqoycz664j`; the five failed probe rows by
`p-dmuwwx53qu` (probe gaps) and `p-u7t6ws4ezy` (the fixed 20 s identity lookup, which fails outside the cage too).

Closed by plan `plans/261208-1813-confinement-live-after-rc`
([closing report](../../261208-1813-confinement-live-after-rc/reports/lead-261209-1520-plan-close.md)):
`p-dtvtgigpcf` and `p-mle4cta4rt` are done.
