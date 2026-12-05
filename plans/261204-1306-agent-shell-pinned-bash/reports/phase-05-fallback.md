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

## Review fixes, part 2

- F1: `*` and `for` are gone from the global prefilter list (substrings/words, `regExpSource`, `caseGlobs` equal the pre-trap list again, so the Claude row and the
  omp/pi extension regex are unchanged). The contract gains `trapSubstrings` (`*`, `in $`), `trapCaseGlobs` and `trapVectors`; `Prefilter` renders them
  (`trap_case_globs`, `matches_with`) and `delete_guard_script(.., traps)` appends them only for the Codex and agy rows (`wrapped_delete_guard`). `for` is not
  needed: the for-in trap needs ` in $`, and a loop over a glob has `*`. Global vectors for `for`/`*` became negative (`ls /forgent --force`, `--include=*.rs`).
- Hook wiring: `scripts/main-checkout-delete-guard-hook.mjs` passes `cli` (agy from `--format=agy`/`toolCall`; codex for `exec_command`/`shell`/`local_shell`; none
  otherwise) and `shell` (a `shell`/`shell_path` field, or the program of a `[sh, -c, script]` argv) to `judgeDeleteCommand`. New test spawns the hook for codex
  zsh/bash argv, claude and agy.
- Test prefilter helper takes `{ traps }`; trap-table tests use the longer list.
- Goldens: `agent-hooks-vectors.json` has no generator in the crate (searched `scripts`, `test`, the crate); the 47 codex/agy delete-guard command strings were
  rewritten by an exact string substitution of the rendered glob run (Claude rows untouched), never hand-typed. `launcher-digests.json` taken from main's repin.
- Results: guard test 26/26; `cargo test -p fgos-distribution` 261 pass, 1 fail; `cargo fmt --all --check` clean; `git-one-door-scan` 0 undeclared; architecture
  test not runnable (no host binary, as before). Needs `--target-dir` (the default target dir is read-only here).
- BLOCKED part: `the_hook_table_equals_the_recorded_rows_for_a_project_that_opted_in` fails ("codex row 3"): `packages/distribution/contracts/agent-hooks.v1.json`
  (`rowsMailboxOn`) records the codex and agy delete-guard command text with the old globs and is outside the write scope. Apply the same substitution there
  (`*"ksh"*|*[!A-Za-z0-9]rm*` -> `*"ksh"*|*"*"*|*"in $"*|*[!A-Za-z0-9]rm*`, JSON-escaped, only in the two `/bin/sh -c` rows).

## Review fixes, part 2 (finished)

- `packages/distribution/contracts/agent-hooks.v1.json`: the codex and agy `/bin/sh -c` delete-guard rows now record the glob run
  `*"ksh"*|*"*"*|*"in $"*|*[!A-Za-z0-9]rm*`; the Claude row is unchanged. `launcher-digests.json` already equals main (no change needed).
- Results: `cargo test -p fgos-distribution --target-dir /tmp/fgos-work/p05-target` all pass (262 in the lib, including the opted-in hook-table test);
  `node scripts/run-tests.mjs test/git/main-checkout-delete-guard.test.mjs` 26/26; `cargo fmt --all --check` clean.

## Recheck fixes

- Codex CLI detection: the recorded Codex hook payload (`packages/mailbox/contracts/fixtures/hooks/codex/post-tool-use.json`) has `tool_name` `Bash` and a string
  command, so sniffing tool names never turned the trap check on for real calls. The Codex delete-guard row now runs `hook main-checkout-delete-guard --cli=codex`
  (`agent_hooks.rs`), and `scripts/main-checkout-delete-guard-hook.mjs` reads `--cli=<name>`; the tool-name sniffing is removed. The row's owned form accepts the
  new suffix and the earlier bare form, so an install replaces an old Codex guard in place (the `before` goldens 32-34 and 55 keep the old text and still migrate).
  Contract row and the 13 cases of `agent-hooks-vectors.json` (install and reinstall outputs, 26 files) re-recorded by exact substitution on the rendered command;
  `before` inputs untouched. The hook test now sends a payload shaped like that fixture: refused under zsh with `--cli=codex`, passed under bash, passed without `--cli`.
  The payload carries no shell, so the guard falls back to the account login shell; the test supplies a top-level `shell` field to stay deterministic.
- Trust store: `cargo test -p fgos-run-supervisor --test controller_trust_store` passes (3/3). `codex_hook_trust_hash` hashes each handler's command from the
  current `.codex/hooks.json`. The supervisor does this at every worker launch through `seed_codex_hook_trust` (engine `transport_round/round.rs`) into the worker's
  private config, so a worker always trusts the bytes now on disk and the changed command needs no step. Nothing in the install path (`agent_hooks.rs`) writes or
  rehashes trust, so a person's own interactive Codex that trusted the old command is asked again by Codex itself after `fgos setup` rewrites the row.
- For-in trap: `X=a; for i in $X` now passes (a literal this command assigned, non-empty, with no whitespace, glob, brace, tilde or backslash). A value from a
  substitution, with whitespace or a glob, reassigned from a substitution, or never assigned here is still refused.
- Known gaps: `for i in a $IDS` (variable not first) does not contain the ` in $` trap keyword, so the hook prefilter never runs the judge on it; a deliberate
  trade against prefilter cost. `?` globs are not judged (deliberate, tested by `an unquoted ? or [ alone is not a glob trap`).
- Results: `cargo test -p fgos-distribution --target-dir /tmp/fgos-work/p05-target` all pass; guard test 27/27; `cargo fmt --all --check` clean;
  `git-one-door-scan` 0 undeclared.

## Follow-up: agy runs bash

- Evidence (2026-12-05, agy 1.5.25, account login shell `/usr/bin/zsh`, `SHELL=/usr/bin/zsh`; `reports/live-probe-out/agy-trap.txt`, `agy-fixed.txt`): agy runs its shell tool under bash 5.3.9 (`count=3 BASH=5.3.9(1)-release ZSH=` for the word-split probe). It is not a zsh-trap CLI; the earlier assumption that agy defaults to the login shell refused a correct command (`agy-trap-lead-session.txt`).
- Change: `CANNOT_PIN_CLIS` is `codex` only (agy excluded like omp, comment cites the evidence). The agy delete-guard hook row no longer appends the trap keyword list (`wrapped_delete_guard` takes a `traps` flag; only codex passes true). The hook script still detects agy by `--format=agy` but no longer turns traps on. `agent-hooks.v1.json` and `agent-hooks-vectors.json` agy rows re-recorded from the renderer; the owned-form migration matches by suffix, so an installed agy row carrying the trap list is replaced in place.
- Refusal text: a refusal whose reasons are all word-splitting traps prints only the trap line and its fix hint, without the mass-delete paragraph.
- Tests: agy under zsh is not trapped, codex still is; the refusal-text test checks the trap refusal omits the mass-delete paragraph while a mass-delete refusal keeps it.
- Results: guard test 27/27; `cargo test -p fgos-distribution` pass; `cargo fmt --all --check` clean; `git-one-door-scan` 0 undeclared.
