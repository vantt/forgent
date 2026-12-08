# Phase 3: land --paths commits only named paths

Row: p-em5ihsb2mq. Capability: `code:implement`.

Order note: `packages/supervision/rust/src/land.rs`, its test and `docs/platform/supervision/spec.md` are also written by
`261208-1033` phase 5 and `261208-1153-land-gate-blockers-group1` phase 12 (other functions). Land after them when they
are already on main; otherwise the conflict is resolved at land. The `packages/git/rust/src/land.rs` of the umbrella
plan is a different file.

## Cause (proven in planning, re-confirm in step 1)
`paths_attempt` in `packages/supervision/rust/src/land.rs` calls `leftover_reports` (:3278 and its definition just below),
which, for every `plans/<dir>/plan.md` named in the land that turns `done`, adds every untracked file under
`plans/<dir>/reports/` to the committed set. It was added on purpose by `740e5e206d` and is why commit `068a7c1b80`
carried `reports/lead-261208-0212-confinement-land-blocked.md` and `reports/merge-resolutions/**` that nobody named.
`ScopedCommit::stage_paths` itself stages literally (`--literal-pathspecs`, NUL pathspec file), so the staging layer is correct.

## Inputs
- `packages/supervision/rust/src/land.rs` :3146-3330 (`land_paths`, `paths_attempt`, `leftover_reports`).
- `packages/supervision/rust/tests/land.rs` :272 (`paths` helper), :869 (named literal store file), and the test added by
  `740e5e206d` that covers leftover reports (`rg "reports" packages/supervision/rust/tests/land.rs`).
- `docs/platform/supervision/spec.md` section 4 "Lead to land" paragraph (the `--paths` rules), and the `fgos land --help` text.
- `plans/backlog/p-em5ihsb2mq-*.md`.

## Footprint
`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`, `docs/platform/supervision/spec.md`,
`changelog.d/261208-1813-release-land-no-false-fail-land-paths.md`.

## Steps
1. Run `impact` upstream on `leftover_reports` and `paths_attempt` (gate allowing) with an `rg` cross-check; confirm the
   only caller is `paths_attempt`, and that no spec sentence or skill tells leads the reports land by themselves
   (`rg "leftover|untracked.*reports" core/skills domains docs/platform/supervision`). If a skill does, name it in the
   phase report; its text edit is a separate row (outside this footprint).
2. Delete `leftover_reports` and its call in `paths_attempt` (the `writes` extension block). Do not add a flag. Door-written
   files (closed backlog rows, the regenerated index, settled widens) stay: they are the door's own, not unnamed siblings.
3. Retire the test that proves leftover reports land with the plan-done commit; replace it with the one owning proof of the
   opposite behaviour: a `--paths` land of `plans/p/plan.md` turning `done` while `plans/p/reports/note.md` and
   `plans/p/reports/sub/x.md` stay untracked; after the land both files are untracked (`git status --porcelain`) and not in
   the commit tree. A second assertion in the same test: naming `plans/p/reports/**` lands both. State in the report which
   test was retired and that the new one owns the behaviour.
4. Spec: in the `--paths` sentence of `docs/platform/supervision/spec.md` state that only the named paths (plus the door's
   own files) are committed, that a directory or glob lands what it matches only when named, and add one decision-history
   entry recording the retirement and its reason.
5. Changelog fragment (`- Changed:`): `fgos land --paths` no longer commits untracked files under a plan's `reports/`
   it was not given; name `plans/<dir>/reports/**` to land them.

## Verify
`cargo test -p fgos-supervision --test land paths` green. Pass: the new case passes and the other `--paths` cases are
unchanged.

## Rollback
`git revert` the phase commit.
