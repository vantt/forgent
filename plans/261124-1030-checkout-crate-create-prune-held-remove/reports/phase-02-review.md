# Phase 2 review and result

Landed on main at `9461904811` (branch `checkout-crate-create-prune-held-remove/p02-r2`, unit commit `69c7c0bea8`).
Land gates passed, including `test/runner/worktree-ports.test.mjs` and `test/runner/worktree.test.mjs`. The unit
reported `cargo build -p fgos` and `cargo test -p fgos-checkout` green.

## Review findings and dispositions

| # | finding | disposition |
|---|---|---|
| 1 | `create` resolved the base against main, ignoring `CreateRequest.cwd` (a no-base create from a linked checkout based on main HEAD) | accepted; fixed: `register` takes `BaseFrom { cwd, base }`; new crate test `a_create_without_a_base_from_a_linked_checkout_bases_on_that_checkouts_head` |
| 2 | the `worktree` verb's admin wait moves from the port's 5 s to `DEFAULT_ADMIN_WAIT_MS` (30 s); its timeout refusal is now `lock-timeout` | accepted as the door's own default (facts §2); the user-visible `changelog.d/` entry is outside the footprint and is carried to the close report |
| 3 | addon `provision` accepted any string as "none" | accepted; fixed: strict `ProvisionMode` enum |
| 4 | `prune_missing_checkout` reopened driver and main for the orphan callers | accepted; fixed: one private `prune_with` body |
| 5 | loan `consume` errors bypass the checkout error-kind mapping | rejected: reviewer verified loan handling is correct and the plain error is acceptable; no behaviour gap |
| 6 | held/own custody as an `Option` pair with `unreachable!` | accepted; fixed: `enum Custody { Held, Own }` |
| 7 | Node wiring test title named no behaviour | accepted; fixed |
| 8 | new create test did not assert HEAD; held-remove test did not show the unheld remove refuses | accepted; fixed (both asserted) |

Each accepted fix was rechecked by the lead against commit `69c7c0bea8`.

## Run notes

- Two Gemini/DeepSeek units died at the 10 MB output limit from streamed `thinking_delta` events; the work ran on `claude`.
- The first Claude unit left its edits uncommitted (settled `blocked` on a then-missing footprint path). The runner
  excludes files dirty before launch from a later unit's commit, so the diff was re-applied in a fresh worktree
  (`-p02-r2`). The superseded worktree `/home/vantt/projects/forgent-worktrees/261124-1030-checkout-crate-create-prune-held-remove-p02`
  is dirty with that same diff, now delivered on main; it is listed for cleanup at close.
