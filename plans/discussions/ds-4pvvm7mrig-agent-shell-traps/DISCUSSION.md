---
id: ds-4pvvm7mrig
title: "Agent shell traps: research zsh, bash, sh, fish and PowerShell and settle one rule and one door"
status: open
source:
  - p-4pvvm7mrig
created: 2026-12-04
---

discussion: open

Source row: p-4pvvm7mrig (owner request 2026-12-04, opened by the secretary). Trigger: a zsh loop did not word-split a string of six ticket ids and sent them as one id; the agent reran it under bash.

## 1. Trạng thái hiện tại

Round 1 (2026-12-04). The repo has been scouted and the traps reproduced (§3, §5). One direction question is open:
**Q1 (q-l3o3liskl6)**: where does the root fix live? Three choices: run agent shell commands under one named shell
(bash), or keep the user's shell and catch the traps in the existing PreToolUse shell door, or a written rule only.
The research catalogue and the tracked-script lint do not depend on Q1 and can be shaped further. No D-ID has been minted yet.

## 2. Mục tiêu & đề bài

Agents write shell snippets in bash idiom, but the tool that runs them uses the user's login shell (zsh on the
owner's machine, `$SHELL=/usr/bin/zsh`). Tracked scripts and hooks, meanwhile, run under `sh`/`dash`, `bash` or
`node`, picked by shebang. The same text then means different things: in zsh an unquoted `$VAR` is not word-split, an
unmatched glob aborts the command, and arrays start at 1. Each mismatch costs a wasted run, and it can act on a wrong
id (the trigger sent six ticket ids as one). fgOS runs on other projects too (mission #1) and is heading for Windows
(p-ffz65fjo6u), which adds PowerShell. The outcome the owner asked for: a research report of the traps across zsh,
bash, sh/dash, fish and PowerShell, each backed by evidence from this repo; one rule plus one door that fixes the
problem at the root; a repo check for tracked scripts; and a test or check that proves the rule on the zsh
word-splitting case at minimum.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|-------|-------|-----------------|
| P1 | Which shell runs an agent's shell tool call | clear for Claude Code; open for codex, omp, pi, agy | Claude Code uses the login shell; this session reports `Shell: zsh`. The Claude binary (2.1.336) reads `CLAUDE_CODE_SHELL` (also `CLAUDE_CODE_SHELL_PREFIX`), so the shell can be pinned per project through settings `env`. The equivalent for codex/omp/pi/agy is not verified yet. |
| P2 | The zsh traps are real on this machine | clear | Reproduced, §5 2026-12-04 entry: word-split (zsh 1 iteration vs bash 3), no-match glob abort, 1-based arrays. The `nomatch` trap also hit this session's own `grep --include=*.rs` (unquoted glob). |
| P3 | An existing door already reads agent shell text | clear | `fgos hook main-checkout-delete-guard` is a PreToolUse hook on claude `Bash`, codex `^(Bash\|shell\|exec_command\|local_shell)$` and agy `run_command` (`packages/distribution/contracts/agent-hooks.v1.json`). It carries a 505-line shell tokenizer (`src/git/main-checkout-delete-guard.mjs`: and-lists, heredocs, `-c` operands, substitutions). A shell-trap check could reuse that tokenizer instead of adding a second parser. RUL104/L10: grow through this door, never beside it. |
| P4 | Tracked shell scripts | clear | 47 tracked `.sh`/`.ps1` files. Live ones: `install.sh`, `scripts/*.sh` (with `#!/bin/sh` or `#!/usr/bin/env bash` shebangs), `packages/distribution/rust/src/launcher.sh`, `plugins/fgOS/skills/terminal*/*.sh`, test fixtures, `scripts/install.ps1`, `scripts/ci-external-consumer.ps1`. About 20 are historical proofs under `docs/` and `plans/`. `.githooks/pre-commit` is `node`, not shell. |
| P5 | Lint tool for tracked scripts | open | `shellcheck` is not installed here and is not in `package.json` or CI. shellcheck covers sh/bash/dash/ksh but **not zsh or fish**; PowerShell needs PSScriptAnalyzer. Sub-question: does a scripts-only lint need a new dev dependency (decision question) or a narrow repo check in `npm test` (shebang present, named shell, no zsh-only file)? |
| P6 | Where the root fix lives (rule + door) | **open: Q1 q-l3o3liskl6** | Options A/B/C in §5, Round 1. |
| P7 | Windows / PowerShell scope | open, low | p-ffz65fjo6u: the Windows runtime is not supported yet, and agent seats there have no confinement. Provisional: the research covers PowerShell; the door targets POSIX shells now and names the PowerShell row as named debt. Reversal trigger: Windows agent seats ship before this lands. Claude Code on Windows already runs its Bash tool in Git Bash (`CLAUDE_CODE_GIT_BASH_PATH`), with a separate PowerShell tool; the other CLIs on Windows are unverified. Minimal Linux images without bash: the pin fails loudly through a doctor row, with no silent fallback. |
| P9 | Pinned agent shell: `sh` or `bash`, and which bash | leaning bash, provisional | `/bin/sh -> dash` here; dash refuses arrays and `[[`; macOS `sh` is bash in POSIX mode. macOS ships bash 3.2: either the rule targets 3.2 or the pin prefers a newer bash on PATH. Reversal trigger: a supported CLI can pin only `sh`. |
| P8 | Snippets in skills and instructions | clear (none found) | `rg 'for x in $VAR'` over `core/`, `domains/`, `plugins/fgOS/skills`, `docs/how-to`: no hits. The trap comes from improvised agent commands, not from copied guidance. |

## 4. Quyết định đã chốt

| D-ID | Decision | Rationale | Date |
|------|----------|-----------|------|
| _(none yet; nothing has held across two rounds)_ | | | |

## 5. Q&A log

- **2026-12-04, round 1 scout (shaper).** Repro on this host:
  `zsh -fc 'IDS="a b c"; for i in $IDS; ...'` gave 1 iteration, bash gave 3; `zsh -fc 'echo *.nomatchxyz'` printed
  `no matches found` (exit 1), while bash echoed the literal; `a=(x y z); ${a[1]}` gave `x` in zsh and `y` in bash. The
  shaper's own command `grep -rln ... --include=*.rs` failed with `(eval):1: no matches found: --include=*.rs`, the same
  trap, live. `CLAUDE_CODE_SHELL` was found in the Claude Code 2.1.336 binary. The delete guard's hook rows and its
  tokenizer were found (P3). shellcheck is absent (P5).
- **2026-12-04, round 1 framing (shaper).** Three places the root fix could live:
  - **A. Pin the agent tool shell to bash** for agent seats in fgOS-managed projects (`CLAUDE_CODE_SHELL` through
    the agent-hooks/settings table, plus the equivalent per CLI where one exists), with a short always-loaded rule:
    "your shell tool runs bash; write POSIX/bash, arrays or one-per-line input, quote expansions". This removes the
    mismatch: what agents write is what runs. Cost: a per-CLI env row plus a check that the pin took effect. The
    agent loses the owner's zsh aliases, which is wanted. The unverified CLIs (P1) may need option B as a fallback.
  - **B. Keep the user's shell; catch the traps at the existing PreToolUse door.** Extend the delete-guard tokenizer
    with a small trap table: under zsh, refuse an unquoted `$VAR` used as a list and an unquoted glob in an argument,
    with a fix hint. This works on any shell and CLI that has the hook. Cost: it grows a guard that its own header
    says should not grow, and every new trap is another rule that only half-knows the shell.
  - **C. Rule only:** an always-loaded instruction, no enforcement. Cheapest, and the evidence says it is not enough
    (the owner sees the trap often, even with careful agents).
  - Shaper leans A, with B as a narrow fallback only for a CLI that cannot pin its shell, plus a tracked-script
    check in both cases. This changes the shape the backlog row pictured (agent discipline), so it is asked as Q1.
- **2026-12-04, owner (chat):** "tức là thay vì flexible detect shell thì mặc định dùng bash cho đơn giản? nếu đúng
  vậy thì nên sh hay bash?" (A clarifying question; Q1 not answered yet.)
- **2026-12-04, shaper reply:** Yes. One fixed shell beats detecting the shell and adapting to it. **bash, not sh**, for the agent
  tool shell: (1) `sh` is not one shell: on this host `/bin/sh -> dash`, on macOS it is bash in POSIX mode, so
  pinning `sh` brings the mismatch back; (2) agents write bash idiom, and dash refuses it (checked here:
  `a=(x y)` gives `Syntax error: "(" unexpected`, `[[` gives `not found`). An array is the very fix for the
  word-split trap, and sh has none. Caveat: macOS ships bash 3.2 (no `mapfile`, no associative arrays), so the rule
  says "bash, written for 3.2" or the pin prefers a newer bash on PATH. This open point goes to §3. Tracked scripts are a separate layer:
  each one names its shell by shebang; `install.sh` and `scripts/ci-*.sh` stay `#!/bin/sh` because they must run
  anywhere (`curl | sh`), and the tracked-script check enforces that the shebang matches what the file uses.
- **2026-12-04, owner (chat):** "như vậy bash đảm bảo trên cả linux/macos không? windows thì sao?"
- **2026-12-04, shaper reply:** Linux: bash ships on the mainstream distros (this host has 5.3.9), but minimal
  images (Alpine, busybox) have only `ash`; there the pin must fail loudly (a doctor row), never fall back silently.
  macOS: `/bin/bash` 3.2 is always present (zsh has been the login default since Catalina), so bash is
  available but old (P9). Windows: no native bash. Claude Code's Bash tool on Windows already runs Git Bash
  (the 2.1.336 binary: "set CLAUDE_CODE_GIT_BASH_PATH to your bash.exe location", "is not a bash/sh binary;
  falling back to auto-detection"), and it has a separate PowerShell tool (`CLAUDE_CODE_USE_POWERSHELL_TOOL`;
  this repo's settings already match `Bash|PowerShell`). So bash still holds on Windows for Claude Code, with the
  Git Bash traps (`/c/...` vs `C:\` paths, CRLF, Windows `.exe` argv quoting) on top. Not verified: what
  codex/omp/pi/agy run on Windows (likely PowerShell or cmd for some). Leaning: Windows bash = Git Bash where the CLI
  supports it; a CLI that runs only PowerShell on Windows gets its own small rule and is named debt under
  p-ffz65fjo6u.

## 6. Thiết kế đã chốt {#design}

_Not settled yet. Draft shape, pending Q1:_ (1) research report `trap catalogue` per shell with repo evidence;
(2) root door: one named shell for agent tool calls (A) or the trap table in the shell door (B); (3) one
always-loaded rule, a few lines; (4) a tracked-script check in `npm test`; (5) one proof on the zsh word-split case
at the lowest layer that can see it.

## 7. Danh mục hạng mục / task {#tasks}

_Filled once §6 settles. Candidates:_ `#task-trap-research`, `#task-agent-shell-door`, `#task-agent-shell-rule`,
`#task-tracked-script-check`.
