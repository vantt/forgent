---
id: ds-4pvvm7mrig
title: "Agent shell traps: research zsh, bash, sh, fish and PowerShell and settle one rule and one door"
status: settled
source:
  - p-4pvvm7mrig
created: 2026-12-04
planner: head:planner-ds-4pvvm7mrig
host: fg-server2-jdp2bv
---

discussion: settled

Source row: p-4pvvm7mrig (owner request 2026-12-04, opened by the secretary). Trigger: a zsh loop did not word-split a string of six ticket ids and sent them as one id; the agent reran it under bash.

## 1. Trạng thái hiện tại

Settled (2026-12-04, round 5). D1-D4 are recorded. The owner marked the acceptance criteria: the trap report, the
Claude/codex/agy/omp pins, the doctor row, the rule and the script check are `[core]`; pi and the Windows
PowerShell-only CLIs are `[debt-ok]`. Hand-off below. **Who waits on whom:** nobody waits on the owner. The landed
discussion goes to the secretary and supervisor, who start a planner.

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
| P1 | Which shell runs an agent's shell tool call, and how to pin it | clear for Claude Code; open for codex, omp, pi, agy | Partial scout, round 2: the codex 0.166 binary carries `allow_login_shell`, `shell_environment_policy` and `powershell_shell_version`, so codex picks its shell from the environment; the omp binary has `shellPath`/`getShellConfig` settings. The exact pin per CLI is a planner facts-phase item, not an owner question. Claude Code uses the login shell; this session reports `Shell: zsh`. The Claude binary (2.1.336) reads `CLAUDE_CODE_SHELL` (also `CLAUDE_CODE_SHELL_PREFIX`), so the shell can be pinned per project through settings `env`. The equivalent for codex/omp/pi/agy is not verified yet. |
| P2 | The zsh traps are real on this machine | clear | Reproduced, §5 2026-12-04 entry: word-split (zsh 1 iteration vs bash 3), no-match glob abort, 1-based arrays. The `nomatch` trap also hit this session's own `grep --include=*.rs` (unquoted glob). |
| P3 | An existing door already reads agent shell text | clear | `fgos hook main-checkout-delete-guard` is a PreToolUse hook on claude `Bash`, codex `^(Bash\|shell\|exec_command\|local_shell)$` and agy `run_command` (`packages/distribution/contracts/agent-hooks.v1.json`). It carries a 505-line shell tokenizer (`src/git/main-checkout-delete-guard.mjs`: and-lists, heredocs, `-c` operands, substitutions). A shell-trap check could reuse that tokenizer instead of adding a second parser. RUL104/L10: grow through this door, never beside it. |
| P4 | Tracked shell scripts | clear | 47 tracked `.sh`/`.ps1` files. Live ones: `install.sh`, `scripts/*.sh` (with `#!/bin/sh` or `#!/usr/bin/env bash` shebangs), `packages/distribution/rust/src/launcher.sh`, `plugins/fgOS/skills/terminal*/*.sh`, test fixtures, `scripts/install.ps1`, `scripts/ci-external-consumer.ps1`. About 20 are historical proofs under `docs/` and `plans/`. `.githooks/pre-commit` is `node`, not shell. |
| P5 | How tracked scripts are checked | **settled: D3** | Scope: live tracked `.sh` files, i.e. everything outside `docs/` and `plans/` (those are frozen proof records). (a) A node test in `npm test`, placed in the test file that owns repo-file rules (planner picks it, principle 8), checks that every in-scope script has a shebang naming `sh` or `bash`, and that no script needs zsh or fish. It runs everywhere and needs no new tool. (b) `shellcheck`, using the dialect each shebang names, as one step in `.github/workflows/ci.yml`. The GitHub ubuntu runner ships it preinstalled; nothing in CI uses it today. A local `npm test` neither runs shellcheck nor skips anything: the shellcheck step belongs to CI, so there is no skip switch (L5 q5). zsh and fish scripts need no linter, because by D2 none may exist. `.ps1` files stay out of scope (P7). |
| P6 | Where the root fix lives (rule + door) | **settled: D1** (owner, q-l3o3liskl6 answered A in chat) | Options A/B/C in §5, Round 1. |
| P7 | Windows / PowerShell scope | open, low | p-ffz65fjo6u: the Windows runtime is not supported yet, and agent seats there have no confinement. Provisional: the research covers PowerShell; the door targets POSIX shells now and names the PowerShell row as named debt. Reversal trigger: Windows agent seats ship before this lands. Claude Code on Windows already runs its Bash tool in Git Bash (`CLAUDE_CODE_GIT_BASH_PATH`), with a separate PowerShell tool; the other CLIs on Windows are unverified. Minimal Linux images without bash: the pin fails loudly through a doctor row, with no silent fallback. |
| P9 | Which bash the rule targets | **settled: D4** | The rule's floor is bash 3.2, which macOS always ships, so a snippet that runs on Linux bash 5 also runs on a Mac: no `mapfile`/`readarray`, no associative arrays, no `${v,,}`. The word-split fix (arrays, `while read`, quoting) works in 3.2. The pin is the absolute path of the `bash` that fgOS resolves on PATH when it writes the settings (Homebrew bash wins when it comes first), and the doctor row reports the path and version. So nothing is guessed when a command runs. |
| P10 | Owning components | clear | `fgos authority locate`: settings and hook rows are owned by `agent-hook-table` (with `agent-protocol`); the doctor row by `packaging-doctor-judgments` / `execution-doctor-judgments`. Every task extends an existing owner, so no `authority declare` is needed. |
| P8 | Snippets in skills and instructions | clear (none found) | `rg 'for x in $VAR'` over `core/`, `domains/`, `plugins/fgOS/skills`, `docs/how-to`: no hits. The trap comes from improvised agent commands, not from copied guidance. |

