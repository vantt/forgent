---
id: p-6e3y2pc47z
title: "Orchestration reacts faster: stop false wakes, lost causes and stuck admissions (one plan over the bounded keeper, watcher, wake and review fixes)"
status: done
statusC: done
priority: P1
area: supervision
workType: task
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-gbuq@fg-server
---

# Why

The owner finds orchestration heavy and slow to react. A re-check of 21 open rows on main at 9f17945b00 (2026-12-20) found 12 still open, each a bounded fix with no design discussion needed, mostly in packages/supervision/rust and apps/fgos/src/wiring/supervision.rs. They share one effect: a wake, a start or an admission is spent on a false event or fails with its cause dropped. Ordered by impact: (1) p-7km3tedgez keeper/supervisor starts refused (71 refused against 12 started in one day on 2026-12-17) and the refusal message is dropped by refusal_code_of; (2) p-4zk57qmynl a gone planner's claim blocks admission until a manual release, twice on 2026-12-19; (3) p-pyzphtk4ru plus p-cl3rqf4sdb the periodic review retries every tick on failure and its claude seat allows no fgos read verb, so review-due is switched off in the committed .fgos/config.yaml; (4) p-22ej6x7loc plus p-5qreqhts4k keeper.rs:243 raises needs-missing whenever a record has no needs, whatever the reason; (5) p-kd6dthfwkq session-no-result counts every settled run; (6) p-mxd3twqmkt about 17 watcher.rs error paths record no problem text; (7) p-yvrredtequ a consumed rotation handoff is injected into every later head start; (8) p-5lzbe67n7y keeper mail refused sender-share-full drops answered-question resumes; (9) p-7hr52jdvbi the keeper plans a row that a plan holds only by footprint.

# Done when

Each of the nine items above has one owning proof at its lowest layer, and its source row closes through this plan. Four closes need only a check: p-ksba6jri66 (prove with one test that a done plan raises no stall event, else fix), p-hiuuaescu3 (one live review on the current release reaches a model), p-f3vvnxyd43 (documented in packaging-distribution spec by b68db60b60) and p-u7t6ws4ezy (the identity lookup is in-process now, 0.14 to 0.44 s measured), plus p-r3qqgwtcai as superseded by the trunk-transaction-only land. watcher.actions.review-due is back to start-review in committed config once the review stops retrying on failure.

# Notes

Out of scope, each needs its own thread: p-jeiiqpugwc (cause of mixed pane output not found, needs investigation), p-whvn2fgyep (no per-message delivery record exists, needs a small design first), p-sdwybf7yre and p-2wb2lfgky3 (open design choices), p-lkzx3oygy4 (a quality guard, not reaction speed). Verification found by three read-only agents; per-row evidence is in the conversation of 2026-12-20 and in each row's body. For p-7km3tedgez the cause of start-refused on fg-server2 is still unknown: the fix here is to carry the start door's message into the wake record and the queue event, and the cause is diagnosed from that data. Beware that the review-due change touches .fgos/config.yaml, a protected config path: ask once before ready.
