---
id: p-kwtsasz3py
title: fgos session finish refuses a delivered shaper worktree because of the untracked .fgos/installation link and a stale origin/main ref
status: proposed
area: session-host
workType: bug
created: 2026-12-24
createdBy: shaper:fgos-cd4q@fg-server
---

# Why

On 2026-12-24 `fgos session finish` answered finish-outstanding for head:shaper-ds-63c3ts2sea after its branch had landed. (1) `has uncommitted changes`: the only entry of `git status` was the untracked symlink `.fgos/installation`, already there when the session opened. `.gitignore` carries `.fgos/installation/`, and a pattern with a trailing slash does not match a symlink. (2) `has commits that are not in the trunk`: origin main was at the land commit d35c721c98 (git ls-remote), but the local origin/main ref was still 5a8c496232, and a confined head cannot fetch (FETCH_HEAD is on a read-only file system). The head cannot clear either one itself, so a finished session stays open until someone steps in.

# Done when

A confined shaper head whose discussion branch has landed, with a worktree holding nothing of its own but the `.fgos/installation` link, gets FINISHED from `fgos session finish` without a manual fetch or cleanup. A worktree with a real uncommitted file or an unlanded commit is still refused. A test covers both.

# Notes

The check is `worktree_work` in apps/fgos/src/wiring/head_relay.rs. Not checked: why the land left the local origin/main ref behind, and which code creates the link. Found while closing discussion ds-63c3ts2sea.
