# Closing report: agent-shell-pinned-bash

Stateful record at phase 6 step 5, 2026-12-05. The release check (`fgos release check --worktree`) is the lead's host step and has not been run by this producer.

## Acceptance criteria

| # | Mark | Evidence | Status |
|---|---|---|---|
| 1 | core | [agent-shell-traps.md](agent-shell-traps.md) (trap catalogue §2, pin table §3) | met |
| 2 | core | Pin and goldens: [phase-03-pin.md](phase-03-pin.md) (`cargo test -p fgos-distribution` green). Live Claude Code call printing `3` (pinned, `SHELL=/usr/bin/zsh`, bash 5.3.9) against an unpinned control printing `1` (zsh 5.9): [live-proof.md](live-proof.md) (`out-c2.txt`, `out-c4.txt`) | met |
| 3 | core | [phase-03-pin.md](phase-03-pin.md): row `agent-shell-pinned`, tests in `agent_hooks.rs` and `wiring::doctor` (16 passed) | met per phase report; not re-run here |
| 4 | core | [phase-04-rule.md](phase-04-rule.md); rule unit `core/instructions/agent-shell-commands.md` is in this checkout's instruction block | met per phase report; `rules.json` regeneration not re-checked here |
| 5 | core | [phase-02-script-check.md](phase-02-script-check.md) | met per phase report; not re-run here |
| 6 | core | Pin for Claude/pi and trap check for codex/agy: [phase-03-pin.md](phase-03-pin.md), [phase-05-fallback.md](phase-05-fallback.md) (guard test 27/27). Live word-split proof per CLI: [live-proof.md](live-proof.md) | **partly met**: Claude and pi pins proven live; omp met live (no pin needed: plain tool is an embedded brush, `count=3` under `SHELL=/usr/bin/zsh`). Codex and agy refusal proven at the hook level only (`test/git/main-checkout-delete-guard.test.mjs`: refused under zsh, passed under bash and without `--cli`); live proof pending (credentials, plus an activated release containing the new hook row) |
| 7 | debt-ok | pi: pinned (`.pi/settings.json` `shellPath`); live: bash → `count=3`, zsh control → `count=1` ([live-proof.md](live-proof.md)) | met live |
| 8 | debt-ok | none | debt, below |

Spec and changelog: `docs/platform/packaging-distribution/spec.md` §6.5 and the decision-history entry dated 2026-12-05; `changelog.d/261205-1500-agent-shell-pinned-bash.md`. The documentation write door (`fgos doc locate`) could not be run (approval refused); the spec was edited by reading its section headings and the existing decision history, and the entry sits in the packaging-distribution decision history that already carries the agent-hook table decisions.

## Named debt (text for the secretary)

- **Criterion 8, under p-ffz65fjo6u:** a rule for Windows CLIs that run only PowerShell. All Windows facts in `agent-shell-traps.md` §4 are source-backed and unverified on Windows; no Windows runtime, no PowerShell-only seat proof, no support declaration changed.
- **Criterion 7:** met live; only the pi fallback if pi ever stops honouring the key remains, not needed today.
- **Live proof of the codex and agy trap check (criterion 6):** one backlog row. It needs codex and agy credentials in the session's home and a release containing the new hook row activated (the hook calls the project shim, which runs the activated release).
- **Linked worktrees:** `.claude/settings.local.json` is gitignored, so a fresh linked worktree has no Claude pin until the hook-row fix runs there; doctor fails loudly in that state.

## Known gaps (from phase-05-fallback.md)

- `for i in a $IDS` (the variable is not first in the list) has no ` in $` keyword, so the hook prefilter never runs the judge on it.
- `?` and `[` globs are not judged (deliberate; tested by `an unquoted ? or [ alone is not a glob trap`). Globs the guard cannot decide (no known directory, `{`, `\`, `**`, `~user`, unreadable directory) pass.
- A glob is matched in the single directory the and-list tracks; with several or an unknown directory it passes.
- The `bash -c` / `sh -c` / `dash -c` / `ksh -c` operands are analysed with traps off; `zsh -c` keeps them.
- Codex and agy only: omp's plain tool and the pinned CLIs are not trapped. agy's default shell on POSIX is unverified; the guard defaults to the account login shell unless the hook payload carries a shell.
- A person's own interactive Codex that trusted the old hook command is asked again by Codex after `fgos setup` rewrites the row.
- `test/architecture.test.mjs` "every door row holds" needs the Rust host binary and was not runnable in the phase 5 sandbox; `wiring::doctor::confinement::*` tests failed in the phase 3 sandbox (not investigated). The release check is the proof for both.
- agy's current POSIX default shell and the account `pw_shell` versus `$SHELL` for codex were never observed live.
