# Closing report: landing-load-dirty-main

Lead `head:lead-forgent-261129-0800-landin-73b87`, 2026-11-29. All seven phases are done and all six acceptance
criteria pass on the green full gate (`c-243624`, tip `3b3b55e744`): [integration.md](integration.md).

## What landed

| Phase | Land commit | Behaviour |
|---|---|---|
| 5 | `c147187bae` | `fgctl upgrade --from <local build>` keeps `.fgos/distribution.json` byte-identical (also when absent) and records the release in the activation |
| 1 | `eb83d2cb7d` | an unknown push outcome is settled by one remote read: delivered or rolled back; only an unreachable remote stays for `fgos git recover`; a delivered land publishes even if closing its push record fails (`pushRecordWarning`) |
| 4 | `d88893341f` | catch-up refuses a dirty tracked `.fgos/` file before main's ref moves; untracked store bytes never refuse |
| 6 | `d5d9b255ed` | each mutation run builds in its own directory outside every worktree target and removes it; no lock |
| 2 | `fda5b2ddf1` | catch-up settles a pending Land chain of a writer Identity proves dead, under the destination's merge slot |
| 3 | `c0d1a18aa5` | each land frees finished candidates earlier lands left (own writer or proven dead), best-effort; retained pins read through the one ref reader |
| 7 | `1ef1910935`, `3b3b55e744` | the fgctl activation-fence test follows D5 (init uses `--override-pin`); unused import removed |

Every phase was reviewed by an independent reviewer and every accepted finding rechecked.

## Next step (supervisor)

Run `fgos release run` so the activated release carries the new land door and the local-build upgrade (plan host
step; raised as an event).

## Cleanup

- Worktrees for the supervisor to remove (`fgos worktree remove --delivered-to main`, or by hand rule where delivery
  is through a carry): `forgent-worktrees/261129-0800-landing-load-dirty-main-p07-gate2` (clean, on main);
  `…-p02` (clean; its change landed through `…-p02-r2`, so its tip is not an ancestor of main);
  `…-p06-r2` (two uncommitted files, superseded: the same change landed through `…-p06-r3`). The release-check
  checkout `forgent-worktrees/release-check-chk-c-227000-1795934376636` was kept by the check (its removal failed).
- Main-checkout housekeeping for the owner, as one item (from the plan's Cleanup; no door runs these): move the
  `permissions.allow` block of tracked `.claude/settings.json` into the ignored `.claude/settings.local.json`, then,
  once the release above is active, restore `.fgos/distribution.json` to main's version
  (`git -C <main checkout> restore .claude/settings.json .fgos/distribution.json`).

## Named debt (for the secretary to open as backlog rows)

1. The land port carries Identity's liveness proof as a defaulted `CommandRunner::writer_is_dead`; a `LandPorts`
   field is the cleaner port. Moving it also makes session-write publish lands
   (`apps/fgos/src/wiring/session_write_publish.rs`, which passes `ShellRunner`) settle a dead writer's chain; today
   they still refuse on it. Not done: that file is outside this plan's footprint and a confined lead cannot widen.
2. `catch_up_main_checkout` stays as a never-dead wrapper only for `packages/git/rust/tests/pending_op_liveness.rs`
   (outside the footprint); move that caller and delete the wrapper (L10).
3. The supervision land tests install a `git` shim through a process-wide `PATH` because the git driver caches the
   `git` program in a `OnceLock` (`packages/git/rust/src/driver.rs`); a per-test seam would remove the shared state.
4. A release still rewrites the pin: the release recipe's `apply` is bare `fgctl upgrade`, which pins the latest
   tagged release, so `.fgos/distribution.json` can still move to a new tag after `fgos release run`. Doctor's fix
   text in `packages/distribution/rust/src/release_rows.rs:734` still says "commit the moved pin".
5. Per-chain journal causes of the 15 retained chains are unreadable through any `fgos` verb (status gives journal
   totals only); see [f18-retained-land-chains.md](f18-retained-land-chains.md).

## Findings about the platform (seen while running this plan)

- Provider: gemini quota exhausted (429, resets in about 101 h); the deepseek fallback stops on `output-limit` for
  phases of this size. Units ran on claude by soft preference.
- Runner: files dirty before a unit starts are excluded from its attribution, so a unit can never commit edits a
  stopped or crashed run left behind. Three phases had to be carried into fresh worktrees by patch.
- `fgos run --sync <ref>` through the request route: with a prompt the unit records `syncBase: null`; without a prompt
  it refuses `bad-args: run takes one prompt`. Branches that main moved under had to be carried by patch.
- The request door serves one request per role at a time (`busy`), and `fgos request result` without an id fails
  `verb-failed` once the ticket list is long.
- A confined lead cannot run `fgos supervisor widen` (`.fgos/locks` read-only), nor `fgos git status --json` (times
  out); the supervisor ran both for this plan.
- Full gates run concurrently by several leads time out `npm test` and once crashed the linker; serializing release
  checks would avoid wasted 40-minute runs.
- In a unit sandbox the fgctl process scan answers `unavailable`, so `git_wal_activation_gate` skips its main path
  there; a worker's green run of that file proves little.

## Unresolved questions

None for the owner from this plan.
