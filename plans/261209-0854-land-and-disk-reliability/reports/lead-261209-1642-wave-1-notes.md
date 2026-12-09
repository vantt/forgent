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

## Phases 3 and 4 landed (2026-12-10)

- Phase 4 landed at 565609ef7b (ticket c-6022-1796839013199) on the release that predates phases 1 and 2. Two
  tries failed first: `git-timeout` in prepare (c-3481-1796837293605) and `wal-record-too-large`
  (c-4538-1796838088394), the phase 1 defect still live in that release. What cleared it: merge main into the branch
  and run `land.regenerate.run` in the branch (c-5382-1796838796879), so the land's regeneration changed nothing.
- Phase 3 got the same close step (c-6283-1796839475339). Its first land, on release 0fc3fba9baed which carries
  phases 1 and 2, failed `git-output-limit` in prepare (c-7062-1796853350374) while two other lands were gating with
  load near 19; the retry landed at 77b795ecb5 (c-8687-1796854164645, two internal retries as main moved).
- Phase 4's land showed the head-target trim reporting 0 bytes for every head directory, the phase 3 defect, before
  phase 3 landed.
