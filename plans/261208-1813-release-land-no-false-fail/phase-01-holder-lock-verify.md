# Phase 1: Verify holder-lock round 13 under load

Row: p-7pkr6ojufv. Capability: `code:test` (read-only plus one report). Precondition: phase 2 of
`261208-1033-full-gate-green-under-load` is `done` on main. Until then this phase is parked
(`Parked: 1033 phase 2 not done; lifts: 261208-1033-full-gate-green-under-load`).

## Why this phase writes no code

`261208-1033` phase 2 owns `packages/holder-lock/rust/**` and `test/holder-lock/**` and its criterion 3 already demands
the proven cause and 20 repeats under load. A second writer would be a second door for one fix. This phase checks the
outcome the row asked for and closes the loop.

## Inputs
- `packages/holder-lock/rust/tests/multiprocess.rs` (`predecessor_gate_is_killed_before_the_next_holder_proceeds`,
  the `round {round}: acquired while the gate {gate} was still alive` assertion; its `gone()` judge uses `observe`).
- `packages/holder-lock/rust/src/predecessor.rs` (`judge`: kill, then poll `is_empty`), `packages/process/rust/src/lib.rs`
  (`DomainWatch`, `Domain::LinuxGate`), `packages/process/rust/src/platform/linux.rs` (`observe`, `is_gone`).
- `docs/platform/holder-lock/spec.md` section 8 (predecessor rule; `linux-gate` judged `dead` by identity).
- The phase report of `261208-1033` phase 2 (its proven cause and fix commit).
- Evidence of the original failure: `.fgos/runtime/head-tickets/lead-forgent-261124-1853-confinemen/c-9788-1796666887530.log`
  near line 21352 (read only).

## Footprint
`plans/261208-1813-release-land-no-false-fail/reports/holder-lock-round-13.md`.

## Steps
1. Confirm the precondition: `git log --oneline -- packages/holder-lock` and the plan row of `261208-1033` phase 2 show
   it `done`. If not, park as above.
2. Read the cause that phase wrote. It must say which of the two hypotheses held: acquire returned before the declared
   gate was gone (a real ordering bug in `predecessor.rs` / `DomainWatch`), or the liveness observer misread a dying
   process (a test race in `gone()`). If it names neither, stop and raise `coordination-help` naming the gap; do not
   re-derive the fix here.
3. Run the test 20 times in a loop while another cargo job loads the host (the lead picks a load source that is already
   running on this machine; never start a new load generator): `cargo test -p fgos-holder-lock --test multiprocess
   predecessor_gate_is_killed_before_the_next_holder_proceeds`. Record load average at start and end.
4. Write `reports/holder-lock-round-13.md`: the cause (quoted from the 1033 report, with its commit), the 20 results, the
   load, and the row-close sentence phase 5 uses.

## Verify
20 of 20 passes in the report, with the load figures. Pass condition: no `acquired while the gate ... was still alive`.

## Rollback
Delete the report; nothing else changed.
