# Phase 15: seat target report

## What was bound and why

One setting, `runner.confinement.seatTarget` (standard config + schema, default `true`), gates two resources of a
confined assignment seat whose `workspace` grant is writable. The cage stays read-only everywhere else, and the land
target is never bound.

- `seat-cargo-target` (`confinement/policy/resolver.rs`): `<fgosDir>/runtime/seat/cargo-target` bound read-write,
  `CARGO_TARGET_DIR` set to it, `replaces` names a `/tmp` launch target. Why: cargo in the cage's in-memory `/tmp`
  used 14 GB on 2026-12-06 and the OOM killer killed release run `c-2731034`.
- `seat-host-binary`: the host binary (`FGOS_HOST_BIN` of the host process, else its executable) bound read-only at its
  own path, with `FGOS_HOST_BIN` set to it. Why: A1 `reports/phase-08-sandbox-node-tests.md` proved a Node test in a
  linked worktree loads its native doors only through the host (an on-disk target, the host binary and
  `FGOS_HOST_BIN`). The cage already ro-binds `/`, so the bind mostly pins the path against masks; `bwrap.rs` was not
  touched.
- `point_cargo_at_seat_target` (`checkout/src/provision.rs`) points unit worktrees at the seat target, so seat-run and
  host-run cargo share one directory. The three `checkout.rs` tests now assert the seat target.
- Spec section 9.5 states all of it.

## Proof

- `cargo test -p fgos-execution-engine --test confinement_policy`: 24 passed, including the seat target test and the
  host-binary test (on gives the bind and `FGOS_HOST_BIN`; `seatTarget: false` in the project config gives none).
- `cargo test -p fgos-checkout`: all passed (24 in the checkout suite).
- `cargo test -p fgos-config`: `authoring_equivalence` fails until `["runner","confinement","seatTarget"]` is recorded
  in `packages/config/contracts/fixtures/repo-differences.v1.json` (outside this phase's write scope; see needsWrites).

## Not done: the live check

The dev-host route was not run in a confined round: this sandbox cannot start a nested one, so the binds follow A1's
proof, not a fresh run. The live check is one `fgos run` on a Node phase with `--verify 'node --test <file>'`. It runs
after a release with this change is activated, and its unit run id is added here then. Unit run id: run after land and release activation (lead).
