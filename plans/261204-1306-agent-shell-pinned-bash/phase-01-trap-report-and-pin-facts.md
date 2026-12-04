# Phase 1: Trap report and per-CLI shell-pin facts

Capability: `docs:write`. Wave 1. Criteria 1 (and the facts criteria 2, 6, 7 build on).

## Inputs

- `plans/discussions/ds-4pvvm7mrig-agent-shell-traps/DISCUSSION.md` §3 (P1, P2, P4, P7, P9), §5 (the round-1 repros:
  word-split, `nomatch` glob abort, 1-based arrays; the shaper's own `--include=*.rs` failure), §6.
- The installed CLIs on this host: `claude` (2.1.336 reads `CLAUDE_CODE_SHELL`, `CLAUDE_CODE_SHELL_PREFIX`,
  `CLAUDE_CODE_GIT_BASH_PATH`), `codex` (0.166 carries `allow_login_shell`, `shell_environment_policy`,
  `powershell_shell_version`), `agy`, `omp` (`shellPath`/`getShellConfig`), `pi`. Read each CLI's own help, docs and
  binary strings; never guess a key.
- `packages/distribution/rust/src/agent_hooks.rs` `hook_file` and the extension writer (which project files fgOS
  writes per CLI today).
- Tracked scripts: `git ls-files '*.sh' '*.ps1'`.

## Files it may write

`plans/261204-1306-agent-shell-pinned-bash/reports/agent-shell-traps.md` only.

## Steps

1. Trap catalogue. For each of zsh, bash 5, bash 3.2 (cite the macOS man page or a container where 3.2 is not local),
   sh/dash, fish, PowerShell and Git Bash: a table `trap | repro command | output here (or cited source) | repo
   evidence`. At least: unquoted `$VAR` word-splitting, unmatched glob (`nomatch`), array base, `[[`/arrays under dash,
   `mapfile`/associative arrays/`${v,,}` under 3.2, fish's `set`/no `$(...)` before 3.4, PowerShell quoting and
   `$LASTEXITCODE`, Git Bash path forms and CRLF. Run every repro with `zsh -fc`, `bash -c`, `dash -c` so no rc file
   leaks in. Pass each command as one quoted argv element.
2. Per-CLI pin facts. A table `CLI | shell its tool uses by default | project-level setting that pins it (file, key,
   accepted value) | machine-local variant | verified how`. Verify each by running the CLI in a scratch project under
   `.fgos/runtime/tmp/` with `SHELL=/usr/bin/zsh` and the setting in place, and record the observed shell (for
   example `echo $BASH_VERSION`). A CLI whose only setting is global, or which has none, is marked `cannot pin` and
   named for phase 5 (pi is `debt-ok`, so its row may end at "facts only").
3. Windows notes: what each CLI runs on Windows as far as its docs say, marked unverified where they are (feeds
   criterion 8's debt row).

## Verify

`test -s plans/261204-1306-agent-shell-pinned-bash/reports/agent-shell-traps.md` and, by reading: every trap row has a
repro and an output or a cited source; every CLI row names a file and key, or says `cannot pin` with the evidence.

## Rollback

Delete the report.
