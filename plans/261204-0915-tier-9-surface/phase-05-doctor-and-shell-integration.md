# Phase 5: Doctor and the shell integration point at the activated release

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Rows: `p-ls4tuvflrd`, `p-hrvbtwxhpi` (what is left: doctor reports a dead
`source` line; the rc writer and its ephemeral-root rule went with setup in `12f8a187a`), `p-abazvjazgt`; scan defect
D-T9-11.

## Inputs

- `plan.md` Outcome 5, criterion 6.
- `scripts/fgos-shell-integration.sh` near 99-112 (runs `$root/.fgos/installation/bin/fgos`, the tier-0 shim);
  `test/scripts/fgos-shell-integration.test.mjs`; the launcher's rule (`packages/distribution/rust/src/launcher.sh`).
- `packages/distribution/rust/src/rc_lines.rs`: comment near 5-8 names the deleted `src/setup/shell-rc.mjs`;
  `dead_source_lines` near 163 has no production caller.
- `packages/distribution/rust/src/doctor.rs` near 694 (every failing row suggests `FIX_COMMAND`);
  `apps/fgos/src/wiring/doctor/git.rs` near 384 (fence message says `fgctl upgrade`);
  `apps/fgos/src/wiring/doctor/packaging.rs`.
- `packages/distribution/contracts/doctor-registry.v1.json`; door rows `shell-rc-fgos-lines.yaml`,
  `packaging-doctor-judgments.yaml`; the install/setup/doctor gate (AGENTS.md): a new doctor row goes in the
  registry, warns, never repairs.

## Files it may write

`scripts/fgos-shell-integration.sh`, `test/scripts/fgos-shell-integration.test.mjs`,
`packages/distribution/rust/src/rc_lines.rs`, `packages/distribution/rust/src/doctor.rs`,
`apps/fgos/src/wiring/doctor/git.rs`, `apps/fgos/src/wiring/doctor/packaging.rs`,
`packages/distribution/contracts/doctor-registry.v1.json`,
`packages/component-authority/model/doors/shell-rc-fgos-lines.yaml`,
`packages/component-authority/model/doors/packaging-doctor-judgments.yaml`, its report.

## Steps

1. The shell integration runs the release the machine store holds for the project's activation (the launcher's
   rule), or nothing; a committed shim is refused. One test in `fgos-shell-integration.test.mjs`.
2. Wire `dead_source_lines` into the packaging doctor judgments as a warning row with its registry entry; fix the stale
   comment in `rc_lines.rs`. Test it.
3. On an unactivated project, doctor answers that activation comes first and does not suggest `--fix` again; the fence
   message names a step that works there. Test it.
4. Rewrite p-hrvbtwxhpi's Notes to what this phase delivered (the writer half is retired), for phase 13 to close.

## Verify

`node --test test/scripts/fgos-shell-integration.test.mjs`, `cargo test -p fgos-distribution rc_lines doctor`,
`cargo test -p fgos doctor`. Pass condition: criterion 6.

## Rollback

Revert the phase's merge commit.
