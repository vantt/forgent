# Phase 9: a confined launch's private /tmp lives on disk, not in RAM

## Inputs

- Backlog row `p-7svdtjfsij`. The owner chose option A in chat with the main session on 2026-12-13 22:30: fix
  it as a phase of this plan.
- Live evidence, 2026-12-13:
  - The fast-lane lead's private `/tmp` held 13 GB after about 7 hours. After a restart it held 6 GB again after
    1.5 hours.
  - The 6 GB was a cargo target the lead had put in its Claude Code scratchpad (`/tmp/claude-1000/<project>/<session>/scratchpad/tgt-p03`).
  - The host had swap full and about 1 GB of memory available. Heads, lands and tests stalled.
- Cause:
  - Every bwrap launch mounts `--tmpfs /tmp` (`packages/execution/engine/src/confinement/driver/bwrap.rs`, in
    `prepare_inner`). A tmpfs is RAM plus swap.
  - The agent CLI keeps its scratchpad, its task outputs and anything a model writes "to a temp dir" under `/tmp`.
  - On this host the default confinement temp root (`resolve_confinement_temp_root(std::env::temp_dir())`,
    `cleanup/marker.rs`) is itself under the host's `/tmp`, which is also a tmpfs (16 GB).
- Prior art to reuse:
  - The `allocation: "temporary"` path in `bwrap.rs` (`materialize`) already creates an owner-only per-dispatch
    directory (`self.homes.ensure_private_dir`).
  - That path writes an ownership or attempt marker and pushes the directory to `allocated`.
  - `cleanup_prepared` removes it when the dispatch settles, and the orphan sweep (`cleanup/orphans.rs`) finds
    leftovers under the temp roots.
  - The private home is built this way. The existing `backendConfig.tempRoot` key already moves that root.
- Trust: no access widens. The directory is created per dispatch with mode 0700, is mounted only into that one
  sandbox at `/tmp`, and is removed at settle exactly as the private home is. What changes is the medium (disk instead
  of RAM) and that a crashed launch leaves its `/tmp` on disk until the orphan sweep, as a crashed home already does.

## Footprint

- `packages/execution/engine/src/confinement/driver/bwrap.rs`
- `packages/execution/engine/src/confinement/cleanup/marker.rs`
- `packages/execution/engine/src/confinement/cleanup/orphans.rs`
- `packages/execution/engine/src/confinement/request/launch.rs` (added 2026-12-13 22:55: an attempt launch's directories are removed by `finalize-home` from the finalization record, which `bind_plan_resources` builds from plan resources only; every path in `prepared.allocated_paths` that is not already a plan resource gets the same `temporary-directory` entry, `resourceId: "private-tmp"`)
- `packages/execution/engine/src/confinement/cleanup/mod.rs` (added at implementation: one re-export, `default_private_tmp_root`, so the driver reaches the disk root `marker.rs` owns; `marker` is a private module)
- `packages/execution/contracts/confinement-driver/bwrap.v1.json` (added at implementation: the fixed corpus `confinement_driver.rs` owns pins the prepared argv, so its base `--tmpfs /tmp` becomes the bind and five launch digests follow)
- `packages/execution/engine/tests/confinement_driver.rs`
- `packages/execution/engine/tests/confinement_cleanup.rs`
- `src/session-host/head-start.mjs`
- `docs/platform/agent-confinement/spec.md`

## Steps

1. **Bind a per-dispatch directory at `/tmp`.**
   - Replace the base `--tmpfs /tmp` in `bwrap.rs` with `--bind <root>/<dispatchId>/tmp /tmp`.
   - Create the directory through the same `ensure_private_dir` and marker calls the `temporary` allocation uses:
     an attempt marker for an attempt launch, otherwise an ownership marker.
   - Push it to `allocated`. `cleanup_prepared` removes it for a plain dispatch. For an attempt launch, `bind_plan_resources` (`request/launch.rs`) adds it to the finalization record, so `finalize-home` removes it. Without that, an attempt's `/tmp` would stay on disk forever, because the orphan sweep skips attempt markers by design.
   - Keep the later binds that put the run directory and the gate binary back under `/tmp`. They must come after the
     new bind.
   - Leave the `--tmpfs` masks over hidden roots as they are. They are empty and cost no memory.
2. **Put the root on disk.**
   - `<root>` is the backend's `tempRoot` when one is configured.
   - Otherwise it is a default that is on disk even when the host's `/tmp` is a tmpfs: under the user's cache
     directory (`$XDG_CACHE_HOME`, else `~/.cache`), using the existing `fgos-confinement` naming and the per-uid
     rule in `resolve_confinement_temp_root`.
   - Add no new config key.
   - Make the orphan sweep's default roots include that disk root, so a crashed launch's directory is still found.
3. **Keep the private-home root where it is** unless sharing the root is the smaller change. If you move it, say so in
   the commit.
4. **Update the comment** at `src/session-host/head-start.mjs` (the `TMPDIR: '/tmp'` line). It must say that `/tmp` is
   the launch's own disk-backed directory.
5. **Spec.** In `docs/platform/agent-confinement/spec.md`, state the fact once, where the sandbox's mounts are
   described: a launch's `/tmp` is a private per-dispatch directory on disk, removed at settle.
6. **Tests.** Extend the owning proofs; do not add a new file.
   - In `tests/confinement_driver.rs`, the prepared argv binds an owner-only per-dispatch directory at `/tmp` and
     contains no `--tmpfs /tmp`, and the directory is in the allocated paths.
   - In `tests/confinement_cleanup.rs`, settling the dispatch removes that directory, and the orphan sweep finds one
     left by a crash.
   - Retire or adjust any assertion that expected `--tmpfs /tmp` in the launch argv. The cleanup probes in
     `cleanup/probes/*.rs` build their own bwrap argv and stay as they are.

## Verify

```bash
cargo test -p fgos-execution-engine --test confinement_driver
cargo test -p fgos-execution-engine --test confinement_cleanup
cargo test -p fgos-execution-engine --lib confinement
cargo clippy -p fgos-execution-engine --no-deps -- -D warnings
```

Pass: green. Live check after activation: a fresh head's `/proc/<pid>/root/tmp` is on the disk filesystem (`stat -f`),
and the host's `Shmem` does not grow with the head's scratchpad. This check is a live-proof follow-up and does not hold
the phase.

## Rollback

Run `git revert` on the phase commit. Directories already created on disk are removed by settle or by the orphan
sweep.
