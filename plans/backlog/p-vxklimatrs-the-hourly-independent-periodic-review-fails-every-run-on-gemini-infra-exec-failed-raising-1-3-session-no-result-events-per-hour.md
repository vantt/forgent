---
id: p-vxklimatrs
title: The hourly independent periodic review fails every run on gemini (infra-exec-failed), raising 1-3 session-no-result events per hour
status: done
priority: P1
area: supervision
created: 2026-12-01
createdBy: supervisor:fgos-7unr@fg-server2
---

# Why

Supervision queue on 2026-12-01 held ~150 session-no-result events; the hourly adhoc periodic review unit (capability review) settles execution-failure on gemini/agy in ~7 s, then its fallbacks fail too (e.g. unit-run-1796087944701-1ac1c659). No review runs and the queue floods.

# Done when

The periodic review completes on a working executor, or is disarmed while no executor can serve it; a failing run raises at most one event per cause.

# Notes

Related: executor failover to the next pool member p-ppvhyiiwsq, queue size p-zhytdzq7x6.

Evidence 2026-12-01 (plan 261201-0831 closing report, event e85d4869b256f10d): every gemini attempt for code:implement failed because agy rejects the configured model `gemini-3.8-flash-high`, which no longer exists (agy offers Gemini 4 Hydrogen); then account `tetnu` hit its quota. This stale model id is the likely cause of the review failures above.

Supervisor, 2026-12-01 12:30: the review has failed every hour from 2026-11-30 22:17 to 2026-12-01 05:20 (8 runs in a row), alternating gemini `infra-exec-failed` and deepseek `infra-no-report`. The deepseek runs are the OpenRouter 402 credit refusal of p-h4iivn52op (unit-run-1796102459872-579ab674: 340 "requires more credits" lines, max_tokens 907608). After that run the keeper also raised `needs-judgement` `keeper-failed:session-start-exit-2` on the same run ref (event 8b901bba1491de58). Fixing the gemini model id alone leaves the deepseek half failing until p-h4iivn52op lands or the balance is topped up.

Supervisor, 2026-12-07 09:50 (+07): two new causes, neither the earlier ones. unit-run-1796610886280-23a87778: the deepseek and glm pi seats (OpenRouter) each ended "Connection error." within 4-6 ms after 3 retries, so the sandboxed review seat likely has no network to OpenRouter; the claude fallback then ran 10 minutes and ended `abandoned-not-started` / `start-refused:no-envelope` ("the controller ended before it wrote the envelope"). Evidence: `.fgos/assignments/unit-run-1796610886280-23a87778/producer/{1,1-fb1,1-fb2}/runs/01/`.

Plan 261205-1653 (2026-12-07): landed in 8632d54eae and 80bab3b416; the watcher starts no review while decide says nothing in the review pool can bind, and raises one review-unbindable event per cause.
