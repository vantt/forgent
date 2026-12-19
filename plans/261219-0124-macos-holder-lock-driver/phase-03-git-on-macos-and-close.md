# Phase 3: Move Git to the exchange, run Git on macOS, close

Parked: depends on phase 1, parked on the propose test-scan rule (row p-l7tqnmzss3); lifts: q-dq7ehjecvj

Capability: `code:debug`. Wave 3, after phase 2, in the same plan-branch worktree.

## Inputs

- `plan.md`: criteria 5, 6 and 8.
- `packages/git/rust/src/native_lock.rs`: `exchange`, the `cfg(target_os = "linux")` guard in `quarantine_owned_artifact`
  and the `cfg(not(linux))` rename fallback.
- `.github/workflows/ci.yml`, job `cross-os-macos` and the comment above its crate list; the bullet **CI legs are
  advisory** of `docs/platform/packaging-distribution/spec.md`.
- `plans/261217-2007-macos-git-wal-port/reports/lead-261218-1427-closing-report.md`: the 41 failures and their one cause.
- `changelog.d/README.md`.

## Files it may write

`packages/git/rust/src/native_lock.rs`, `packages/git/contracts/mutation-census.v1.json` (regenerated, never by hand),
`.github/workflows/holder-lock-cross-platform.yml` (steps), `.github/workflows/ci.yml`, `docs/platform/git/spec.md`,
`docs/platform/packaging-distribution/spec.md`, `changelog.d/261219-0124-macos-holder-lock.md` (new), and this plan's `reports/`.

## Steps

1. In `native_lock.rs` delete the private `exchange` and call `fgos_durable_file::exchange_paths` instead. Compile the
   guard-directory branch for Linux and macOS and delete the `cfg(not(linux))` plain-rename fallback for macOS; the
   existing handling of `ENOSYS`/`EINVAL`/`EOPNOTSUPP` (a filesystem that cannot exchange) stays and applies to macOS too.
   Compile the restore-by-exchange branch for macOS the same way. Its Linux-only tests become Linux and macOS.
2. Add the macOS job step `fgos-git tests`: run `cargo test --locked -p fgos-git --no-fail-fast` into a log, print it,
   and fail if the log contains `borrow-unsupported` or `publication-borrow-unavailable`. Other failures are printed and
   read in step 3.
3. Push and read the run (`gh run view <id> --log`). For each failing `fgos-git` test, find the cause from the log
   before changing anything. Fix causes that belong to this plan (a missing macOS branch in `native_lock.rs`, the guard
   directory, a `cfg` that still says Linux). For a cause that belongs to another row, match it to that row or open one
   with `fgos backlog add --input -`. Never ignore a test on macOS and never loosen a check to make one pass.
4. In `ci.yml` job `cross-os-macos`: delete `fgos-git` and `fgos-holder-lock` from the exclude list if every test of the
   crate passed on the macOS run; otherwise keep the failing one and rewrite the comment to name each remaining cause and
   its row. Either way correct the comment that says the lock has no macOS driver. Make the macOS list in the packaging
   spec say the same.
5. Update `docs/platform/git/spec.md`: section 5 "macOS: the Git journal" (the fence limit sentence, now that borrow and
   exchange work; say what still blocks `git-fence-missing`, with its row), the line that says `holders()` is `unlistable`
   on macOS (section 11), and a dated decision entry. Write the changelog fragment: Git borrowed locks and the workflow
   advance lock work on macOS.
6. Run `verify.regenerate.run` from `.fgos/config.yaml` (regenerates the census), then run the pre-land steps of
   `domains/coding/AGENTS.md` on the plan branch. A rebase that changes code needs a new macOS run.
7. Write the closing report in `reports/`: the run id and commit for criteria 1 to 6, the failures by cause and row, and
   whether criterion 8 was met or is debt (a `## Named debt` heading, one item per debt, each naming its row).

## Verify

```bash
cargo test -p fgos-git
cargo check --locked -p fgos-git --all-targets --target aarch64-apple-darwin
cargo check --locked -p fgos-git --all-targets --target x86_64-pc-windows-msvc
node --test test/repo/ci-workflow-advisory-legs.test.mjs
fgos coding test run --base <branch point>
fgos release check --worktree <path>
```

Pass condition: Linux and the cross-checks green; in a macOS run whose commit holds the landed code, step `fgos-git tests`
succeeded and the `case_state` tests of criterion 4 passed; the closing gate shows no new red against the branch point.

## Rollback

Before the land, revert the phase's commits on the plan branch. After it, revert the land commit.
