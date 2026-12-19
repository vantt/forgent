# Phase 05: Release with no head alive, and the secretary seat cause

Rows: p-f3vvnxyd43, p-sozeraj6zq. Capability: `code:implement` (documentation only).

## Inputs

- `fgos release run --help` (served only through a head's socket).
- `docs/platform/packaging-distribution/spec.md` (release run section).
- `.fgos/config.yaml` `seat.personas.secretary` and commits `e9f6ca0f23`, `c1d969fa76` (`git show` them);
  `git log -S gemini -- .fgos/config.yaml core/config-standard` for the state on 2026-11-18.
- `docs/platform/seat-binding/spec.md`.

## Footprint

`docs/platform/packaging-distribution/spec.md`, `docs/platform/seat-binding/spec.md`.

## Steps

1. Chosen path for p-f3vvnxyd43 (no new grant): when no head is alive, the owner or the secretary starts a
   supervisor head (`fgos session start supervisor`), and that head runs `fgos release run`; if no secretary is
   alive either, the owner starts the supervisor from a shell. Confirm the argv with `fgos session start --help`,
   then write it as one short paragraph in the release run section, through the documentation door
   (`fgos doc locate` first).
2. For p-sozeraj6zq: from the config history, name why the binding chose gemini on 2026-11-18 (no persona entry, the
   tier cell's family order, or the fallback) and that `seat.personas.secretary` (`tier`, `pool`) now decides it.
   Prove it with `fgos config explain seat.personas.secretary` and a binding dry answer if the host offers one.
   Write the cause and the setting's file in the seat-binding spec's settled facts.

## Verify

`fgos doc locate` admits both edits; `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green (doc checks).

## Rollback

Revert the phase commit.
