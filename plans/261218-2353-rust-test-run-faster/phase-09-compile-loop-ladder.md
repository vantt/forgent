# Phase 9: A cheap compile loop for coding agents (`cargo check` before `cargo build` or `test`)

## Why

Agents edit Rust and then run `cargo build` or `cargo test`, which does code generation and linking, the costly part of
a build, to learn only whether the edit compiles. `cargo check` stops before machine-code generation, so a syntax and
type loop should be much cheaper. Nothing in the repo tells agents to use it (`cargo check` appears only in old plans,
for cross-platform checks). Contention from many agents' full builds is the measured bottleneck (phase 8); this phase
removes work at the source. The saving of `check` over a build on this workspace is NOT measured yet: step 1 measures it.

## Placement (decided: domain doctrine, not core)

The rule only matters while coding work runs, so by L8's placement test it is not core doctrine. It goes in
`domains/coding/AGENTS.md`, which `fgos-routing` reads dynamically for fgos-coding-* workflows, as a short section next
to "Pre-land verification". Nothing is added to `core/instructions` (the always-loaded, domain-free layer). The section
carries the minimum needed to obey it on first read (L8 rule 2) and a characteristic phrase that an existing or new
anchor check asserts by name (L8 rule 3); the phase author finds where doctrine anchors are asserted today
(`rg` for the anchor suite) and extends it rather than adding a second mechanism.

## Inputs
- `domains/coding/AGENTS.md` (47 lines), `docs/platform/platform-foundations.md` L8, `core/instructions/legacy-node-cli-boundary.md`
  (`npm run fgos:dev -- <verb>` runs working-tree code; plain `fgos` runs the activated release).
- Phase 1 protocol (`reports/measure-protocol.md`): CPU-s of the cargo tree, not wall.
- Prior art: `git log -S'cargo check'` and the plan search above; say in the closing note what exists (old plans only)
  and what is new.

## Files it may write
`domains/coding/AGENTS.md`, the anchor check found above, `plans/261218-2353-rust-test-run-faster/reports/compile-loop.md`,
`changelog.d/261219-1500-coding-compile-loop-ladder.md` only if the change is visible to a user of fgOS.

## Steps
1. Measure under the protocol, fresh build dir each time, `CARGO_INCREMENTAL=0`, CPU-s including children, on two
   crates (one small, one the size of `fgos-execution-engine`): `cargo check -p <c>`, `cargo check -p <c> --all-targets`,
   `cargo clippy -p <c> --all-targets`, `cargo test -p <c> --no-run`; then the same crate after a one-line edit in a leaf
   file, to price the inner loop. Also record whether `check` followed by `test --no-run` costs more than `test
   --no-run` alone (check and build do not share compile products). Record in `reports/compile-loop.md`.
2. Write the ladder into `domains/coding/AGENTS.md`, ordered cheap to costly, each rung entered only after the one above
   is green, with the numbers from step 1:
   - after each edit: `cargo check -p <crate>` (add `--all-targets` when test, bench or example code changed);
   - once before handing over: `cargo clippy -p <crate> --all-targets`;
   - to run behaviour: `cargo test -p <crate> <filter>`, only the crate that owns the behaviour;
   - affected set and closing gate: `fgos coding test run --base <branch>` and `fgos release check --worktree <path>`,
     which go through the machine-wide queue (phase 8);
   - not by hand: `cargo build --release` and any `--workspace` command; to run working-tree code use
     `npm run fgos:dev -- <verb>`, not `cargo run`.
   State the rule as "check while editing, test once when done", because running both per edit costs more than either.
3. Anchor: one characteristic phrase of the section is asserted by name by the anchor check.
4. Record the follow-up the owner may choose later, without doing it: blocking `cargo build|test --workspace` and
   `cargo build --release` in agent shells with a hook. That changes shared configuration (a trust-boundary change), so it
   needs its own owner question and is a backlog row, not part of this phase.

## Acceptance criteria
1. [core] `reports/compile-loop.md` holds the measured CPU-s of `check`, `check --all-targets`, `clippy` and `test --no-run` on two crates and after a one-line edit, with a named owner for the numbers; if `check` saves under about 30% against `test --no-run` the ladder's wording says so and the phase still lands the rule without claiming a saving.
2. [core] `domains/coding/AGENTS.md` carries the ladder (no addition to `core/instructions`), and its anchor phrase is asserted by name by an automated check.
3. [debt-ok] The hook that enforces the ladder in agent shells is recorded as one backlog row with the owner question it needs.

## Rollback
Revert one commit; no code or config changes.
