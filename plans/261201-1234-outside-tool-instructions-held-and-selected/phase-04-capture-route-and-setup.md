# Phase 4: Capture route, setup steps and doctor pointer

Parked: owner answer q-bymeisyqf3, this plan is run by fg-server, not fg-server2, so its lead here was stopped; lifts: secretary

Capability: `code:implement`. Wave 3, after phases 2 and 3.

## Inputs

- Phases 2 and 3 (ACE `outside` module and label door; distribution `outside_text` scan, cut, strip).
- `apps/fgos/src/main.rs` (internal route dispatch near lines 297-305: `start-context`, `context-engine`),
  `apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/wiring/context_engine.rs` (route shape: `--protocol`, framed answer
  line).
- `apps/fgos/src/wiring/init.rs` (the setup step on an installed project), `apps/fgos/src/wiring/doctor/packaging.rs`,
  `packages/distribution/contracts/doctor-registry.v1.json`, golden `doctor-base-release.json`.
- `src/setup/instruction-projections.mjs` (`computeInstructionProjection`, `renderPortableAgentsProjection`,
  `materializeInstructionProjection`; `runHostRoute` is the one way it calls the host).
- `packages/git/contracts/mutation-census.v1.json`. Add the capture's file writes if the census check asks for them.
- The wiring set of the nearest earlier internal route: `git log -S'"context-engine"' -- apps/fgos/src/main.rs`.
  Copy its file set (coding-footprint-tracing).

## Files it may write

`apps/fgos/src/main.rs`, `apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/wiring/outside_text.rs`,
`apps/fgos/src/wiring/init.rs`, `apps/fgos/src/wiring/doctor/packaging.rs`, `apps/fgos/tests/outside_text.rs`,
`packages/distribution/contracts/doctor-registry.v1.json`,
`packages/distribution/rust/tests/goldens/doctor-base-release.json`, `packages/git/contracts/mutation-census.v1.json`,
`src/setup/instruction-projections.mjs`, `test/setup/instruction-projections.test.mjs`.

## Steps

1. **Route** `fgos internal outside-text <scan|capture|check> --protocol 1 [--root <dir>]`, wired like
   `context-engine`.
   - `scan` answers the phase 3 `Scan` plus, per unit, `held|unheld|changed` against ACE's held store, and the
     adapter's `writeLessSwitch` hint per tool.
   - `capture` holds every unheld or changed unit through ACE (`hold`), marks a changed digest pending (its old label
     stays on file with the old `forDigest`), then writes each project file stripped of the captured spans through the
     durable replace the projection already uses. It answers held, unchanged, changed and problems. It is idempotent:
     a second run changes nothing.
   - `check` is `scan` reduced to the changed and unheld units, one line each (tool, file, bytes, digest). It never
     writes.
   The tool version comes from the adapter's probe, else `unknown`. The ancestor walk follows the reader rows (cwd up
   to `/`) and reads only.
2. **Setup steps.**
   - `fgos init`: run `capture` before anything that composes or writes instruction files, and print its summary.
   - `npm run build:skills`: in `computeInstructionProjection`, run `capture` through `runHostRoute` before
     `compileRuleSet`.
   - `renderPortableAgentsProjection` renders, after the fgOS rule kinds, a `### Outside tools` part. Under it go the
     standing outside units that compose matched (inline, attributed `- tool: <tool> <version>, digest <short>`), and
     one skill line per matched skill-load unit (`- <job>: read <heldPath> when it applies`). This keeps assumption 2:
     placement is what `selectRulesForSetup` matched, never a second selector.
3. **Doctor** row `outside-instruction-text` in `doctor-registry.v1.json`: owner packaging-distribution, read-only,
   warn when `scan` finds unheld units ("N outside units not held, run `fgos init`"), no fix. Update the golden.
4. **Tests.**
   - `apps/fgos/tests/outside_text.rs`: a fixture project with the three tools' blocks, the eight AgentKit
     `.claude/rules` files and an `acme` block. Capture holds all (A1 byte-for-byte), a second capture is a no-op, and
     re-written blocks (GitNexus stats line changed; AgentKit unit text changed) keep and pend labels as A2 says.
   - `test/setup/instruction-projections.test.mjs`: the managed block renders an outside standing unit and a skill
     line, and capture runs before compile. Use the existing host-binary fixture pattern of that test file. No env
     switch skips a check.

## Verify

`cargo test -p fgos --test outside_text`, `cargo test -p fgos --test cli_tests` (doctor golden),
`node --test test/setup/instruction-projections.test.mjs` all green. Pass: green, and the census check in `npm test`
passes.

## Rollback

Revert the phase merge. No project file is captured until phase 8 runs capture on this repository.
