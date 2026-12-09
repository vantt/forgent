# Lead notes, wave 1 and phase 2 (2026-12-09)

Lead: head:lead-forgent-261209-0854-land-and. Plan set `running` with `base` at 16a289c7ae.

## State of each phase

| Phase | Branch tip | Reviewed | Own tests (lead, confined) | Land |
|---|---|---|---|---|
| 1 | bc3ebffd21 | yes, no blocking finding | 19 regeneration tests green (new one 169 s) | 3 gates failed at the `fgos-supervision` doctest, E0463 |
| 2 | 8e6e89ed88 (holds phase 1) | in progress | new isolation test + 2 reuse tests green | not tried |
| 3 | cdc0db81e5 | yes; blocking findings fixed (marker door moved to fgos-git, config text) | targets 16, confinement_policy 27, fgos-git 133 green | refused `land-test-unrunnable` (Rust `--test`), then `worktree-admin-held` |
| 4 | 60e3b13c1d | yes; event-id finding fixed | unit tests green; integration tests skip when confined | 3 gates: twice the new reason test saw the pre-change reason, once a known flake (p-gh6ihriifc) |

Footprint widened through `fgos supervisor widen`: phase 3 `packages/git/rust/src/land.rs`,
`packages/git/rust/src/lib.rs`, `core/config-standard/cleanup.yaml`, `core/config-schema/cleanup.schema.yaml`;
phase 5 `docs/platform/agent-confinement/spec.md`.

## Why the lands fail

Every failure is in the shared land cargo target, the defect phase 2 fixes:

- Library doctests: rustdoc cannot find rlibs the same gate built minutes earlier (logs
  `land-409352-1796805612775337851-1`, `land-2044690-1796806447935698098-1`, `land-125073-1796807517781584039-1`;
  also `fgos_event_store` at 01:48 in `land-1753258-1796755092821288759-1`). Something removes outputs while a gate
  runs; `trim_land_target` still assumes gates run under the merge slot, which ended with plan 261207-1357.
- Integration tests that spawn `target/debug/fgos`: the binary at that shared path is rebuilt by concurrent lands,
  so the test ran older code (same event id, pre-change reason, twice: `land-1369674-1796804158777678782-6`,
  `land-1739623-1796808599309092641-1`).

Phase 2 only protects lands once activated, because the activated release runs the land. Plan: land branch
`land-and-disk-reliability/p02` (phases 1 and 2) in a window with no other land, have it activated, then land
phases 3 and 4. Asked of the supervisor as event 24df42cfc7dc0ef0.

## Other facts

- `fgos land --test` accepts only JS/TS paths; Rust tests run through the configured `cargo test {crates}` gate.
- `fgos worktree create` answered `git-timeout` twice (p03, p02) although the worktree was created.
- Disk was at the 20 GiB floor; the lead freed its own head target (14 GiB) after writing its `CACHEDIR.TAG`.
