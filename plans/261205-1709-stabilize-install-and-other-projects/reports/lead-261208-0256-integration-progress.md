# Lead progress: integration of phases 1-5 (2026-12-08 02:56 +07)

Status: phases 1-5 are implemented, reviewed and merged on one integration branch,
`stabilize-install-and-other-projects/w1` (worktree
`/home/vantt/projects/forgent-worktrees/261205-1709-stabilize-install-and-other-projects-w1`, tip `d45810653b`).
Release check ticket `c-36363-1796667195912` is running on that tip. Nothing has landed on main yet.

## How the run changed from the plan, and why

- **Workers cannot build.** The shared cargo target is read-only in a worker sandbox and in the lead's own, and three
  parallel builds OOM-killed one worker (`rust-lld`, cgroup memcg, 2026-12-08 00:14). The phase units were written
  without compiling. The first integration release check (`c-24200-1796664704239`, tip `1b705862ee`) was red on one
  compile error (`apps/fgos/src/wiring/doctor/git.rs:752`).
- **One integration branch, landed once.** All five phase branches were merged into `w1` with `fgos run --sync`. One
  unit there built with its own `--target-dir .fgos/runtime/tmp/cargo-target -j 4` and fixed compile and test failures
  (`9f7d54e0f4`); a follow-up (`d45810653b`) made a hook fix report `changed` only when it wrote a file. `w1` lands as
  one branch after a green check; every phase branch tip is contained in it.
- **Remaining unit-level failures are reported as sandbox-only**: 7 `wiring::doctor::confinement` tests and 5
  `assignment_runner` end-to-end tests (no user systemd bus in the sandbox). The release check decides.

## Footprint widened (all landed by `fgos supervisor widen`)

- Phase 1, criterion 1: the packaging spec, `setup-doctor-registry.md`, and the install how-to (doc rows for the new
  doctor row).
- Phase 2, criterion 2: `apps/fgos/src/wiring/broad_root.rs`.
- Phase 3, criterion 3: `src/cli/command-registry.mjs`, `command-routes.json`, `command-manifest.json` (`--dry-run`
  was refused as an unknown flag), `packages/config/rust/src/repair.rs`, `doctor/git.rs`, `doctor/config.rs`,
  `doctor/packaging.rs` (config and git-refspec fixes rewrote files with no backup).
