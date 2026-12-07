# Phase 7: Switch the land gate on, true values, delete the Node twins, spec

Parked: its footprint overlaps open phases 8-9 of plan 261205-1653-stabilize-speed-resources-and-flaky-tests (packages/supervision/rust/src/land.rs, .fgos/config.yaml); lifts: that plan reaching done.

Capability: `code:implement`. Decisions: D1, D3, D4; CAS-D24 (2); L10. The `land.gates` entry is covered by the
owner's answer q-ibpo55wijp A.

## Inputs

- `.fgos/config.yaml` `land.gates` (first entry is the plan contract check; the architecture test gate follows).
- Held files: `plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md` § Held files (34
  files, 18 held at `use-case`, 16 at `kernel`; each has an exception line whose reason names q-rvwbfgqkyh).
- `test/architecture.test.mjs`: the hand guard `import một chiều xuống` (:211), `domain-siloing` (:279, :304), the
  layering section from :2577 (rules, readers, coverage, measurement report) and its tests.
- `docs/platform/component-authority/spec.md` §4 item 4 and the "Step B (future, not built)" paragraph; §7 decision
  history.

## Files it may write

As in the phase table row 7. Rendered views of model changes are rebuilt by `land.regenerate` (plan `261205-0611`
phase 9); never hand-edit them.

## Steps

1. Add one `land.gates` entry, after the plan contract check: `fgos authority check --diff {base}` with `when` globs
   covering the code roots of `coverage.roots` and `packages/component-authority/model/**`, plus a `@fgos:why` naming
   D1 and q-ibpo55wijp. Use the argv form that runs the working-tree host if the activated binary may lack the verb
   (same reasoning as phase 6).
2. Give the 34 held files their true `hexagon` values: remove their held exception lines or set the true value, with
   reasons that say what the file does; no reason names q-rvwbfgqkyh.
3. Delete from `test/architecture.test.mjs` every guard, reader, rule and test whose behaviour `fgos authority check`
   now owns (list each in the phase report with the Rust test that owns it, design principle 8). Content guards
   stay. Delete `scripts/lib/rust-source.mjs` and `scripts/lib/js-source-lexer.mjs` only if no other caller remains
   (`git grep`).
4. Add the aliases "architecture gate" and "layering check" to the `component-authority` row through
   `fgos authority declare --update` (never edit the YAML by hand).
5. Spec: §4 item 4 states the rule of D1 (new edges from a diff blocked for every rule; old edges report only; no
   baseline; exceptions need reason and row), plan review and release score; the step B paragraph becomes present
   tense; §7 records D1 replacing answer q-rvwbfgqkyh A. `component-boundary.md` and `architecture-map.md` change only
   where they restate the old rule.
6. Replay: run `check --diff` on each of the last 20 commits of main against its parent and record in the phase
   report how many would have been refused and why.

## Verify

`npm test` and `cargo test --workspace` pass in the phase worktree; `git grep q-rvwbfgqkyh
packages/component-authority/model` is empty; `fgos authority locate "check and rate the foundation architecture"`
returns `component-authority` in the top three.

## Rollback

Revert the phase commit: the gate entry leaves, the Node guards and held values return, the check stays report-only.
