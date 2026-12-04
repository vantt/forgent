---
id: p-4pvvm7mrig
title: Agent shell snippets break on shell differences (zsh does not word-split a variable); research the traps of zsh, bash, sh, fish and PowerShell and fix them at the root (shell, priority high)
status: proposed
priority: P1
area: unplaced
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

The owner sees this often: an agent wrote a wait loop over a space-separated string variable, zsh did not split it on spaces, the loop sent all six ticket ids as one id, and the agent reran it under bash. The user shell is zsh while scripts and hooks run under bash, sh or dash, so the same text means different things. Each occurrence costs a wasted run and may act on a wrong id.

# Done when

A research report lists the shell traps that bite agent-written commands across zsh, bash, sh/dash, fish and PowerShell (word splitting, globbing and no-match errors, array indexing from 0 or 1, read and local, echo and printf escapes, [[ ]] versus test, quoting, set -e and pipefail, command substitution, env and cwd persistence, path and line-ending differences on Windows), each with evidence from this repo's scripts and hooks. From it, one rule and one door settle the fix: agents use arrays or one-per-line input and quoted expansion, scripts run under a named shell by shebang, and a repo check or lint (for example shellcheck) catches the known traps in tracked scripts. A test or check proves the rule on at least the zsh word-splitting case.

# Notes

Owner request 2026-12-04. Needs a shaper discussion first: where the rule lives (an always-loaded instruction, the Bash tool guidance, a lint in npm test) is a design choice, and Windows support (p-ffz65fjo6u) widens the shell set. Check the shell scripts under scripts/, .githooks/ and install.sh for the same traps.
