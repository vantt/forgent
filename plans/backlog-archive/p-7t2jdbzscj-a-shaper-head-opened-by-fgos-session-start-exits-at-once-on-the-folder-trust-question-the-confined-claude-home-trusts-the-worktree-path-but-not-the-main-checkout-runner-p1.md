---
id: p-7t2jdbzscj
title: "A shaper head opened by fgos session start exits at once on the folder-trust question: the confined claude home trusts the worktree path but not the main checkout (runner, P1)"
status: done
statusC: done
priority: P1
area: runner
workType: task
created: 2026-12-19
createdBy: agent:claude-olc4@fg-server
---

# Why

fgos session start shaper --name <ds-id> opens a pane whose cwd is the discussion's linked worktree (.../forgent-worktrees/ds-...). The pane shows 'Trust this repository? /home/vantt/projects/forgent, Opened from <worktree>' with 'No, exit' as the default, and the session is cancelled within 1-6 seconds (exit 143, no transcript); seven attempts, three by the owner, one after trusting the worktree path by hand in the owner's own store (no effect: the head reads its own private .claude.json). Planner and lead heads, whose cwd is the main checkout, never see it. Cause, from the code: packages/execution/engine/src/confinement/driver/bwrap.rs seed_private_claude_trust seeds trust for cwd and each --add-dir through seed_claude_config_trust(config, dir, root, operator_store), which writes the entry for `dir` (the worktree path) only; the owner root that trust_roots derives (the main checkout of a linked worktree) is never written, and the claude CLI checks the main checkout for a linked worktree. Friction record rnd:4e9b52cffe2c26c038a4001af0176ff7 (signature head-session-cancelled-at-start) holds the screen capture and run-dir evidence.

# Done when

In the private claude config of a confined launch whose cwd is a linked worktree, trust is also written for each derived root that the operator already trusts (the main checkout), through the same one seed and never for a root the operator does not trust; the existing test about workspace and added-dir trust stays green and a new test with a real linked worktree proves the main checkout carries trust and an untrusted main checkout still yields none. After the next activated release `fgos session start shaper --name <ds-id>` keeps its pane open at the first prompt (a live-proof follow-up, owner: the lead). Secondary, only if the first fix is not enough on the live check: whether the launcher presses Enter on the trust screen.

# Notes

Unverified: that the CLI's check is keyed to the main checkout (the dialog text names it and planner heads with cwd = main checkout pass); the live check settles it. Also noted from the same attempts: `fgos session start` answers started and exit 0 although the head is cancelled seconds later; and --help does not say a shaper name must start with a discussion id. Those two are for separate rows if the owner wants them.
