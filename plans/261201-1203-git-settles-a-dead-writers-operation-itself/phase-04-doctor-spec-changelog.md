# Phase 4: Doctor pointer, spec, changelog

Capability: `code:implement`. Wave 3, after phases 1 and 3.

## Inputs

- `plan.md` Outcome 5 and criteria 6 and 8.
- `apps/fgos/src/wiring/doctor/git.rs` (the `git-operation-journal` row), `packages/distribution/contracts/doctor-registry.v1.json`,
  the golden `packages/distribution/rust/tests/goldens/doctor-base-release.json`, and the doctor case in
  `apps/fgos/tests/cli_tests.rs`.
- Install/setup/doctor gate (AGENTS.md): doctor may carry one read-only pointer row; it warns, never repairs.
- `docs/platform/git/spec.md`: about 123 (catch-up and lock semantics), 199-201 (recover proof and
  `--confirm-writer-dead`), 573 (`wal.active` fails closed). `changelog.d/README.md`. Documentation write door:
  `fgos doc locate`, grow the unit.

## Files it may write

`apps/fgos/src/wiring/doctor/git.rs`, `apps/fgos/tests/cli_tests.rs`,
`packages/distribution/contracts/doctor-registry.v1.json`,
`packages/distribution/rust/tests/goldens/doctor-base-release.json`, `docs/platform/git/spec.md`,
`changelog.d/261201-1203-git-settles-dead-writer.md`.

## Steps

1. In the `git-operation-journal` row, list each pending chain of another writer that `writer_proven_dead` cannot
   decide (no process facts, writer unknown to Identity) as a warning naming the operation id, the writer and the one
   owner argv `fgos git recover --confirm-writer-dead <writer>`. No fix is registered.
2. Update the registry row text and the golden, and add the doctor test case.
3. Git spec: the recorded writer process, the one proof, and settle-on-meet at publication, ref admission and land
   catch-up; `--confirm-writer-dead` stays for legacy chains.
4. Changelog fragment (user-visible: event-store writes and lands no longer stall on a dead writer's operation).

## Verify

`cargo test -p fgos --test cli_tests` and the distribution golden test pass; the doc checks of `npm test` pass. Pass
condition: criteria 6 and 8.

## Rollback

Revert the phase's merge commit.
