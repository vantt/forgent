# Phase 3: Pin each agent CLI's shell tool to bash, with the doctor row

Capability: `code:implement`. Wave 2, after phase 1. Criteria 2, 3, 6 (and 7 where pi can pin). Decisions D1, D2, D4.

## Inputs

- Phase 1's report, the per-CLI pin facts table: the file, key and value for each CLI that can pin.
- `packages/distribution/rust/src/agent_hooks.rs`: header rules (project only, one door, fill only, malformed file
  skipped), `hook_file`, `install_rows`, `install_extension_hook`, `install_all`; goldens in
  `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json`.
- `apps/fgos/src/wiring/doctor/packaging.rs` (`agent_hook_row`, the `*-hook-wired` rows) and `mod.rs`;
  `packages/distribution/contracts/doctor-registry.v1.json`.
- `plan.md` "Decisions taken here" (machine-local file first, keep another's bash value, global-only counts as cannot
  pin).
- Rule install-setup-doctor-gate (doctor row, fix only when safe; no new config key).
- Run the impact analysis gate before editing `install_rows` and `agent_hook_row` (`fgos dispatch decide --for
  impact-analysis --json`), and report the blast radius.

## Files it may write

`agent_hooks.rs`, `packages/distribution/rust/tests/**`, `agent-hooks.v1.json`, `doctor-registry.v1.json`,
`packaging.rs`, `doctor/mod.rs`, `reports/phase-03-pin.md`.

## Steps

1. Resolve bash once per install: the first executable `bash` on `PATH`, canonical absolute path; none found is an
   install result that reports, never a guess.
2. In the hook table, add the pin as data beside each CLI's hook file: Claude Code `env.CLAUDE_CODE_SHELL` in
   `.claude/settings.local.json`; codex, agy, omp and pi per phase 1. Write fill-only: set when absent or when the value
   is one fgOS wrote earlier; keep another value that names an executable bash; never touch other keys. Hook rows stay
   byte-identical.
3. Add one reader that returns, per CLI, the pinned path or why there is none; the install, the check and the doctor
   row all use it (one door).
4. Doctor row `agent-shell-pinned` (owner `rust:packaging`): per wired CLI the path and the first line of
   `<path> --version`; fail when a pin is absent, its path is not an executable bash, or no bash is on PATH. Its fix is
   the existing hook-row install fix, not a new one.
5. Golden vectors: add the pin to the vectors; add the doctor row's cases at the lowest layer that owns doctor
   judgments. Run the trust-store tests that hash hook bytes.

## Verify

`cargo test -p fgos-distribution` and the doctor tests in `apps/fgos` pass; in a scratch project
`npm run fgos:dev -- doctor --fix --only <hook fix id>` then `npm run fgos:dev -- doctor --json` shows
`agent-shell-pinned` ok with the path and version; removing bash from `PATH` for that call makes it fail.

## Rollback

Revert the phase's commit; the hook-row install then leaves a previously written pin key inert.
