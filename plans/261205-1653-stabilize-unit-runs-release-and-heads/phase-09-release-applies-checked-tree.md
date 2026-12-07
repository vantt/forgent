# Phase 9: A release run applies the tree it checked; fgctl exit codes mean one thing

Scope note (2026-12-06, lead): handing the apply step the checked tree needs the protected `release.apply` recipe changed (`fgctl upgrade` takes only a staged release as source, and neither the project root nor the check checkout is one). Per this plan, that half stopped and went to the owner as `q-k3mfipgecd`, answered 2026-12-06: A, the release run stages the checked tree and `release.apply` takes it as `--from`. That runs as its own unit after phase 10 (both write `head_request.rs`); the recipe key change itself is the owner's argv (`fgos config patch`), since heads cannot patch protected keys. Until then the sourceless-upgrade refusal is not landed, because with today's recipe it would refuse every release run. The rest of this phase lands: fgctl usage exit 4, a not-ready fgctl rollback read as rolled back, the old-release refusal naming its next step.

Owner answer 2026-12-07: q-vvqehavlt2 A. The owner runs the hand activation of a release built from main, then sets release.stage with fgos config patch plans/261205-1653-stabilize-unit-runs-release-and-heads/reports/release-stage-patch.yaml (argv in reports/lead-261207-1055-closing.md). The live proof of p-qejablaj6w follows that.

Capability: `code:implement`. Rows: `p-qejablaj6w`, `p-xagoeec2i4`, `p-yfpixqfmdq`.

## Facts

- The release recipe's apply step is `fgctl upgrade` with no source; with none, `upgrade_workspace_resolving`
  (`packages/distribution/rust/src/init.rs`, about :1795) downloads GitHub's newest release, v0.1.0. The 2026-12-05
  00:31Z run did that (ticket `c-289331-1796430702291`). Its rollback (`fgctl repair`) activated, then exited 2 "not
  ready" (`InitError::NotReady`), and the release run reads exit 2 as `rollback-failed`.
- fgctl exit 2 means both usage (`EXIT_USAGE`, `apps/fgctl/src/help.rs:9`) and "activated but not ready";
  `packages/host-runtime/contracts/exit-codes.v1.json` gives usage 4.
- Activating a release older than the `git-wal-v1` addon is refused (`require_git_addon`,
  `packages/distribution/rust/src/verify.rs`, about :236) with no next step; option (a) of p-yfpixqfmdq is decided:
  keep refusing and name the step.
- The run is driven by `HostRelease::run` / `recipe_command` in `packages/run-supervisor/rust/src/head_request.rs` and
  `steps` / `run_checks` in `packages/session-host/rust/src/release.rs`. Upgrade from a local path keeps the pin
  (`dd43f091f2`).

## Files

`packages/distribution/rust/src/init.rs`, `verify.rs`, `release_rows.rs`, `apps/fgctl/src/help.rs`,
`apps/fgctl/tests/cli_surface.rs`, `apps/fgctl/tests/git_wal_activation_gate.rs`, `test/install/install-sh.test.mjs`,
`test/rust-host/fgctl-init-fixture.mjs`, `packages/session-host/rust/src/release.rs`,
`packages/session-host/rust/tests/release.rs`, `packages/run-supervisor/rust/src/head_request.rs`,
`packages/run-supervisor/rust/tests/head_request.rs`, `docs/platform/packaging-distribution/spec.md`.

## Steps

1. The release run passes the checked tree to the apply step as its source, through the environment the recipe step
   already gets (for example `FGCTL_FROM`), in `head_request.rs`; the recipe in `.fgos/config.yaml` is not edited. If
   the apply cannot take the source without a recipe change, stop and ask (`release` is protected).
2. `fgctl upgrade` called from a release run with no source refuses instead of downloading.
3. `EXIT_USAGE` becomes 4; "activated but not ready" stays 2. Move every caller `rg` finds (`EXIT_USAGE` and exit-2
   assertions under `apps/fgctl`, `packages/distribution`, `test/install`, `test/rust-host`); one found outside the
   footprint goes through `fgos supervisor widen`.
4. `release.rs` reads a rollback that activated and answers "not ready" as rolled back, with the reason.
5. The old-release refusal names its next step (rc.5's `install.sh` plus the config restore).
6. The packaging spec states the exit codes and the release apply's source.

## Verify

`cargo test -p fgos-distribution -p fgctl -p fgos-session-host -p fgos-run-supervisor` and
`node --test test/install/install-sh.test.mjs` pass.

## Rollback

Revert the phase commit.
