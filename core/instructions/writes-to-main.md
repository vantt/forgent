---
id: writes-to-main
kind: boundary
owner: core
scope: repo
mode: append
specificity: 10
title: Writes to Main
description: Land on main only what another session must rely on later; progress, waiting and review notes go to the event store or untracked files
lifecycle: live
valid_from: 2026-11-26
---

# Writes to Main

Land on main only what another session must rely on later: code, a settled decision, or a backlog row's prose; never a wake or progress report, a "waiting" or "parked" note, a discussion round, a review note or an owner answer the question store already holds.
A status, a claim or a link is not landed at all: it is a fact written through the work-item door (`fgos backlog set|link|claim`), which makes no commit, and the file it renders (`plan.md`'s frontmatter, a phase table, `plans/backlog.md`) is rendered and landed by `fgos backlog checkpoint`, once, at a checkpoint.
Every commit on main passes the land door's merge slot and gate, so each one makes every other head's land wait or rerun; on 2026-11-25 main took about 21 commits an hour, 88% of them not code, and lands starved.
Put the rest where it already lives: the event store (`fgos supervisor raise`, `fgos questions`), or a local file that stays untracked (wake reports are in `.gitignore`).
When a record must reach main, land it once at a checkpoint (a phase `done`, a discussion settled or paused), not once per step.
Never leave an edit uncommitted in the main checkout while you wait: land it or restore it, because a dirty tracked file there refuses every land that writes the same path.
