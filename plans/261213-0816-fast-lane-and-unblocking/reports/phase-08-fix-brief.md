# Fix brief for phase 8: close the gaps the review of the landed phases found

Serves acceptance criteria 1, 4 and 8 of `../plan.md`. One unit, one commit, no new mechanism, config key or contract.

## Files this unit may write

- `packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/portfolio.rs`
- `packages/supervision/rust/src/fast_lane.rs`, `packages/supervision/rust/tests/fast_lane.rs`
- `scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`
- `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`
- `core/skills/fgos-supervisor/SKILL.md`, `core/skills/fgos-lead/SKILL.md` and their regenerated copies

## Changes

1. A directory is not a code path (criteria 1 and 4). `fast_lane_not_small` and `checkFastLane` count an entry such as
   `packages` as one file, while a literal scope entry covers its whole subtree. So one entry passes the 6-file cap and
   reaches guarded paths. Refuse, in both, a code path that is an existing directory, or that does not exist and whose
   last segment has no dot (it may become a directory). An existing file without an extension stays allowed. The rule
   text says that code paths must name concrete files. Keep `portfolio.rs` free of file access: the caller passes what
   it knows about the path, read from the project root. Own-plan and generated entries stay exempt as today.
2. The widen door sees guarded paths under the fgOS store directory (criterion 4). `fast_lane_not_small` matches
   `rules.guarded` with `fgos_write_scope::matches`, which is false for every path in that directory, so the project
   config file passes. Use `matches_including_store` for the guarded test, as the plan check already does.
3. Title escape. `fast_lane.rs` puts the row title into a double-quoted YAML string and replaces only the quote. A
   backslash must survive the render and the read back unchanged.
4. Skill text (criterion 8). Where the two skills say the supervisor lifts a parked phase for "an answered owner
   question", say "an answered or defaulted owner question". Change nothing else there. Run `npm run build:skills`.

## Tests (extend the owning proofs)

- `tests/portfolio.rs`, the fast-plan widen test: an existing directory, a missing extensionless path and the project
  config file are refused; an existing extensionless file is accepted.
- `plan-contract-check.test.mjs`, the small-rule test: the same directory and extensionless cases.
- `tests/fast_lane.rs`: a title with a backslash and a quote reads back equal.
- `supervision_verbs.rs`: `supervisor widen` on a `lane: fast` plan answers `fast-lane-not-small` and leaves no pending
  widen and no changed `plan.md`.
- `KeeperPlayers::answered` is true for a defaulted question and false for an open one. It is private to
  `supervision.rs`; put the case in that file's own `mod tests`, through the real questions store.

Each new case must fail without its fix; the `answered` case must fail when `State::Defaulted` is removed there. Say in
the summary which of these you confirmed. Do not weaken or delete any existing assertion.

## Verify

- `cargo test -p fgos-supervision --test portfolio --test fast_lane`
- `cargo test -p fgos --test supervision_verbs`
- `cargo test -p fgos supervision`
- `node --test test/scripts/plan-contract-check.test.mjs`
- `cargo fmt --all --check`

If a command cannot run in the seat, say so with its error; do not work around it.

## Second unit: review findings

The first unit's edits are in the worktree, reviewed and kept. It ended blocked only because the shared build directory
of the seats held a library built by another worktree.

1. Judge the canonical entry. A footprint entry written by hand with a doubled slash or a space after the leading
   dot-slash is not matched against the guarded paths, the own-plan prefix or the directory rule, while the land uses
   its canonical form. Canonicalize each entry before judging it, in `fast_lane_not_small`
   (`fgos_write_scope::canonicalize`) and in `checkFastLane` (the same native write-scope door; do not write a second
   canonicalizer). An entry that cannot be canonicalized is refused. Keep the trailing-slash refusal. Remove the
   hand-made trimming this replaces.
2. Add these cases to the same two small-rule tests: the project config file, a path under `core/instructions/` and
   another plan's `plan.md`, each written in a non-canonical form, are refused by both sides.
3. Regenerate the skill copies with `npm run build:skills`.

Must pass in the seat: `cargo fmt --all --check`, `cargo test -p fgos-supervision --test portfolio --test fast_lane`,
`cargo check -p fgos --tests`. Anything that must build or link the `fgos` app (the `fgos` tests, the plan-check Node
test, `npm run build:skills`) may still fail on the shared build directory. Try each once. If it fails for that reason,
report the exact error and finish normally: the lead's release check proves those tests on the committed tip, and the
land regenerates the copies. A failure caused by this change is a real failure and must be fixed.

## Third unit: the two documents state the rule

The second review found no blocking problem. Two documents list the fast-lane rules and omit the new one:
`docs/platform/supervision/spec.md` (near line 193) and `core/skills/_shared/plan-contract.md` (near line 136).
In each, add to the existing list, in its own style, that a code path must name a concrete file: an existing directory,
a trailing slash, or a missing path whose last segment has no dot is refused, and entries are judged in canonical form.
Change nothing else. Do not regenerate any file: in a linked worktree that drops a section of `AGENTS.md`, and the land
regenerates the copies.
