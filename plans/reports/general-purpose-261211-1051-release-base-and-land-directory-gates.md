# Release check base and land --paths directory gates (2026-12-11)

## Defect A: release check never reaches affected-only mode
- Cause: `release run` checks the trunk tip out and runs `scripts/test-affected.mjs run --base main` there; main is HEAD, so
  `collectChangedPaths` is empty and `plan()` answers "no change against main: the trunk tip itself" (full run).
  The recipe in `.fgos/config.yaml` hard-coded `--base main`.
- Spec/prior art: `docs/platform/git/spec.md` (2026-12-10 entry) and the how-to say a clean trunk-tip checkout runs full; the
  release record `.fgos/runtime/release/state.json` `released` (read by `ReleasePorts::released_commit`) is the previous release.
- Fix: `packages/session-host/rust/src/release.rs` `run_checks` passes `FGOS_RELEASE_BASE=<released commit>` to each check
  (only when a release is on record). `test-affected.mjs` `parseArgs` defaults `--base` to it (explicit `--base` wins, else main);
  recipe drops `--base main`. No record or unresolvable base still runs full. `release check --worktree` unchanged.
- Proofs: Rust `the_checks_carry_the_commit_the_last_release_recorded_as_their_base_and_none_without_a_record`;
  Node `a release run measures the change against the commit the last release put in place...` (real git repo: main vs tip is
  empty, released commit gives the changed file, unknown base errors).
- Impact (GitNexus): `run_checks` LOW, single caller `steps`.

## Defect B: land --paths <dir> runs no gate
- Cause: `paths_commit` handed `run_gates` the raw `--paths` entries; a gate `when` glob matches file paths, never the directory.
  Reproduced by failing test (`gates_run` empty).
- Fix: `land.rs` `paths_commit` adds to the gated set every changed file matched by the entries (same
  `matches_any_including_store` loop that already separated own files from other dirt). No gate added.
- Proof: `a_paths_land_naming_a_directory_runs_the_gates_its_changed_files_would_trigger_by_name` in
  `packages/supervision/rust/tests/land.rs` (directory and explicit files give identical `gates_run`; unnamed dirt does not gate).
- Impact: `paths_commit` LOW, callers `paths_attempt` / `land_paths`.

Docs: run-supervisor spec s16, supervision spec s8, fast-test how-to, changelog.d fragment.
