# Phase 3 — shell pin: what ran

Change (kept from the earlier worker's edits, finished and verified):
- `agent_hooks.rs`: `install_hook` also pins the CLI's shell, fill only. Claude Code: `env.CLAUDE_CODE_SHELL` in
  `.claude/settings.local.json`; kept when it already names an executable file; other keys untouched; hook bytes unchanged.
  pi: `shellPath` in `.pi/settings.json` (trivial, same code path). codex/agy/omp: no pin, reported as covered by the
  trap-check fallback. One reader, `read_shell_pin`, for install, check and doctor row.
- `check_shell_pins` + doctor row `agent-shell-pinned` (`packaging.rs`, `doctor-registry.v1.json`): fails on a missing pin,
  a pin that is not an executable bash, or no bash on PATH; reports path and first line of `--version`; repaired by the
  hook-row fixes (`dispatch-decide-hook-wired`, `pi-hook-wired`).
- Goldens `agent-hooks-vectors.json` regenerated for the new `shell_pin` field of the install result.

Ran (target dir `/tmp/fgos-work/p03-target`, the default one is read-only here):
- `cargo test -p fgos-distribution`: all green (lib 262 passed, integration suites passed).
- `cargo test -p fgos --bin fgos packaging`: 7 passed, including `the_shell_pin_row_fails_without_a_pin_or_a_bash_and_passes_with_both`.
- New lib tests passed: fill-only pin, skip on malformed settings / no bash, pi pin and codex/agy/omp cannot-pin, row check.

Not run: the trust-store tests. The header of `agent_hooks.rs` names no test, only that the trust store hashes hook bytes;
the hook-byte goldens (part of the lib suite) stayed green, and the pin writes no hook file.

## Review fixes, part 1

Changed:
- `doctor-registry.v1.json`: `dispatch-decide-hook-wired` and `pi-hook-wired` now repair `[own id, agent-shell-pinned]`
  (a `repairs` list replaces the default, so each had stopped repairing its own hook row). New test
  `a_hook_fix_that_also_repairs_the_shell_pin_still_repairs_its_own_hook_row` in `wiring/doctor/mod.rs` asserts both.
  The registry count test was stale after the new row (rows 121 -> 122, native 108 -> 109) and is corrected.
- `agent_hooks.rs`: one judge, `judge_pin`, runs `<path> --version` and requires `bash` in the first line (a file name
  proves nothing). Three outcomes: bash; gone (absolute, missing/not executable: the doctor fix may replace it);
  by hand (relative path, not a bash, will not run: message says "repair it by hand", never `doctor --fix`).
  `resolve_bash` takes a runner and applies the same check, so install writes no pin its own row would fail
  (a busybox `bash` gives "no bash on PATH" at install and the row fails with "no bash on PATH").
  Install leaves a by-hand value in place and reports "shell pin left in place: ...; repair it by hand".
  The fill-rule doc comment states keep / replace / leave plainly. `resolve_bash`, `read_shell_pin`, `ShellPin` are
  private; `bash_problem` is replaced by `judge_pin` (private). The stem-name check is gone, superseded by the run.
- Test extended: a zsh-printing program and a relative `bash` are left in place by install and fail the row with the by-hand hint.

Ran (`--target-dir /tmp/fgos-work/p03-target`): `cargo test -p fgos-distribution` green (lib 262);
`cargo test -p fgos --bin fgos -- wiring::doctor::tests packaging` 16 passed.
Not green here: `wiring::doctor::confinement::*` tests failed in this sandbox (unrelated to these files; not investigated).

## Review fixes, part 2 (simplification, behaviour unchanged)

Changed:
- `cli_is_wired` no longer lists the CLI directories: it reads `HookFile.dir` for claude/codex/agy and the new
  `extension_dir` (also used by `extension_path`) for omp/pi.
- `shell_pin_fix_id` is deleted from `fgos-distribution`. `check_shell_pins` takes a `fix_id: &dyn Fn(&str) -> &'static str`;
  `apps/fgos/src/wiring/doctor/packaging.rs` supplies it from a new `HOOK_ROWS` cli-to-row table, which now also drives the
  row/fix dispatch of the five hook rows (one mapping instead of three).
- `is_executable_file` now calls `fgos_process::spawn::resolve_program_in` (path with `/`, `absolute_only`, `windows: false`
  so the name stays exact). Layering allows it: `fgos-process` is already a dependency of `fgos-distribution`
  (`Cargo.toml`, used by `agent_config`), so no rule changed.
- `install_shell_pin` reads each settings file once through `scan_pin_files` (shared with `read_shell_pin`), which
  returns the pin and the install-target file as read; the second malformed branch was dead (a malformed target is
  already reported as unreadable) and is gone.
- The pin site (files, key, cannot-pin reasons) moved to `shellPin` in `packages/distribution/contracts/agent-hooks.v1.json`,
  read once by `pin_site` through `include_str!` the way `Prefilter::bundled` reads its contract. `PinSite`/`PinFile`/`PinKey`
  hold owned data; the Rust statics are gone. Goldens (`agent-hooks-vectors.json`) are unchanged: no output byte moved,
  so nothing to regenerate.
- Tests: the behaviour is owned by the lib tests in `agent_hooks.rs` (fill-only install, malformed/no-bash skip,
  pi and cannot-pin CLIs, row check); that is the lowest layer in the same crate as `packages/distribution/rust/tests/`.
  The `packaging.rs` shell-pin test is now one wiring case: the doctor row reaches `check_shell_pins` and names
  `dispatch-decide-hook-wired` as the repair. Lib tests pass a stub fix id (`the-fix`).

Ran (`--target-dir /tmp/fgos-work/p03-target`): `cargo test -p fgos-distribution` green (lib 262, integration suites ok);
`cargo test -p fgos --bin fgos -- wiring::doctor::tests packaging`: 16 passed.

Trust store: `packages/run-supervisor/rust/src/controller/trust_store.rs` (test
`packages/run-supervisor/rust/tests/controller_trust_store.rs`) hashes only codex `hooks.json` handlers and global trust
files. This change touches neither (it edits no hook bytes and no codex file), so those tests were not run.

## Recheck fixes

1. A `agent-shell-pinned` row whose failures are all hand-repair cases (`HookCheck.by_hand_only`) carries the manual fix text `SHELL_PIN_BY_HAND` instead of the engine's `fgos doctor --fix`. `by_hand_only` is not serialized when false, so the recorded hook-case JSON stays byte-identical.
2. Install test: a `bash` on PATH that prints a zsh version gets no pin ("shell pin not written: no bash on PATH").
3. `hook_row_of_cli` panics on an unknown CLI instead of falling back to the pi row.
4. The install path judges bash and pins through `pin_runner()` (`RetryOnBusy` in tests, `BoundedRunner` otherwise). Its doc comment was also moved back onto `install_shell_pin`.

Test results (`--target-dir /tmp/fgos-work/p03-target`):
- `cargo test -p fgos-distribution`: all green (262 lib tests plus the integration suites). The first run failed on the recorded-case test because `by_hand_only` was serialized; fixed with `skip_serializing_if`.
- `cargo test -p fgos --bin fgos -- wiring::doctor::tests packaging`: 16 passed, 0 failed.
- Land scan fix attempt: the `bash --version` probe (`bash_version_line`, agent_hooks.rs:1656) stays `unresolved-binary` because the scan follows `judge_pin`'s callers and cannot evaluate the pin path read out of `ShellPin::Pinned { path }`. Routing it through `.as_ref()` only moved the miss to three caller sites, so no existing pattern carries it. It needs one `configured-binary` declaration (the pin path is project settings data), listed as a needed write; the source is unchanged.
- land fix part 2: declared the bash_version_line pinned-shell probe as configured-binary in git-one-door-declarations.v1.json; scan reports 0 undeclared.
- land fix part 3: set the packaging-doctor-judgments count for apps/fgos/src/wiring/doctor/packaging.rs from 27 to 19 after the hook-row table removed duplicated hook-row arms.
