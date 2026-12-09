---
id: p-bssnrehp7e
title: "`ak update` for claude-code re-adds every AgentKit hook as a second registration in `.claude/settings.json`"
status: proposed
priority: P2
area: packaging-distribution
created: 2026-11-09
---

# Why

The tracked file wraps each AgentKit hook as `P=…; [ -f "$P" ] || exit 0; exec node "$P"` so worktrees without `.claude/hooks` do not fail (commit 036884908); ak 3.0.0 does not recognise that form and appends its own unguarded `node …` entry, so 18 hooks would run twice per event. Found upgrading ak to v3 (2026-11-09) and folded back by hand.

# Done when

After `ak update --target claude-code --yes`, each `.claude/hooks/*.cjs` is registered once per event in `.claude/settings.json`, and a worktree without `.claude/hooks` still runs hooks without error

# Notes

Migrated from the legacy backlog table. Original status: proposed.

2026-12-08: progress on `stabilize-install-and-other-projects/w1` (7c07c30ccc, b2931f3c34): doctor row `agent-hooks-not-duplicated` finds a hook command registered twice for one event and matcher; its fix removes only fgOS's own extra copies and keeps a backup, and only warns about another tool's. Remains open: `ak update` itself still appends its unguarded entry, and the two ak-owned duplicate `UserPromptSubmit` hooks in the tracked `.claude/settings.json` (`secret-output-guardrail.cjs`, `simplify-gate.cjs`) need an `ak` fix or an owner edit.

2026-12-09, plan 261205-1709-stabilize-install-and-other-projects: Progress (fgOS side): doctor row `agent-hooks-not-duplicated` finds duplicate hook entries; its fix removes only fgOS's own extra copies and reports others (7c07c30ccc, b2931f3c34). Open: `ak` still re-appends its entries; two ak-owned duplicates remain in tracked `.claude/settings.json` (`secret-output-guardrail.cjs`, `simplify-gate.cjs`). Gate green: `c-23790-1796780005420` on main `2c9a355890`.
