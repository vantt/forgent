---
name: fgos-lock-fence
user-invocable: false
description: >-
  Recover from a registry lock a wedged process keeps, when fgos land, fgos
  worktree or fgos main-checkout-reset fail with "lock-held" (exit 7) and the
  holder is not making progress. Use when a land or a checkout change is
  refused because another process holds the main checkout, a merge slot or
  the worktree-admin lock for longer than its work explains. Examples:
  "worktree create failed with lock held", "reset refused: main checkout
  locked", "land waits on a merge slot forever".
---

This is a generated thin wrapper (tsk-1qi) -- do not edit directly, edit the source instead.
The real skill content lives at `../../../.agents/skills/fgos-lock-fence/SKILL.md`, an assembled projection whose generated header identifies its canonical source.
Read that file and follow it directly.
