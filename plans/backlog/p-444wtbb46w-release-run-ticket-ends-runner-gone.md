---
id: p-444wtbb46w
title: "A supervisor's fgos release run ticket ends runner-gone twice in a row: the release runner process is lost before any check runs (release, priority high; source: supervisor wake 2026-11-28 23:36)"
status: proposed
priority: P1
area: release
created: 2026-11-28
---

# Why

Two consecutive `fgos release run` tickets from the confined supervisor on fg-server2 ended `state: failed, code: runner-gone` (c-4166695-1795882832876 started 16:20Z, c-1032199-1795883303444 started 16:28Z). Neither reached a check, so no release can be cut from the supervisor door. Evidence: `plans/reports/supervisor-261128-2330-wake-drain.md`, `plans/reports/supervisor-261128-2336-wake-drain.md`.

# Done when

A release run started by the supervisor either completes or settles with a code naming the real cause, and a test proves a runner lost mid-run is reported with that cause.

# Notes

Opened by the supervisor, 2026-11-28. Releases from the supervisor are paused until one attempt after plan 261128-2236 phase 2 lands.

Evidence 2026-11-29 (supervisor wake 23:31): five more tickets from the supervisor (c-630449, c-3211225, c-4191588, c-1536421 and earlier) ended `runner-gone`, and every one was left running when its wake ended with `fgos supervisor done`. The only tickets that settled (c-3793525, about 19 min; c-420473, 26 min) were waited on in place with `fgos request result --wait`. So the release runner most likely dies with the supervisor's wake session. c-420473 then settled `rollback-failed` ("apply exited 1; rollback exited 1"), coordination-help 4aa88f26d2e3d601. Report: `plans/reports/supervisor-261129-2331-wake-drain.md`.
