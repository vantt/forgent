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

## Test results on this machine (honest)
- Green: `cargo test -p fgos-execution-engine --test confinement_policy --test confinement_driver --test confinement_request` (24, 33, 11); `fgos --test authority` (7); architecture, mutation-census, mailbox-live-confined and credential tests (via `scripts/run-tests.mjs`).
- `cargo test --workspace --no-fail-fast`: 4 failures remain, none traced to this change.
  - `dispatch_explain_lays_out_the_binding...` fails identically on main (`pool-unusable` vs `no-account-available`).
  - `session_rotation_hook ... hand_opened` fails because a linked worktree has no `.fgos` (skip-worktree).
  - `release_check_and_release_run_that_panic_in_live_supervisor...` (head_request.rs) fails when run alone; NOT compared with main.
  - the fourth, `a_build_that_succeeds...` (gateway_control), is a "Text file busy" race that passes alone.
- `npm test`: NOT green here (90 failures with an exported `CARGO_TARGET_DIR`, 156 without). Failures concentrate in `test/rust-host/*` (fgctl, release tree, help routes, "Cargo did not report a compiled native addon"). `fgctl-stage.test.mjs` fails 14/14 on main too, so that group is environmental. The remaining groups (`test/state/*`, `test/e2e/runner-loop`, `test/runner/*`) were not compared with main: the run-tests harness later stopped loading its `.fgos` write witness on both checkouts. So `npm test` is unproven for this branch.

## For fg-server2 before land
1. `cargo test --workspace` and `npm test` on the integrated branch; compare any failure with main.
2. Live rows: `node test/live/head-grant-probe.live.mjs` in a confined supervisor and secretary; cargo and npm smoke in each head (the head cargo target must now work); `friction record`, `mailbox send`, `questions answer` from Miu; two-session peer run per the spike report.
3. After land: supervisor reconciles `p-fsg6aolefe` (marked done while this plan was not) and keeps `p-oqs75qwyco` open.

## Open items for the owner
- No size budget for `head-<role>` build directories (cold build about 46 GB; `fgos worktree targets --reap` removes it when idle).
- The in-cage `mailbox-record` bind looks removable (RUL104 candidate, not removed).
- A peers head keeping its own pid namespace needs a new run-supervisor verb for peer liveness plus a Claude Code change.
