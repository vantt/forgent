# Phase 8: Activation trusted by digest; host walk proven

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-wn7ss4iyab`, `p-ga5w77rudy`.

## Inputs

- `plan.md` Outcome 8, criterion 10, and the Risks entry "Activation refusal on a live machine".
- The rows under `plans/backlog/`; ledger row H17 in `plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`.
- The launcher's rule: `packages/distribution/rust/src/launcher.rs` (header 10-11: reads only `status` and
  `artifactDigest`, runs `<stateRoot>/releases/<artifactDigest>/bin/fgos`; digest check about 570).
- `packages/distribution/rust/src/shim.rs` (`releasePath` reads 68, 74, 119, 133; tests from about 330).
- `src/util/host-bin-path.mjs` (`releasePath` 87-88; the resolver and its `.fgos` ancestor walk) and
  `test/util/host-bin-path.test.mjs`.
- `packages/component-authority/model/doors/resolve-invocation-root.yaml` (read only).
- This machine's `.fgos/installation/activation.json` (read only, before landing).

## Files it may write

`src/util/host-bin-path.mjs`, `test/util/host-bin-path.test.mjs`, `packages/distribution/rust/src/shim.rs`,
`changelog.d/261202-0538-activation-by-digest.md`, and its report.

## Steps

1. Shim (POSIX and Windows bodies): resolve the release as `<stateRoot>/releases/<artifactDigest>` with the
   launcher's strict digest and absolute state root, and stop reading `releasePath`. Refuse, naming `fgctl repair`,
   when the digest is missing or malformed, or when the resolved release lies inside the project.
2. `host-bin-path.mjs`: the same rule and the same refusal. Reuse the launcher's rule text in a comment, and add no
   second rule.
3. One test each for the inside-project refusal (shim test module, `host-bin-path.test.mjs`).
4. Host walk: add one test showing the `.fgos` ancestor walk from a nested cwd resolves through the one resolver.
   Record the evidence for H17 in the report.
5. Before landing, read this machine's activation. If it would be refused, stop and report it, with the repair argv.

## Verify

`cargo test -p fgos-distribution` and `node --test test/util/host-bin-path.test.mjs` pass. Pass condition:
criterion 10.

## Rollback

Revert the phase's merge commit. The shim is rendered at install time, so a machine that installed the new shim needs
`fgctl repair` after the revert. Phase 9's closing report names this.
