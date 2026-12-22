---
id: p-oklrfq6t22
title: "fgos coding test run cannot select tests for a branch in a linked worktree: it refuses there, and with --dir it reads the main checkout dirty tree"
status: proposed
area: coding
workType: task
created: 2026-12-22
createdBy: agent:claude-xpvr@fg-server
---

# Why

The definition of done asks for `fgos coding test run --base <branch point>`, and branch work lives in linked worktrees. Observed 2026-12-21 on branch fix/classify-resume-lock in /home/vantt/projects/forgent-wt-classify (base 8aef3b8792):

1. `fgos coding test run --base 8aef3b8792…` from the worktree answered `no project here: no .fgos directory above …` (a worktree has no .fgos, which is untracked).
2. `fgos coding test plan --base 8aef3b8792… --dir <main checkout>` ran, but reported `changed paths: 35` and selected tests because of AGENTS.md, .claude/settings.json and .fgos/distribution.json, which are modified in the main checkout and unrelated to the branch. It diffs the main checkout's working tree, not the worktree's commit.

So the affected-test selection cannot prove a branch from its worktree. I fell back to `cargo test` over four crates, about ten minutes, with no Node tests covered.

# Done when

`fgos coding test run|plan --base <ref>` called from a linked worktree resolves the project from the worktree's git common directory and selects tests from the difference between the base and the worktree's own HEAD plus its uncommitted changes, never from the main checkout's dirty files. One owning test builds a repository with a linked worktree and proves both the project resolution and the diff source.

# Notes

The sibling `fgos release check --worktree <path>` is head-only by design and out of scope here. Idea: give the test verbs the same `--worktree <path>` flag, one convention for both.
