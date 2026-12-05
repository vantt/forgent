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
| 6 | core | Claude and pi pinned (phase 3); codex trap check (phase 5); live per CLI in [live-proof.md](live-proof.md) | **met**: Claude pinned live (`3` vs unpinned zsh `1`); pi pinned live; omp runs an embedded bash engine (`count=3` under zsh, no pin or trap needed); agy runs its tool under bash 5.3.9 (`count=3` under zsh, no trap needed; the trap was withdrawn from agy after a live false refusal); codex runs zsh and the hook refuses the word-split case live, the fixed form prints `3` under zsh |
| 7 | debt-ok | pi: pinned (`.pi/settings.json` `shellPath`); live: bash → `count=3`, zsh control → `count=1` ([live-proof.md](live-proof.md)) | met live |
| 8 | debt-ok | none | debt, below |

Spec and changelog: `docs/platform/packaging-distribution/spec.md` §6.5 and the decision-history entry dated 2026-12-05; `changelog.d/261205-1500-agent-shell-pinned-bash.md`. The documentation write door (`fgos doc locate`) could not be run (approval refused); the spec was edited by reading its section headings and the existing decision history, and the entry sits in the packaging-distribution decision history that already carries the agent-hook table decisions.

## Named debt (text for the secretary)

- **Criterion 8, under p-ffz65fjo6u:** a rule for Windows CLIs that run only PowerShell. All Windows facts in `agent-shell-traps.md` §4 are source-backed and unverified on Windows; no Windows runtime, no PowerShell-only seat proof, no support declaration changed.
- **Criterion 7:** met live; only the pi fallback if pi ever stops honouring the key remains, not needed today.
- **Follow-up outside this plan:** fgOS hooks fail open in agy when the person's account wrapper sets `HOME` (the shim looks for the active release under the account home); opened as a backlog row by the lead.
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

## Gate at close (2026-12-05 21:35)

- Every phase landed; the last code change is 6ce87865 (agy runs bash, so only codex keeps the zsh trap check; trap
  refusals print only the trap line). Its land gate ran `test/git/main-checkout-delete-guard.test.mjs` (27/27), and the
  unit ran `cargo test -p fgos-distribution` and `cargo fmt --all --check` green.
- The last full release check (ticket c-78640-1796471326682, tip 14c7f8c037) was red only on two failures outside this
  plan, both present on main without it: `fgos-config --test authoring_equivalence` (fixed by the stranded branch
  stabilize-land-heads-units/p11, owner question q-65dh26obul) and `test/runner/loop.test.mjs` "wgi-8" (backlog
  p-xzc4voe4zh). The earlier run (c-75387) had `cargo test --workspace` green.
- The plan is closed on the supervisor's instruction (relaying the owner, 21:05) once criterion 6 was met live;
  q-t63b4m43wy was cancelled as moot.
- Follow-up opened by the lead: p-yb3bs5bfdc (fgOS hooks fail open in agy when the account wrapper sets HOME).
