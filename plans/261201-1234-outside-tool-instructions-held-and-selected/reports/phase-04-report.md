# Phase 4 report: capture route, setup steps and doctor pointer

Status: done, not committed. Date 2026-12-10.

## What changed

- `apps/fgos/src/wiring/outside_text.rs` (new) and the dispatch arm in `main.rs` plus `pub mod` in `wiring/mod.rs`:
  `fgos internal outside-text <scan|capture|check> --protocol 1 [--root <dir>]`, framed answer line
  `\x1eFGOS-OUTSIDE-TEXT {v,protocol,op,result|error}` (same shape as `context-engine`).
  - `scan`: units with state `unheld|changed|held-but-present` (+ `heldDigest`, sources with `tracked`), the held units no
    file carries (`held`), unselectable files, project text, problems, and the tool's `writeLessSwitch` for tools found.
  - `capture`: per unit, hold through ACE (`hold`, with the comparison `digest` the phase 3 scan computed, carry-over a;
    the tool version from the row's probe, else none), then group cuts per file and block, `strip` (re-read and compare to
    the scan's file digest; a changed file is refused and untouched), write through
    `fgos_durable_file::replace_durably_with_mode` (temp file and rename) and restore the mode. A block shared by several
    units is cut only when every unit of it was held. A whole-file unit (a file under a tool's `files.folder`) is removed
    when the cut leaves nothing. Sources the repository does not track (via `authority_git::Checkout::tracked`, all
    tracked when not in a repository) are cut only when an equal unit is held after this run's holds; a unit whose only
    sources are untracked and not yet held is refused (`untracked-source-not-held`) and left. A symlink on a path or a
    non-regular file is refused (`unsafe-path`). Answers `held, unchanged, changed, refused, problems, cut`; exit 1 when
    `refused` is non-empty. A changed unit keeps its old label file (written for the old `forDigest`), so it is pending.
  - `check`: unheld and changed units, one entry each (tool, file, bytes, digest); exit 1 when any; never writes.
- `init.rs`: `Steps::capture_outside_text` runs right after the Work store and before coexistence/config; the answer gets
  `outsideText` (only when something was held, changed, refused or reported) or `outsideTextWarning` (a failure is a
  warning, never a refusal). Header step list renumbered.
- `doctor/packaging.rs`: row `outside-instruction-text` (`outside_text_row`), warn-only: "N outside units not held, run
  `fgos init`". Registry row (pointer, owner `rust:packaging`) and its `inRust.rows` entry added.
- Door YAML `packaging-doctor-judgments.yaml`: pattern and names gain `outside_text_row`, count 19 to 21 (def + call).
  `init-steps.yaml` needed no change (count stays 6: no new `&dyn Steps` text).
- `src/setup/instruction-projections.mjs`: `captureOutsideText` (through `runHostRoute`; a host that answers no line for
  the route is the refusal `outside-text-route-unavailable`; any refusal other than `untracked-source-not-held` is
  `OUTSIDE_TEXT_CAPTURE_REFUSED`). `selectRulesForSetup` now returns `{selected, outsideBlocks}`;
  `renderPortableAgentsProjection(set, selected, outsideBlocks = [])` skips rules with `origin` in the kind loop and
  appends `### Outside tools` with the composer's texts as returned (adds only the heading and blank lines; consecutive
  skill lines stay one list). `computeInstructionProjection` runs capture before `compileRuleSet`.
- Tests: `apps/fgos/tests/outside_text.rs` (8: A1 byte-for-byte + modes + both sources; second run no-op; check; A2 keep
  and pend labels; A8 hostile names/symlinks; crash between hold and cut converges; gitignored copy; route usage) and 3 unit
  tests in `outside_text.rs` (version token, file changing between scan and write, untracked source). Node: 4 new tests in
  `test/setup/instruction-projections.test.mjs` (skill line then standing inline once, capture before compile; compiled set
  with `origin` passes `readEffectiveRules` and the digest covers `origin`; no double render; missing-route refusal).
- Census regenerated (`node scripts/git-one-door-scan.mjs --write-census`).

## Callers evidence (rg; GitNexus absent, impact-analysis degraded, evidence weak)

- `selectRulesForSetup`: private, one caller (`computeInstructionProjection`); moved.
- `renderPortableAgentsProjection`: callers `computeInstructionProjection` and `test/setup/instruction-projections.test.mjs`;
  third argument is optional, existing calls unchanged.
- `computeInstructionProjection`: callers `src/setup/skill-wrappers.mjs:599` (`renderSkillSurfaces`), `inspect`,
  `materialize`, tests. Default now captures.
- `Steps` (init.rs): one adapter `Live`, one test `Fake`; both moved. `InitData`: built only in `run`.

## Verify (CARGO_TARGET_DIR=/var/tmp/fgos-work/target-p4)

- `cargo test -p fgos --test outside_text`: 8 passed. `cargo test -p fgos --bin fgos -- outside_text init::`: green.
- `cargo test -p fgos --test cli_tests`: 120 passed. The doctor golden `doctor-base-release.json` is a recorded answer of an
  earlier release and needs no change (nothing compares the registry with it).
- `fgos authority check --all`: ok, 0 new violations. `node --test test/architecture.test.mjs` (FGOS_HOST_BIN set): door rows
  hold; the only failure is the A4 boundary guard (git-addon-unavailable, pre-existing).
- `node --test test/setup/instruction-projections.test.mjs`: 25 passed; `test/setup/skill-wrappers.test.mjs`: 46 passed;
  `test/setup/git-mutation-census.test.mjs` and `test/git/one-door.test.mjs`: 15 passed. These Node tests need the native
  addon (`canonicalJson`), which this shell lacks, so they were run through a scratch launcher that calls
  `stageLauncherDoor` over a `cargo build -p fgos -p fgos-node-addon` in the same target dir (it stages under the ignored
  `.fgos/runtime/git-addon`). Without it every test that reads a compiled set fails with `git-addon-unavailable`, new and old.
- Full `cargo test --no-fail-fast -p fgos -p fgos-distribution`: every target green except one unit test, `wiring::doctor::tests::the_registry_splits_the_rows_and_fixes_between_rust_and_the_bridge_as_measured` (`apps/fgos/src/wiring/doctor/mod.rs:741-746`), which pins the registry size: `rows.len()` 125 and native rows 112 must become 126 and 113 for the new row. That file is outside this phase's footprint, so it is NOT edited: NEEDS_CONTEXT (add `apps/fgos/src/wiring/doctor/mod.rs` to the footprint or let the controller change the two numbers).

## Deviations and decisions to carry forward

1. **Capture is not in `computeInstructionProjection` for read-only callers.** `inspectInstructionProjection` is read-only
   (its test says so) and the test "this repository's tracked instruction projections are current" inspects this
   repository, whose `AGENTS.md` still carries three outside blocks until phase 8. So `compute` takes `capture` (default
   true; `inspect` passes `false`). `npm run build:skills` (`renderSkillSurfaces` then `materialize`) still captures
   before compile, as the plan asks. Consequence: running `npm run build:skills` or `fgos init` on this repository now captures it
   (phase 8's step); do not run them here before phase 8.
2. **`scan_project` and `ancestors_of` are duplicated** in `wiring/outside_text.rs`: the same code is private in
   `wiring/start_context/outside.rs` (`mod outside;` is private and that file is not in this phase's footprint). One door
   follow-up: make the start_context copy call `outside_text::scan_project`.
3. **The version probe parses only the one pattern all three rows carry** (`SEMVER_PATTERN`); a row with another pattern reads
   as no version (`None`, not the word `unknown`: the contract says null). `Readers`/`Tools` rows stayed private as asked;
   `outside-tools.v1.json` is read as JSON in the wiring for the probe, `writeLessSwitch` and file-unit folders. The probe
   runs through `agent_hooks::BoundedRunner` (the one-door scan flagged a direct `run_bounded` call).
4. **`scan` answers a framed JSON line** and has no `--json` flag (the plan text says `scan --json`); the line is the JSON.
5. **Doctor row counts every scanned unit** (unheld, changed or held-but-present: everything `fgos init` would capture);
   `check` lists unheld and changed only, as the phase says.
6. A held unit in a file that was refused (changed file) stays held, so the next run reports it `held-but-present` and cuts it.
7. Doc stale after this phase (outside the footprint): the packaging spec 9.1 route paragraph should name the answer keys
   (`held, unchanged, changed, refused, problems, cut`), the `outside-text-route-unavailable` code, and that `fgos init`
   prints `outsideText`.
8. Not done here (listed in the phase only through phase 5/6): relabel or "how to label" printing on setup; `outsideBlocks` of a
   setup start are rendered, labelling stays phase 6.