## 4. Quyết định đã chốt

| D-ID | Decision | Rationale | Date |
|------|----------|-----------|------|
| D1 | The root fix runs agent shell tool calls under one pinned shell, set by fgOS for agent seats in the project's agent CLI settings, together with a short always-loaded rule. It does not detect the shell and adapt, and it does not catch the traps by rule. Catching traps in the existing PreToolUse shell door (option B) is allowed only as a fallback for a CLI that cannot pin its shell. | It removes the cause (two shells reading the same text) instead of policing symptoms; it does not grow the delete guard (RUL104). It held from round 1 through rounds 1b and 1c; the owner chose A. | 2026-12-04 |
| D2 | The pinned shell is **bash**, not `sh`. Tracked scripts are a separate layer: each one names its shell by shebang, and `install.sh` and the CI scripts stay `#!/bin/sh`. | `sh` is not one shell (dash here, bash in POSIX mode on macOS); dash refuses arrays and `[[`, and an array is the fix for the word-split trap. bash exists on Linux, on macOS (3.2) and, for Claude Code on Windows, as Git Bash. It held across rounds 1b and 1c and the owner chose A after them. | 2026-12-04 |
| D3 | Tracked scripts are checked in two places. (a) A node test in `npm test` requires every live script (outside `docs/` and `plans/`) to have a shebang naming `sh` or `bash`. (b) `shellcheck` runs in CI with the dialect each shebang names. No skip switch: shellcheck belongs to CI only. | It runs everywhere with no new local tool, and the runner ships shellcheck; by D2 no zsh or fish script may exist. Proposed in round 3, agreed by the owner in round 4. | 2026-12-04 |
| D4 | The rule's floor is bash 3.2. The pin is the absolute path of the `bash` resolved on PATH when fgOS writes the settings, and the doctor row reports that path and the version. | macOS always ships 3.2; the word-split fix works there; nothing is guessed when a command runs. Proposed in round 3, agreed by the owner in round 4. | 2026-12-04 |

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
- **2026-12-04, owner (chat):** "A" (answers Q1, q-l3o3liskl6). Recorded as D1 and D2; q-l3o3liskl6 cancelled in the
  store with that reason, since the shaper cannot answer it. Round 2 scout: the codex 0.166 binary carries
  `allow_login_shell`, `shell_environment_policy` and `powershell_shell_version`; omp has `shellPath`/`getShellConfig`.
