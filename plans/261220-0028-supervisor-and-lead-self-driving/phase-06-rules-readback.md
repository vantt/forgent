# Phase 06: A rules file the activated host refuses never lands

Row: p-z6j6jvmlk5. Capability: `code:implement`.

## Inputs

- `scripts/lib/instruction-projections.mjs` `compileRuleSet` (host `internal context-engine compile`, host =
  `FGOS_HOST_BIN` or the activated release) and `runHostRoute`.
- `apps/fgos/src/wiring/start_context.rs`: a head start reads `instructions/effective/rules.json` with
  `AceRules::read`; a refusal is `start-rule-set-invalid`. `fgos internal start-context table` reads the same set
  without starting anything.
- `packages/agent-context-engine/rust/src/set.rs` `EffectiveSet::read` (`deny_unknown_fields`; field `origin` from
  `279f485fcc`).
- `.fgos/config.yaml` `verify.regenerate.run` runs `npm run build:skills` at land (read only; `verify` is a
  protected config key, so no config change).
- Test `test/setup/instruction-projections.test.mjs`.

## Footprint

`scripts/lib/instruction-projections.mjs`, `test/setup/instruction-projections.test.mjs`,
`changelog.d/rules-readback.md`.

## Steps

1. After `compileRuleSet` writes the file, read it back through the activated release's host with an existing read
   route (`internal start-context table` or the one that calls `AceRules::read`), not through `FGOS_HOST_BIN`. A
   refusal throws a named error (`CONTEXT_ENGINE_RULES_UNREADABLE`, naming the host's version and its code). With no
   activated release the compile already refuses by name; the read-back does not add a skip.
2. Test with a stub host: a host that refuses the set fails the build with that code; one that reads it passes.
3. Changelog fragment.

## Verify

`node --test test/setup/instruction-projections.test.mjs` pass; `fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403` green.

## Rollback

Revert the phase commit.