- Phase 4, criterion 4: the same three docs and `doctor/mod.rs` (dry run names the duplicate-hook fix's files).

## Review dispositions (independent reviewer per phase)

- Phase 1: accepted that the global-only `watcher.enabled` key moves to the run's global config, a wiring test in
  `mailbox.rs`, the doc rows, a warning (not fail) severity, and removing the Unix-only gate from the remaining
  portable tests. Deferred: a temporarily unmounted project directory counts as gone (named debt). Moved to phase 2: the
  24 concurrent `fgctl init` spawns now pin timers.
- Phase 3: accepted all four blocking findings (`--dry-run` registered, backups for config and git rewrites, tests in
  `mod.rs`, Windows `cfg(unix)` placement). Rejected backups for `project-fgos-launcher` and `bin-discovery-cache`:
  they write fgOS-generated files; the spec names them exempt.
- Phase 4: accepted the wiring test in `packaging.rs` and the dry-run file listing.
- Phase 5: accepted the doc correction (a non-matching mounted entry is replaced, not merged), dedupe only `skipped`
  outcomes, and the `runner.executor` note only when a mounted id is in the shared family.
- Phase 2: accepted that the fresh-clone origin carries the machine-local `.fgos` ignore rules a real fgOS project
  carries; the shared broad-root guard moves to its own module with one owning test.

## Row statuses to write at close (each row's own done-when checked)

- Done: p-g3btj3bpqc, p-vhofak3qik, p-zoy4wbg5xx.
- Open, with progress: p-7lbid77g4g (clone activates with `--from`; without it waits on the pin's `releaseVersion`),
  p-68be2ae3 (dry run, backups, parse location done; minimal key-level edits and the Node rows remain),
  p-bssnrehp7e and p-7eb9e65b (fgOS side done: duplicates found, only fgOS copies removed, rule in the coexistence spec;
  `ak`'s re-adding, instruction-block duplicates and the either-order install test remain), p-lndtbwbjjl ((a) and (e)
  remain; (b) probe-session with a global override not verified), p-4vd4wcbl5d (Windows half).

## For the owner (closing report)

- The two duplicate `UserPromptSubmit` entries in tracked `.claude/settings.json` (`secret-output-guardrail.cjs`,
  `simplify-gate.cjs`) are not fgOS-owned (no fgOS marker); left for the owner.
- New gap found: `fgctl init` writes no ignore rules for machine-local `.fgos` paths into a new project, so a project
  that commits with `git add -A` carries its activation into clones. Candidate backlog row.

## Update 2026-12-08 12:28 +07

- `w1` merged main through `fgos run --sync main` (`73277f303e`). Main's stale-unit sweep (`ed79c236a9`) and this
  plan's stranded-timer row now share one judgement, `Scheduler::stale_units` (`a6a06326c8`).
- Review of the merge: no blocking finding. Accepted and fixed in `b4217ca26d`: docs now state the real rule (a marked
  unit whose project or binary is gone), the fix reports only units it actually removed, and test titles name one
  behaviour each. Deferred, named debt: an unreachable project path counts as gone. Rejected: the door count of 20
  (door-row test passes with it).
- Release check `c-3982-1796701163749` on `a6a06326c8`: red. Branch-caused: the fresh-clone test made a group-writable
  state directory (fixed in `b4217ca26d`); four help tests served a stale release-profile host (they pass 8 of 8 after
  a rebuild from this tree). Not branch-caused: `test/runner/loop.test.mjs` timed out at 600 s under load, the
  holder-lock init test hit an unreadable process in the scan, and five Rust mailbox signing tests failed with
  `ssh-keygen-missing` in the gate environment.
- Census regenerated in `cf7636ff01` (new tip). Two fix units were refused `lane-pool-full` (4 seats held) and one was
  blocked by the sandbox refusing `CARGO_TARGET_DIR`; `node --env-file` worked.
- Release checks `c-28824-1796707011783` and `c-29274-1796707524816` on `cf7636ff01` failed before testing:
  `check-checkout-failed: fgos worktree create: the host timed out`, while gate `c-1307704` of another session ran
  (load average 48-63). The second left the checkout `release-check-chk-c-29274-1796707524816` registered.
- Parked: rerun `fgos release check --worktree <w1>` once the other gate finishes, then land `w1`.

## Update 2026-12-08 14:55 +07

- `fgos run --sync main` on `w1` was refused (`merge-refused`): a 58-byte `.fgos/config.yaml` stub, skip-worktree, left
  in `w1` by an earlier unit at 12:04. Fresh worktree `w2` from the `w1` tip took the merge; the census was the only
  conflict and the worker resolved it, but the runner's commit failed (`commit-failed:git-error`,
  `unit-run-1796714110488-bc42e99b`), leaving `w2` with an uncommitted resolved merge. The land door regenerates the
  census (`land.regenerate`), so `w1` can land without that merge.
- Release check `c-7485-1796714346256` on `cf7636ff01`: red, none of it branch-caused. Cargo and the upgrade tests
  failed with ENOSPC (the disk went from 24 GB free to 7.1 GB during the gate); `loop.test.mjs` S11 and wgi-8 are
  load-flaky runner tests this branch does not touch.
- Phase 6 parked on disk space (event `dbed9a69c41a09c1`, owner question `q-bnunzqxgqo`). Next: rerun the check
  on `w1` with about 25 GB free, then `fgos land stabilize-install-and-other-projects/w1`.

## Update 2026-12-08 18:05 +07

- `w1` is on main: the supervisor landed it as `sup/w1-merge-main` (`cb2f0672fb`). The changelog fragment
  `changelog.d/261208-1100-stabilize-install-on-other-projects.md` and the six progress rows are on main; the three
  done rows (p-g3btj3bpqc, p-vhofak3qik, p-zoy4wbg5xx) were set back to `proposed` on main (`9157c5aff9`) until the plan
  closes; their done text is the `w1` version (`cf7636ff01`).
- Full gate on main's tip in worktree `261205-1709-stabilize-install-and-other-projects-p06`: release check
  `c-1960-1796725314399`, red. Cargo: ENOSPC and `ld` bus errors (disk went from 76 GB free at 17:21 to 6.4 GB). npm:
  the whole run timed out; one failure, `a claim holds neither main nor state while it creates the worktree`
  (`test/runner/claim-lock-window.test.mjs`), not touched by this plan. Not branch-caused.
- The check left its checkout `forgent-worktrees/release-check-chk-c-1960-1796725314399` (6.9 GB; `fgos worktree
  remove` exited 1); handed to the supervisor.
- Phase 6 parked again on disk space. On lift: rerun the check on the p06 worktree (`--sync main` first), then land the
  three rows `done`, phase 6 `done` and the plan `done` in one `fgos land --paths`.

## Update 2026-12-08 19:45 +07

- Disk park lifted by the supervisor (28 GB free). Two more full gates on the p06 tip `cb2f0672fb`, both red from load
  only. `c-1241-1796727982457`: cargo green, authority green; npm timed out with one failure, `8 processes adding
  worktrees for 20 rounds ...` (`test/runner/worktree-admin-multiprocess.test.mjs`, 240 s timeout; load 25+, disk down
  to 5.1 GB, raised as event `d1a556aca4fbbcea`). `c-3860-1796730928897`: load average up to 157, disk down to 1.2 GB;
  npm timed out with five timing tests failing (worktree multiprocess, dev consumers with distinct Cargo targets, two
  orphan login-copy sweeps, the m-edit-1 mutant worktree) and cargo with `the_hard_ceiling_is_enforced_with_no_supervisor_left`.
  None of those tests is in this plan's footprint.
- None of the failing tests is listed in plan 261208-1033's phases; they are in its outcome (every test that fails only
  under full-suite load). Phase 6 parked on that plan or a quiet window; a fourth run under the same load is not useful.
- On lift: rerun `fgos release check --worktree <p06>`; if green, land the three rows `done`, phase 6 `done` and the plan
  `done` in one `fgos land --paths`.
