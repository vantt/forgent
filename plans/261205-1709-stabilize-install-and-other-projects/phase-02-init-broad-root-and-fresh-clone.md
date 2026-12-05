# Phase 2: Init refuses a broad root; a fresh clone activates

Capability: `code:implement`. Rows: `p-zoy4wbg5xx`, `p-7lbid77g4g`. Depends on phase 1 (`fgctl-init-fixture.mjs`).

## Facts

- p-zoy4wbg5xx: `fgos init` with `$HOME` or `/` as the project root creates `$HOME/.fgos`
  (`apps/fgos/src/wiring/init.rs`, `run` / `project_init_request`). `fgos uninstall` already refuses those roots
  (`refuse_broad_root`, `apps/fgos/src/wiring/uninstall.rs:158`).
- p-7lbid77g4g: a fresh clone of a project already on fgOS cannot be activated with `fgctl init` then `fgos setup`.
  Candidate refusals: `require_git_addon` (`packages/distribution/rust/src/verify.rs`), `fence_legacy` raising
  `git-fence-missing` (`packages/distribution/rust/src/init.rs`). `test/rust-host/fgctl-init.test.mjs` never runs
  `fgos setup`. The pin in `.fgos/distribution.json` has `releaseVersion: null`, so a clone has nothing to download; the
  test uses a staged release instead. A1 phase 9 already makes the old-release refusal name its next step.

## Files

`apps/fgos/src/wiring/init.rs`, `apps/fgos/src/wiring/uninstall.rs`, `apps/fgos/src/wiring/mod.rs`,
`packages/distribution/rust/src/init.rs`, `packages/distribution/rust/src/verify.rs`,
`test/rust-host/fgctl-init.test.mjs`, `test/rust-host/fgctl-init-fixture.mjs`.

## Steps

1. Move `refuse_broad_root` (and its `broad_root` test) where both verbs reach it (a module under `apps/fgos/src/wiring/`,
   declared in `mod.rs`); `fgos init` calls it as a precondition with the same exit and message as uninstall. Test both
   roots.
2. One case in `fgctl-init.test.mjs`: clone a fixture project already on fgOS, `fgctl init --from <staged release>`,
   `fgos setup`, and assert the activation. Fix the first refusal it hits at its cause, in `init.rs` or `verify.rs`.
3. Record the pin's `releaseVersion` question in the closing report.

## Verify

`cargo test -p fgos init` and `node --test test/rust-host/fgctl-init.test.mjs` pass.

## Rollback

Revert the phase commit.
