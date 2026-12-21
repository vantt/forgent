---
id: ds-43hlqp2ymv
title: "Startup-token metric: where to measure each agent session's first-turn input tokens, per persona, agent CLI and source"
status: open
source:
  - p-r6jn7tmawe
created: 2026-12-21
---

discussion: open

## 1. Trạng thái hiện tại

Opened 2026-12-21 for backlog row `p-r6jn7tmawe`, which the fast-lane lead withdrew as not small (plan `261221-1636-fast-p-r6jn7tmawe`). The owner chose to send it to a shaper.

## 2. Mục tiêu & đề bài

Declare a startup-token metric kind whose writer logs each agent session's first-turn input tokens by persona, agent CLI and source, then report a baseline.

## 3. Vấn đề rõ / chưa rõ

Facts the lead found (to verify, not yet settled):

- The row's Done-when says the writer runs on session start, but provider first-turn input tokens exist only after the first model response. The hook point must be chosen: a post-first-turn hook, or projecting transcripts the way `fgos.session.usage` does in `packages/observe/rust/src/sources/transcript_records.rs` (today it sums whole sessions, Claude only, with no persona).
- Per-CLI coverage (Codex, omp, pi, agy) needs one transcript reader each.
- The breakdown by source (skill catalog, tool schemas, hook output) is not measured anywhere; only instruction bytes exist in `fgos.start.context`.
- The baseline report needs real starts per persona.
- The lead's estimate: more than 6 files and likely a hook-config change. Its plan claim was also refused with `deviation-why-required` (advised row `p-32aibvgmma`).

## 4. Quyết định đã chốt

None yet.

## 5. Q&A log

None yet.

## 6. Thiết kế đã chốt {#design}

None yet.

## 7. Danh mục hạng mục / task {#tasks}

None yet.
