# Phase 5 — trap-check fallback for a CLI that cannot pin

## What changed
- `src/git/main-checkout-delete-guard.mjs`: one small table, `ZSH_TRAPS`, run per simple command (`zshTraps`), no second parser.
  Two traps: an unquoted scalar `$VAR` as a `for ... in` list, and an unquoted glob operand (`*`, `?`, `[`), each with a one-line fix hint.
  - Active only when `judgeDeleteCommand(cmd, { cli, shell })` gets `cli` in `CANNOT_PIN_CLIS` (`codex`, `agy`) and the shell's basename is `zsh`.
    `shell` defaults to the account login shell (`os.userInfo().shell`): codex takes its shell from `pw_shell`, never `$SHELL`.
  - omp is left out on purpose: its plain tool runs an embedded bash-compatible engine, which splits like bash (traps report, finding 5/§6). pi and Claude are pinned.
  - No false refusals for legitimate forms: quoted `"$X"`, `"${a[@]}"`, `$arr` after `arr=(...)`, `[[ x == *.rs ]]`, `case` patterns; a path glob is refused
    only when it matches nothing in the cwd (zsh's real failure), an option operand such as `--include=*.rs` always (it can never match a file).
  - Lexer words gained `scalar` (name of an unquoted `$NAME`) and `wild` (unquoted `*?[`).
- `delete-guard-prefilter.v1.json`: substring `*`, word `for`, regExpSource/caseGlobs re-rendered by hand to equal the Rust renderer, two new vectors.
  Needed because `for i in $IDS` contains no existing keyword.

## How the guard learns the CLI
The hook script passes no CLI today. Inside the payload: agy is the `--format=agy` shape; codex sends tool names `exec_command` / `shell` / `local_shell`;
Claude, omp and pi send `Bash`/`bash`. So `scripts/main-checkout-delete-guard-hook.mjs` can pass `cli: 'agy'` or `cli: 'codex'` to `judgeDeleteCommand` with no Rust change.
That file is outside this scope: see needsWrites.

## Ran
- `node scripts/run-tests.mjs test/git/main-checkout-delete-guard.test.mjs`: 21 pass (3 new: refused for codex and agy under zsh; off for claude/pi/omp/bash/dash;
  quoted, array and matched-glob forms pass). Each refusal also passes the prefilter.
- `cargo fmt --all --check`: clean.
- `cargo test -p fgos-distribution --target-dir /tmp/fgos-work/p05-target`: 259 pass, 3 fail.
  - `agent_hooks::tests::the_hook_table_equals_the_recorded_rows_for_a_project_that_opted_in` and
    `every_recorded_case_installs_checks_and_uninstalls_byte_for_byte...`: the prefilter globs are inside the generated hook bytes, so
    `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json` must be regenerated (outside scope). The prefilter table test itself passes.
  - `launcher::tests::the_bodies_are_the_bytes_the_earlier_module_wrote`: launcher.rs does not read the prefilter; not caused by this change, not investigated.
- `test/architecture.test.mjs` 'every door row holds': could not run, it needs the Rust host binary (`FGOS_HOST_BIN` unset here). The keyword-list door matches
  copies of the list outside the contract; this change adds none.

## Review fixes, part 1

Guard logic in `src/git/main-checkout-delete-guard.mjs`; tests extended in `test/git/main-checkout-delete-guard.test.mjs` (25 pass).

- F2: `globMatchesNothing` expands the glob per path segment (absolute, relative to the known directory, or `~/` from `HOME`) and returns true only when a
  segment provably matches nothing. A glob it cannot decide (no known directory, `[`, `{`, `\`, `**`, `~user`, an unreadable directory) passes.
- F3: the glob is matched in the single directory the and-list tracks (`cd T &&` narrows it); with several or an unknown directory it passes.
- F4: a `-c` operand or heredoc script of `bash`/`sh`/`dash`/`ksh` is analysed with traps off; `zsh -c` keeps them.
- F5: `wild` is set by an unquoted `*` only, so `?` and `[` neither trap nor widen the prefilter.
- F6: the comment on `CANNOT_PIN_CLIS` says agy's default shell is unverified; `judgeDeleteCommand(cmd, { cli, shell })` already took `shell`, kept as the
  override, with `os.userInfo().shell` the default (codex's `pw_shell`). Passing a payload-read shell from the hook is part 2.
