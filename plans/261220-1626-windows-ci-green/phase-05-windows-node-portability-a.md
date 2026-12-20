# Phase 5: Node suite portability: setup, hooks, docs, scripts

Capability: `code:implement`. Wave 2 (after phases 1 to 4: it owns trees they also edit).

## Inputs

- `plan.md` criterion 2; `reports/measurement.md` groups "ESM import of a bare path", "CRLF checkout drift", "Test and
  fixture portability" for the files listed in the footprint.
- `packages/distribution/rust/src/agent_hooks.rs` (generates the omp and pi extensions), `.gitattributes`,
  `scripts/project-agents.mjs`, `scripts/install-git-hooks.mjs`, `scripts/prepare-release.mjs`, `scripts/doc-health.mjs`,
  `scripts/build-domain-registry.mjs`.
- The red files: `test/setup/**` (agent-hooks 15, instruction-projections, outside-labels, checks-doctor-config,
  doctor-registry, others), `test/scripts/**` (project-agents, install-git-hooks, doc-health, prepare-release,
  build-domain-registry, test-dep-recorder, run-rust-dev-host-staging, test-git-config-guard), `test/docs/**`,
  `test/e2e/root-file-guard-hook.test.mjs`, `test/plugins/terminal-skill-attach.test.mjs`, `test/githooks/**`,
  `test/architecture.test.mjs`.

## Files it may write

`test/setup/**`, `test/docs/**`, `test/githooks/**`, `test/e2e/**`, `test/plugins/**`, `test/architecture.test.mjs`,
`test/scripts/**`, `scripts/**`,
`packages/distribution/**`, `.gitattributes`, and `plans/261220-1626-windows-ci-green/reports/**`.

## Steps

1. Generated extensions import a bare `C:\...` path: the generator must write a `file://` URL (`pathToFileURL`); fix in
   `agent_hooks.rs` and prove with its crate test and the Node cases.
2. CRLF: decide in one place how a Windows checkout keeps committed generated text byte-identical (a `.gitattributes`
   rule `text eol=lf` for the generated and doctrine files, or a reader that normalizes) and apply it; the runner's
   checkout step stays as is. The root-file rules in `packages/convention/contracts/convention.rules.v1.json` govern a
   change to the repository root: `.gitattributes` already exists, so only its content changes.
3. Fixtures: replace `/tmp`, `/usr/bin/git`, `D:\D:` doubled drives and executables-by-shebang (`spawnSync x.mjs`) with
   the platform's own forms in test helpers and in the production code that built the wrong path, whichever is wrong.
   A test that exercises POSIX file modes asserts the Windows ACL equivalent or is named in a Windows gap helper with the
   cause and a row; it is never silently skipped.
4. Doctor registry rows named by phases 1 and 2 (`config-platform-unsupported`, `event-store-lock-dirs`): apply the rows
   those phases recorded, after they land.
5. Prove on a Windows scratch run: the files of the footprint, and `cargo test -p fgos-distribution`.

## Validation

Windows scratch run: the files above and `cargo test -p fgos-distribution` green. Linux and macOS: unchanged.

## Risk and rollback

A `.gitattributes` change alters every Windows checkout; Linux bytes do not change (they are already LF). One revert per
commit.
