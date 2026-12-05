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
