# Phase 14 report: closed-lane cargo targets and the dirty-worktree refusal name

## Done

- `packages/distribution/rust/src/targets.rs` (new): `list` finds `<worktrees>/targets/<lane>`, `<worktrees>/<lane>-target`
  and the land target (`fgos_git::LAND_CARGO_TARGET`), each with its lane, whether a registered worktree carries the lane
  (a name containing the other counts, so doubt keeps the target), and whether a process uses it. `reap` removes only a
  closed, unused lane target, through a `clean` callback that the host binds to `cargo clean --target-dir <dir>`; the land
  target is always kept. `in_use_by_process` asks the process facts door (`fgos_process::facts::file_users`) about the
  directory and the `.cargo-lock` of each profile under it; an unreadable process list counts as in use.
- `packages/distribution/rust/tests/targets.rs`: closed-lane target removed, target in use refused, land target kept,
  failed clean reported. `cargo test -p fgos-distribution --test targets`: 3 passed.
- `fgos worktree targets` (read) and `fgos worktree targets --reap` (write) in `apps/fgos/src/wiring/worktree.rs`; it
  rides the `worktree.remove` operation (no new descriptor). `--reap` refuses when no linked worktree could be listed
  (a failed listing names nothing and would make every lane look closed). `fgos worktree targets --json` on this
  machine lists the land target and `devhost-target`; no reap was run (criterion 16 is debt-ok, after activation).
- Registry entry and help in `src/cli/command-registry.mjs`; `command-manifest.json` regenerated with
  `node scripts/export-command-selectors.mjs`.
- `refusal_of` now gives a non-lock failure whose whole message is a machine code the form `code: sentence`, using the
  mapping `worktree_removal_refusal_code` (moved into `worktree.rs`, public). Tests in `worktree.rs` show a dirty
  worktree's refusal leads with `worktree-dirty-preserved`, a held lock stays `lock-timeout`, and a codeless refusal
  keeps its text.

## Where `host-output-unreadable` is printed

The session forwarder (`packages/session-host/rust/src/forwarder.rs` ~595-600): the host printed `fgos: worktree-dirty-preserved`
with no `code: message` split, so the forwarder found no code. Fixed on the host side only (the printed line now carries
`worktree-dirty-preserved: ...`); the forwarder is untouched.

## Needs writes outside the scope (not done)

1. `packages/host-runtime/contracts/command-routes.json`: generated, needs `targets: [dir, json, help, reap]` under the
   `worktree` `subcommand_flags`. Without it `npm test` route drift fails and `--reap` is refused as an unknown flag.
   Generated content: `node scripts/export-command-selectors.mjs` (the copy I produced is `command-routes.generated.json`
   in the assignment outbox).
2. `apps/fgos/src/wiring/supervision.rs` (phase 10 owns it): delete its copy of `worktree_removal_refusal_code` and
   `is_machine_code`, call `super::worktree::worktree_removal_refusal_code` and move its mapping test beside the one in
   `worktree.rs`. Until then two copies exist; both give the same answers.

## Not run / pre-existing

- `cargo test -p fgos worktree`: the unit tests and the `cli_tests` worktree tests pass. Integration test
  `tests/authority.rs::authority_render_in_linked_worktree_with_dir_main_renders_the_worktree_and_leaves_main_unchanged`
  fails (docs render comparison); it does not touch this change.
- `npm test` manifest drift check not run to green: routes file pending (item 1).
