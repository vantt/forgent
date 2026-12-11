# Phase 4: Capture route, setup steps and doctor pointer

Capability: `code:implement`. Wave 4, after phases 2, 3 and 5. It follows phase 5 because it splices the composer's `outsideBlocks[]` and owns no skill-line format of its own.

## Inputs

- Phases 2 and 3 (ACE `outside` module and label door; distribution `outside_text` scan, cut, strip).
- `apps/fgos/src/main.rs` (internal route dispatch: the `start-context` arm at `main.rs:297` and the `context-engine` arm at `main.rs:305`),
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
`packages/distribution/rust/tests/goldens/doctor-base-release.json`, `packages/git/contracts/mutation-census.v1.json`, `packages/component-authority/model/doors/init-steps.yaml` and `packages/component-authority/model/doors/packaging-doctor-judgments.yaml` (they pin pattern counts for `init.rs` (6) and `doctor/packaging.rs` (19)),  `src/setup/instruction-projections.mjs`, `test/setup/instruction-projections.test.mjs`.

## Steps

1. **Route** `fgos internal outside-text <scan|capture|check> --protocol 1 [--root <dir>]`, wired like
   `context-engine`.
   - `scan` answers the phase 3 `Scan` plus, per unit, `held|unheld|changed|held-but-present` against ACE's held store (`held-but-present`: held, but a source file still carries it), and the
     adapter's `writeLessSwitch` hint per tool.
   - `capture` holds every unheld, changed or held-but-present unit through ACE (`hold`), marks a changed digest pending (its old label stays on file with the old `forDigest`), then removes the captured spans from each project file in a fixed order: hold, fsync, read back and verify, re-read the file and compare its digest with the scan's (changed: refused, file untouched), write through a temporary file and rename, keeping the mode. A gitignored or untracked source is removed only when a held unit equal to it after the tool's equivalent rewrites exists, by the exact path the scan names; else it is reported and left. It answers held, unchanged, changed, refused and problems. It is idempotent: a second run changes nothing, and a run after a crash converges `held-but-present`.
   - `check` is `scan` reduced to the changed and unheld units, one line each (tool, file, bytes, digest). It never
     writes.
   The tool version comes from the adapter's probe, else `unknown`. The ancestor walk follows the reader rows (cwd up
   to `/`) and reads only.
2. **Setup steps.**
   - `fgos init`: run `capture` before anything that composes or writes instruction files, and print its summary.
   - `npm run build:skills`: in `computeInstructionProjection`, run `capture` through `runHostRoute` before `compileRuleSet`. A host that does not know the route is a refusal named `outside-text-route-unavailable`, never a skip (`check:before-merge` runs this script, `package.json:63`).
   - `renderPortableAgentsProjection` skips every rule that carries `origin` in its kind loop, and splices, after the fgOS rule kinds, a `### Outside tools` part made only of the `outsideBlocks[]` the composer returned for the setup start (phase 5 owns their text and format). Node adds no format string and no selector: placement is what `selectRulesForSetup` matched, so the standing and skill-line blocks are exactly the composer's.
3. **Doctor** row `outside-instruction-text` in `doctor-registry.v1.json`: owner packaging-distribution, read-only,
   warn when `scan` finds unheld units ("N outside units not held, run `fgos init`"), no fix. Update the golden.
4. **Tests.**
   - `apps/fgos/tests/outside_text.rs`: a fixture project with the three tools' blocks, the eight AgentKit
     `.claude/rules` files and an `acme` block. Capture holds all (A1 byte-for-byte), a second capture is a no-op, and
     re-written blocks (GitNexus stats line changed; AgentKit unit text changed) keep and pend labels as A2 says; A8: hostile names and symlinks, a file that changes between scan and write, and a crash between hold and strip (`held-but-present` converges). 
   - `test/setup/instruction-projections.test.mjs`: the managed block renders an outside standing unit and a skill
     line, and capture runs before compile. Use the existing host-binary fixture pattern of that test file. No env switch skips a check. Add: a set with `origin` passes `readEffectiveRules` and its digest check; an outside rule is never rendered twice; the missing-route refusal.

## Verify

`cargo test -p fgos --test outside_text`, `cargo test -p fgos --test cli_tests` (doctor golden),  `fgos authority check` (door counts),
`node --test test/setup/instruction-projections.test.mjs` all green. Pass: green, and the census check in `npm test`
passes.

## Rollback

Revert the phase merge. No project file is captured until phase 8 runs capture on this repository.

<!-- Updated: Validation Session 1 - wave 4 after phase 5, capture order, door YAMLs, refusal -->
