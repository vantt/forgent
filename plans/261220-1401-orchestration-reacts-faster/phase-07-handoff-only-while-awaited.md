# Phase 07: A consumed handoff is not handed out again

Row: p-yvrredtequ. Capability: `code:implement`.

## Inputs

- `apps/fgos/src/wiring/head_session/start.rs`: `HostHeadPorts::handoff` (returns any latest handoff),
  `head_start_request` (`agentLifecycle: rotate` when a handoff is given), the in-file tests.
- `packages/session-host/rust/src/rotation/handoff.rs` (read only): `read_latest`, `lineage_dir`, and the
  answered check (`answered.json` `gen`, `awaits_answer`) used by `apps/fgos/src/wiring/session_rotation_hook.rs`.
- Row evidence: `.fgos/runtime/session-rotation/supervisor-forgent/latest.json` named a handoff answered at gen 1869;
  53 later wake reports opened with it.

## Footprint

`apps/fgos/src/wiring/head_session/start.rs`, `changelog.d/261220-1401-consumed-handoff.md`.

## Steps

1. `HostHeadPorts::handoff` returns the latest handoff only while a successor still awaits its answer (reuse the
   existing answered check; do not copy it). An answered handoff gives `None`, so the start is `agentLifecycle:
   start`.
2. Tests (in-file, with a temp lineage): answered handoff gives no handoff and lifecycle `start`; pending,
   unanswered handoff is carried with lifecycle `rotate`.
3. Changelog fragment (`- Fixed:`).

## Verify

`cargo test -p fgos --bin fgos head_session` pass; `fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green.

## Rollback

Revert the phase commit.