- **2026-12-04, owner (chat):** "làm tiếp đi, chúng ta đang thảo luận và anh không rõ em đang đợi chờ hoặc anh phải
  đợi chờ gì từ em". From now on, §1 and every reply say who waits on whom.
- **2026-12-04, round 3 (shaper).** Scout: no shellcheck anywhere in `.github/workflows` (only `ci-setup-bwrap.sh`
  appears); `npm test` is `node scripts/run-tests.mjs`. Proposed P5 (node shebang check + CI shellcheck) and P9
  (bash 3.2 floor, absolute-path pin, doctor row reports version). §7 filled.
- **2026-12-04, owner (chat):** "đồng ý P5 và P9, nhưng liệu như vậy đã đủ điều kiện chưa". Recorded as D3 and D4.
- **2026-12-04, round 4 (shaper), readiness check.** Each "Done when" item of p-4pvvm7mrig against the design:
  trap report across the five shells with repo evidence → `#task-trap-research`; rule (arrays, one per line, quoted
  expansion) → `#task-agent-shell-rule`; shebang-named shell plus a lint → D3, `#task-tracked-script-check`; a
  proof on the zsh word-split case → the verify step of `#task-agent-shell-door`. Owners were located (P10), and no new
  component is needed. Laws: the design grows existing doors (L10, RUL104); it serves mission #1, since every
  fgOS-managed project gets the pin. Beyond-the-rule scan: no new grant, no global config (the pin goes only into
  project settings that fgOS already writes, per q-l3o3liskl6 scope), no locked law touched, nothing irreversible.
  The fallback "a CLI that cannot pin gets the trap check" was part of option A as chosen. Remaining gate: the owner
  marks the acceptance criteria.
- **2026-12-04, owner (chat):** "có, claude, codex, agy và omp nên xem là core". Criterion 6 is `[core]` for
  codex, agy and omp (Claude is already criterion 2); pi stays `[debt-ok]` as criterion 7. Discussion settled.

## Hand-off {#handoff}

- Outcome: agent shell tool calls in fgOS-managed projects run under one pinned bash, so bash-idiom snippets mean
  what agents intend, and tracked scripts name and keep to their shell.
- Constraints: D1-D4; extend `agent-hook-table` and the doctor registry, never a second door; no global or
  interactive-shell change; no skip switch in tests.
- Non-goals: Windows runtime work (p-ffz65fjo6u); policing every trap at run time; linting `docs/`/`plans/` proofs.
- Acceptance criteria (marked by the owner, round 5):
  1. `[core]` Trap report for zsh, bash 3.2/5, sh/dash, fish, PowerShell and Git Bash, each trap with a repro and repo evidence.
  2. `[core]` Claude Code pinned to absolute-path bash through fgOS-written project settings; the word-split proof prints `3` with `SHELL=zsh`.
  3. `[core]` Doctor row reports the pin path and version, and fails loudly when the pin or bash is missing.
  4. `[core]` Always-loaded rule (bash 3.2 floor, arrays or one per line, quoted expansions and globs).
  5. `[core]` `npm test` shebang check plus a CI shellcheck step, with the live scripts it flags fixed.
  6. `[core]` codex, agy and omp run their shell tool under the same bash, each through the settings fgOS writes for
     it. Where a CLI has no shell setting, the trap-check fallback in the existing PreToolUse shell door covers it,
     proven on the word-split case for that CLI.
  7. `[debt-ok]` The same pin, or the fallback, for pi.
  8. `[debt-ok]` A rule for Windows CLIs that run only PowerShell (under p-ffz65fjo6u).
- Open, for the planner: P1 (the exact pin setting per CLI), P7.
- Source: p-4pvvm7mrig.

discussion: settled

## 6. Thiết kế đã chốt {#design}

Two layers, one shell each, nothing guessed at run time.

