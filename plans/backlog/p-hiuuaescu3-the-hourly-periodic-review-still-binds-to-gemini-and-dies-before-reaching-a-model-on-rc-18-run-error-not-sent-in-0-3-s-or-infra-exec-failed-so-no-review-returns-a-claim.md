---
id: p-hiuuaescu3
title: The hourly periodic review still binds to gemini and dies before reaching a model on rc.18 (run-error not-sent in 0.3 s, or infra-exec-failed), so no review returns a claim
status: proposed
priority: P1
area: supervision
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-08
createdBy: supervisor:fgos-qss4@fg-server2
---

# Why

Three watcher review runs on rc.18 failed in infrastructure: unit-run-1796763877886-f0f4bce5 (21:04Z, run-error, delivery not-sent, 0.4 s), unit-run-1796767557801-b48af3a7 (22:07Z, infra-exec-failed, gemini-4-hydrogen-medium, account tetnu, 98 s, empty output) and unit-run-1796771151833-46064ae9 (23:05Z, run-error, not-sent, 0.3 s). The dispatch plan binds executor gemini through seat-binding tierFallback.standard because `decide --for review` answers selector.unregistered. The unbindable guard of p-vxklimatrs does not fire because gemini binds and fails only at run time. Core criterion 8 of plan 261208-1813-no-waiting-on-people cannot be proven until one review reaches a model.

# Done when

One watcher-started periodic review on the current release reaches a model and returns a result claim, and a review whose executor fails at spawn raises at most one event per cause.

# Notes

Recurrence of p-vxklimatrs (done) with a new cause. Related: p-ate7pcs23w (claude fallback refused in an untrusted folder), p-k264v7n6an. Raised by help event 1c6975b6dd03642a from the 261208-1813 lead.
