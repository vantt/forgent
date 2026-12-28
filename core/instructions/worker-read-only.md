---
id: worker-read-only
kind: boundary
owner: core
scope: repo
mode: append
specificity: 10
title: Read-only worker
description: A read-only seat changes nothing in the workspace and still writes its result files
lifecycle: live
valid_from: 2026-12-25
when:
  sessionType: [worker]
  seatWrites: [read-only]
---

# Read-only worker

This operation is read-only: change nothing in the workspace. Your result files are the exception: they sit outside the workspace and writing them is required, not a breach of read-only.
