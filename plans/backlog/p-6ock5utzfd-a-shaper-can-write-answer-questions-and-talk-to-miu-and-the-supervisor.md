---
id: p-6ock5utzfd
title: "A shaper can write its files, land its own discussion branch, answer questions, and talk directly to Miu and the supervisor (shaper grants, priority P1; source: owner via Miu, 2026-11-29)"
status: proposed
priority: P1
area: session-host
created: 2026-11-29
---

# Why

Owner order 2026-11-29: give the shaper the right to write and answer questions, and to talk directly to Miu and the supervisor. On 2026-11-29 the shapers could not finish on their own. A settled discussion could not be landed: a plain `fgos land --branch` answered `discussion-not-found` when the directory existed only on the branch, and `--footprint` was refused `bad-args` because it is the host's to set. A supervisor raise was refused in a worktree that carried an untracked `.fgos/installation`. Owner answers typed into shaper panes were never submitted, and the question store still held them. The shapers had to mail Miu, who cannot write git either, and the supervisor may not land branches.

# Done when

1. A shaper can land its own settled discussion branch, including the footprint its own directory needs, without an unconfined session.
2. A shaper holds the grant to record the owner's answer to a question of its own discussion through the answer door, so an answer the owner gives in its pane reaches the store and is never lost; it can also write the files of its own discussion.
3. A shaper can send mail to Miu and to the supervisor and be read at the next tool call, and a refusal names the missing grant.
4. One owning proof per behaviour, plus one live probe from a confined shaper.

# Notes

Related: p-7voq66pfrn (no head can create a discussion), p-5nma4otpmf (a branch land refuses on an untracked plan file it does not touch), p-nnaksnxtwu (every head can speak up; done). Check what p-nnaksnxtwu already delivered for shapers before planning, and reuse it. Her verbs and the shaper's grants are the rows of GRANTS in src/session-host/head-grants.mjs. The owner confirmed 2026-11-29: the shaper needs the grant to record the owner's answer. Recording what the owner said is not the shaper deciding for the owner.
