---
id: ds-sk6z2kthec
title: "Release check and release run stop filling disk and memory"
status: open
source:
  - p-4bz6upn27k
  - p-ibbgkehpsx
  - p-444wtbb46w
created: 2026-11-29
---

discussion: open

## Why open

Owner order (2026-11-29 18:10, relayed by lead:SUPERVISOR), priority P1. ds-sk6z2kthec

Shape it to a settled hand-off (outcome, constraints, non-goals, acceptance criteria marked core or debt-ok), then raise it settled. Facts are in the source backlog rows.
created: 2026-11-29
---

discussion: open

## Why open

Owner order (2026-11-29 18:10, relayed by lead:SUPERVISOR), priority P1. Today there were about 7 OOM kills and 4 disk-near-full events from parallel full gates, and lead:SUPERVISOR built releases by hand. Rows: release-check leaves its 14 to 50 GB checkout behind (p-4bz6upn27k); a shared build cache (p-ibbgkehpsx); release run ends runner-gone (p-444wtbb46w).

Shape it to a settled hand-off (outcome, constraints, non-goals, acceptance criteria marked core or debt-ok), then raise it settled. Facts are in the source backlog rows.