1. **Agent layer (D1, D2).** When fgOS writes an agent CLI's project settings (the agent-hooks table in
   `packages/distribution`, which already writes the claude/codex/agy hook rows), it also pins that CLI's shell tool
   to bash: `CLAUDE_CODE_SHELL` in Claude Code's settings `env`, and the matching setting for every other CLI that has
   one (P1). A doctor row reports when the pin is missing or bash is not found, and never falls back silently (Alpine,
   busybox). A CLI that cannot pin its shell falls back to a trap check in the existing PreToolUse shell door
   (`main-checkout-delete-guard`'s tokenizer), scoped to that CLI only.
2. **Rule (D1).** A few always-loaded lines: "your shell tool runs bash; pass lists as arrays or one per line; quote
   every expansion; quote globs you do not mean to expand". It names bash 3.2 compatibility if P9 lands that way.
3. **Script layer (D2).** Every tracked shell script names its shell by shebang; `install.sh` and the CI scripts stay
   POSIX `sh`. A repo check in `npm test` (tool open, P5) enforces that the shebang is present and matches the
   syntax the file uses.
4. **Research report.** A trap catalogue for zsh, bash, sh/dash, fish and PowerShell (plus Git Bash on Windows), each
   trap with repo evidence. It is the reference the rule is written from.
5. **Proof.** At the lowest layer that can observe it: the pinned settings make the shell tool run
   `IDS="a b c"; for i in $IDS` as three iterations even when `$SHELL` is zsh.

```mermaid
flowchart LR
  A[agent writes bash] --> T{agent CLI shell tool}
  T -->|pinned by fgOS settings| B[bash]
  T -.->|CLI cannot pin| G[PreToolUse trap check<br/>shell-door tokenizer]
  S[tracked script] -->|shebang| SH[sh / bash]
  C[npm test script check] --> S
  D[doctor row: pin present, bash found] --> T
```

## 7. Danh mục hạng mục / task {#tasks}

### Trap research report {#task-trap-research}
- Goal: one catalogue of the traps that bite agent-written commands in zsh, bash (incl. 3.2), sh/dash, fish,
  PowerShell and Git Bash on Windows, as the backlog row lists them. Each trap gets a one-line repro and repo evidence:
  the §5 repros, the shaper's own `--include=*.rs` failure, the live scripts in P4.
- §6 item 4. D-IDs: D2. Sibling: feeds `#task-agent-shell-rule`.
- Verify: the report exists in the plan's reports dir and each trap row has a repro command and its output.

### Pin the agent shell to bash {#task-agent-shell-door}
- Goal: where fgOS writes agent CLI project settings (the agent-hooks table, `packages/distribution`), also pin the
  shell tool to the absolute bash path: `CLAUDE_CODE_SHELL` for Claude Code, plus the matching setting for each of
  codex, omp, pi and agy that has one (P1, facts phase). Add a doctor row in `doctor-registry.v1.json` that reports a
  missing pin or a missing bash, with path and version, and never falls back silently. A CLI that cannot pin gets the
  trap-check fallback in the existing PreToolUse shell door, for that CLI only.
- §6 items 1 and 5. D-IDs: D1, D2, P9. Sibling: the rule names what this pins.
- Verify (draft): with `SHELL=/usr/bin/zsh`, a Claude Code shell tool call through the generated settings runs
  `IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo $n` and prints `3`; the agent-hooks golden
  vectors include the pin row; `fgos doctor --json` shows the row ok.

### Always-loaded shell rule {#task-agent-shell-rule}
- Goal: a few lines in `core/instructions/`: "your shell tool runs bash (3.2 floor); pass lists as arrays or one per
  line; quote every expansion; quote globs you do not mean to expand". It also covers the fallback CLI and points
  to the report.
- §6 item 2. D-IDs: D1, P9.
- Verify: the effective-instructions build includes the unit; the instruction test that owns that build passes.

### Tracked-script check {#task-tracked-script-check}
- Goal: P5 (a) and (b). Fix the live scripts the check flags in the same change.
- §6 item 3. D-IDs: D2, P5.
- Verify: `npm test` passes with the shebang check; the CI shellcheck step is green on the in-scope list; a planted
  `#!/bin/sh` file using `[[` fails both.
