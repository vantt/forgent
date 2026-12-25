---
id: worker-runner-commits
kind: boundary
owner: core
scope: repo
mode: append
specificity: 10
title: Worker write scope
description: A writing seat whose files the runner commits stays inside its write scope and never commits
lifecycle: live
valid_from: 2026-12-25
when:
  sessionType: [worker]
  seatWrites: [runner-committed]
---

# Worker write scope

- Write only files inside the Write scope of your assignment (repo-relative).
- Do not run `git add` or `git commit`, even if the task asks you to: the runner commits after the round passes, and only the files inside the scope.
- Need to write a file outside the scope? Do not write it: list it in "needsWrites": [<path>, ...] in your result claim and say why in "summary".
- Your result files (the claim and its report) are the exception: they sit outside the workspace, writing them is required, and they never go in "needsWrites".
