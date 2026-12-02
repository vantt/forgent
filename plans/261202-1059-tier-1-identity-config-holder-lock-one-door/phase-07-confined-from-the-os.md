# Phase 7: Confined from the OS

Capability: `code:implement`. Wave 2, after phases 1 and 2. Row: `p-fimvrao5qk`.

## Inputs

- `plan.md` Outcome 6, criterion 7, and the Risks entry "OS confinement fact misjudges".
- The row under `plans/backlog/`.
- `packages/config/rust/src/session.rs` (header 1-20: the marker is information, not a security boundary;
  `CONFINED_MARKER`), and `src/config/facade.mjs` as phase 1 left it.
- `packages/identity/rust/src/proc_tree.rs` and `lib.rs` as phase 2 left them.
- The confined launch: `packages/process/rust/src/containment/linux.rs` and the agent-confinement spec
  (`docs/platform/agent-confinement/spec.md`), read only, for what a bwrap worker can observe (its own PID namespace,
  the parent chain).
- `docs/platform/identity/spec.md`, `docs/platform/config/spec.md`.

## Files it may write

`packages/identity/rust/src/**`, `packages/identity/rust/tests/**`, `packages/config/rust/src/session.rs`,
`src/config/facade.mjs`, `docs/platform/identity/spec.md`, `docs/platform/config/spec.md`,
`changelog.d/261202-1059-confined-from-the-os.md`, and its report.

## Steps

1. Add an identity function that judges confinement from the OS (for example a PID namespace other than the
   machine's, or a gate process in the parent chain). Say in the report which fact it reads and why it cannot be
   faked from inside the worker.
2. Make `session.rs` and the facade decide the session class from it. Delete the marker read on Linux. Where no OS
   fact exists (non-Linux), keep the marker only as a named fallback, written in the config spec.
3. One owning proof: a real bwrap worker that unsets `FGOS_CONFINED` is still classed confined, and an unconfined
   process is not. Skip the proof by name where bwrap is absent, the same way `containment_bwrap.rs` does.
4. Update both specs and write the changelog fragment.

## Verify

`cargo test -p fgos-identity -p fgos-config`; `node --test test/architecture.test.mjs`. Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
