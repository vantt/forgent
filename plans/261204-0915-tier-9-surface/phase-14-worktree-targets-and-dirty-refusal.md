# Phase 14: Closed-lane cargo targets are reaped through one verb; a dirty refusal keeps its name

Parked: reviewed and ready on branch tier-9-surface/p14; its land is refused land-abandoned-writer-mismatch until the old Land chains of writer 711df800 are settled; lifts: q-darpvjfviw

Capability: `code:implement`. Wave 2, after phase 7 (both write `command-registry.mjs` and the generated manifest;
phase 10 follows this one for the same reason). Rows: `p-ces4w7vbsi` (added 2026-12-04: the owner's agreement at
11:32 lifts its "owner pick"), `p-blcw4nn6pl` (added 2026-12-04).

## Inputs

- `plan.md` Outcome 13, criteria 15 and 16; the rows' Done-when.
- `fgos_git::LAND_CARGO_TARGET` (`packages/git/rust/src/lib.rs`, used by `packages/supervision/rust/src/land.rs` near
  1282 and `packages/run-supervisor/rust/src/head_request.rs` near 2220): the one target kept.
- Today's targets: `/home/vantt/projects/forgent-worktrees/targets/` (30+ per-lane directories) and the `*-target`
  and `devhost-target` directories beside the worktrees; the registered worktrees (`git worktree list`, through the Git
  door the `worktree` verb already uses).
- The process facts door (`packages/process`) for "a process uses this directory".
- `apps/fgos/src/wiring/worktree.rs` near 243-248 (`refusal_of` turns every failure into `unexpected`);
  `apps/fgos/src/wiring/supervision.rs` near 3453 (`worktree_removal_refusal_code`, the land path's mapping; read
  only, phase 10 writes that file); `packages/session-host/rust/src/forwarder.rs` near 595-600 (the
  `host-output-unreadable` fallback; read only).
- The `worktree` verb's route and help (`apps/fgos/src/routing.rs`, `src/cli/command-registry.mjs`); the nearest earlier
  commit that added a subcommand to a host verb (`git log -S` on a sibling subcommand) for the wiring set.
- The rule `destructive-cleanup` (AGENTS.md): no hand-rolled deletion.

## Files it may write

`packages/distribution/rust/src/targets.rs` (new Rust module), `packages/distribution/rust/src/lib.rs`,
`packages/distribution/rust/tests/targets.rs`, `apps/fgos/src/wiring/worktree.rs`, `apps/fgos/src/routing.rs`,
`src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json` (regenerated), its report.

## Steps

1. `targets.rs`: list the cargo target directories this project created, each with its lane or worktree (or none) and
   whether a process uses it. Reap removes a target only when its lane has no registered worktree and no process uses
   it, by running `cargo clean --target-dir <dir>`, never a hand delete; the land target is kept, and trimmed only
   when no build runs. Tests: a closed-lane target removed; a target in use refused; the land target kept.
2. Wire `fgos worktree targets` (read) and `fgos worktree targets --reap` (write) in the host; regenerate the manifest.
3. `refusal_of` reuses the land path's refusal mapping (move it to one place both call, do not copy it) so a dirty
   worktree answers `worktree-dirty-preserved`. First reproduce which site prints `host-output-unreadable`; if it is
   the forwarder (session-host), say so in the report and fix only the host side here.

## Verify

`cargo test -p fgos-distribution --test targets`, `cargo test -p fgos worktree`, the manifest drift check in `npm
test`. Pass condition: criterion 15.

## Rollback

Revert the phase's merge commit. A target already reaped is rebuilt by the next build.
