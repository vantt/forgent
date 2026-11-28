# Release gate: why `npm test` failed 43 tests (ticket c-655558), causes and fixes

Branch `release-tests-43` (worktree `/home/vantt/projects/forgent-worktrees/release-tests-43`), not landed.

## Root causes

### 1. tmpfs user quota exhausted (EDQUOT, errno -122) -- explains about 40 of the 43
`/tmp` is a 16G tmpfs mounted `usrquota`. The quota is per user, over everything the user has on `/tmp`
(a probe write failed after about 1 GB more while `df` still showed 5.1G free). Evidence in the log
`c-655558-...log`: every failing test dies on `Disk quota exceeded` from `copyfile`, `write` or `git init`
(`fgctl-upgrade` P7/R3/red-team/download, `fgctl-init-download-sources`, `doc-health`, `help-routes`,
the dev-host/addon builder, `plan-contract-check`, `prepare-release`, `previous-release-tag` which die at
import in `process-tmp-root.mjs`, `confined run` tests, `mailbox-live-confined`). Two contributors:

a. Code defect, fixed: `test/scripts/mailbox-live-confined.test.mjs` `world()` copied the host binary
   (about 450 MB, debug build) into a fresh `mbx-confined-*` directory under `os.tmpdir()` for each of 11
   tests and never removed it, leaving removal to the runner's per-run root. A suite held ~5 GB of copies
   at once. Fix: `world(t)` registers `t.after` removal of its base. Peak footprint of that file went from
   ~5 GB to ~450 MB (sampled, 19/19 pass).
b. Environment, NOT fixed (outside the worktree): `/tmp/r/fgos-test-run-O6xa53` holds 5.9 GB left by the
   ticket killed at the 8G memory cap (c-1412130, 08:11). A killed runner never runs its cleanup, so each
   killed run leaks its whole per-run root into the quota. Proposed action, owner decision: remove that
   directory (no process uses it; `fuser`/`ps` showed none), and make the recipe clean its TMPDIR before a
   run, e.g. `rm -rf /tmp/r/fgos-test-run-*` when no `run-tests` runs, or point TMPDIR at `/var/tmp` (disk,
   no quota; fixtures already live there). `/tmp/fgos-test-run-Zm3td4` (2.5 GB) and other `/tmp` residue of
   the same user also count against the quota.

### 2. Stale per-machine projection ledger in the main checkout -- 1 test
`test/setup/instruction-projections.test.mjs` "tracked instruction projections are current": main's
`.fgos/installation/projections/ledger.json` is dated 2026-11-09 and its entry
`instruction:repo:*:AGENTS.md` is stale after the 11-27 instruction-unit change. The ledger is untracked
machine state; the test judges it only where it exists, so the gate goes red on the main checkout (not in a
linked worktree) after any rules change until `npm run build:skills` is rerun there. Environment fix, not
done here (main checkout is off limits): run `npm run build:skills` in main before the gate. Open: the
check could move out of `npm test` into doctor, per the install-setup-doctor gate (machine state belongs
to doctor); left for an owner decision, it is not a defect I could fix without removing a check.

### 3. `addon test builder` / `development host` / `fgos --help --json` -- EDQUOT symptoms
They fail at `cargo build`/`copyfile` into the quota-full tmp dir (cause 1); they pass in the full run
with the quota out of the way.

### 4. Main was briefly non-compiling at base eee829024
`apps/fgos/src/wiring/mailbox_verbs/typed_wake.rs` used `TypedWake::Typed/Refused(cause)` after
`6fcb359d9` changed the enum; fixed on main by `00c7708f5`. My branch merged main to pick that up. Not a
cause of the 43; noted because it breaks `cargo build -p fgos` (hence `npm test`) at that exact commit.

## What I verified

- Failing files rerun alone with `--test-concurrency=2`: `mailbox-live-confined` 19/19; `fgctl-upgrade` +
  `runner/loop` 113/113. `fgctl-*` tests also need the release artifacts that only the full run builds
  (`ensureReleaseArtifacts`); a filtered run fails them with "fgctl binary must exist".
- Full run `env -u FGOS_STATE_ROOT TMPDIR=<dir> npm test -- --test-concurrency=6` on the branch, with TMPDIR
  on `/var/tmp` because `/tmp/r` quota is still held by the leak in 1b: 6516 tests, 6480 pass, 8 fail,
  1 cancelled (was 43 failed of 6531). The 8 are load timeouts, none in the quota groups: machine load
  average was 12-15 from other sessions' gates. `loop.test.mjs` and `fgctl-upgrade.test.mjs` hit the 600 s
  file limit, and pass alone in 113/113; also `worktree-admin-multiprocess` (240 s), dev-host (two),
  `idleTimeoutMs`, `help-routes --help --json` (65 s), pr-gate (e2e event-seal lock timeout), and "two
  heads in two sandboxes" (all timing under load).
  An earlier full run (before main was merged) was invalid: it hit the main compile break and, in the
  attempt before, heavy load.

## Open

- Remove the 5.9 GB leak and decide the recipe's TMPDIR policy (cause 1b); run `npm run build:skills` in
  main (cause 2).
- The 8 load timeouts need a quiet machine (or fewer concurrent gates) to confirm green; each
  group passed in isolation.
- Idea (not done, RUL104): sweep `fgos-test-run-*` roots of dead runs at runner start; evidence: 1b.
