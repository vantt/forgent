# Tier 0 phase 9: release gate red on npm test only (2026-12-02 18:30)

Phases 1-8 are on main and the phase table now says so. Phase 9 is parked: the full gate on the integrated tree
is red on `npm test`, and the gate keeps no test output, so the failing tests are not yet named.

## Gate runs

| Ticket | Tree | npm test | cargo test --workspace |
|---|---|---|---|
| `c-610036-1796192694438` | p09 at `4604f4589e` | not run (`runner-gone`, request socket lost) | not run |
| `c-1763-1796206248126` | p09 at `4604f4589e` | exit 1 | exit 101 |
| `c-10347-1796208574462` | p09b at main `b049745eb0` | exit 1 | exit 0 |

The cargo failure at `4604f4589e` was drift in the authority render check (`apps/fgos/tests/authority.rs:182`,
"authority render --check: ... view" out of sync). Plan `261201-1206` landed the fix on main after that tip
(`a70605cfc9` and its p08 land), and cargo is green on `b049745eb0`.

## What a confined diagnosis unit can and cannot show

Unit `unit-run-1796207455009-4263d7c6` ran the suites inside a worker sandbox. Gemini answered `provider-limit` and
the walk fell back to deepseek, which ran 17 minutes and wrote no report (the known `p-h4iivn52op` gap). Its raw
stdout shows why a sandbox cannot reproduce the gate:

- `npm test` never starts: EROFS on the full-suite lock under the state root.
- The `internal_lock_routes` quiesce tests answer exit 12 because the scan refuses to run inside a PID namespace
  (`packages/holder-lock/rust/src/route.rs:829`, by design and older than this plan). The gate runs on the host
  namespace, where these tests pass (cargo green above).
- The other cargo failures in that sandbox (doctor confinement, `register_current` with handle `pi-htlx@testhost`,
  attempt-lock lending) are sandbox identity and descriptor effects that the gate does not see.

## Criterion 3 (debt-ok)

The process-containment workflow is still red on all three legs at the land of p05 (run 46824256070). Each leg fails
at the first cargo step, because cargo cannot clone the private `pkm-core` dependency of
`fgos-agent-context-engine` ("could not read Username for 'https://github.com'"). This is named debt. Its row
opens at close.

## Rows

All 16 source rows that close are set `done` on branch `261202-0538-tier-0-process-and-shared-leaves-one-door/p09b`,
commit `c9897990d2`, each naming its land commit. `p-pjc36yau3r` stays open (Windows clippy is not clean and CI cannot
reach the step). The land door refused that branch with `land-backlog-index-failed` /
`drift-done-item-plan-running`: a row may be `done` only in the commit that also sets its citing plan `done`. So the
rows land together with the plan status, after a green gate.

## To finish

1. Supervisor: name the failing npm tests from the `c-10347-1796208574462` run (`/tmp/r/fgos-test-run-*` on the
   host), or report and clear a full `/tmp/r` (asked in events `ddd13bce9499a569` and `d30cec57bc25531c`).
2. A failure caused by this plan's code gets a fix unit in a new worktree. A known flake
   (`test/scripts/test-select-mutate.test.mjs`) or a full `/tmp/r` gets a re-run of the gate.
3. With the gate green: add `status: done` to plan.md and phase 9 `done` to the p09b branch, then land it with the 16
   row closures in one land.
4. After that land, open three rows, which `backlog add` refused as near-duplicates while their source rows were
   open: the Rust `host-runtime` `activated_host_bin` still trusts `releasePath`
   (`packages/host-runtime/rust/src/activation.rs:22`); `is_durable_temp` in
   `packages/execution/engine/src/credentials/store.rs:419` is a third copy of the temp-name rule; and the CI
   `pkm-core` fetch failure (criterion 3 debt).
5. Cleanup: the supervisor was asked to remove the superseded worktrees `-p03`, `-p03b`, `-p06` and `-p08`. `-p09` and
   `-p09b` go after the final land.

The earlier handoff `lead-261202-1340-tier-0-phase-9-handoff.md` has the per-criterion evidence for criteria 1-11.
