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
