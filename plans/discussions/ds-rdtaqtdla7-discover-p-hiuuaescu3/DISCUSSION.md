---
id: ds-rdtaqtdla7
title: "Discovery: The hourly periodic review still binds to gemini and dies before reaching a model on rc.18 (run-error not-sent in 0.3 s, or infra-exec-failed), so no review returns a claim"
status: open
source:
  - p-hiuuaescu3
created: 2026-12-24
case: wf-run-1798115883865-d1f8655f
---

# Discovery: The hourly periodic review still binds to gemini and dies before reaching a model on rc.18 (run-error not-sent in 0.3 s, or infra-exec-failed), so no review returns a claim

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> `decide --for review` still answers selector.unregistered, so review still binds through the tier fallback, where gemini came first on 2026-12-21. Gemini itself completes other runs today. The one retained periodic review run since mid-December (2026-12-21) ended run-error/not-sent, and the watcher log written 41 ms after it settled says the free-disk floor refused it, not gemini. No later review run was found, so the item's symptom is neither reproduced nor disproved on rc.53.

**Open: the missing point**

> One watcher-started periodic review on the current release, observed to its end, to show whether an executor-side failure still exists. Without it the change (none, a registered `review` capability preferring another executor, or a fix to the gemini seat or the event raising) cannot be chosen. Also open: (a) why no review run appears after 2026-12-21 although review-due is set to start-review; (b) plan 261220-1401 expects the live review to settle on the claude seat while the route tries gemini first; (c) which events a spawn-failed review raises, because session-no-result groups by run, not by cause. Disk now shows 89G free, so the 12-21 refusal would not recur for that reason at this moment.

**Evidence**

> live `fgos dispatch decide --for review --json` on 2026-12-24 - mechanism unavailable, configured false, reasonCodes selector.unregistered
> packages/supervision/rust/src/keep.rs:133 - the watcher runs `fgos run <brief> --capability review --json`
> apps/fgos/src/wiring/supervision.rs:5387 - unbindable_cause_of answers None when configured is false, so the unbindable guard cannot fire for this route
> .fgos/assignments/unit-run-1797818727731-e1f88699/producer/1/runs/01/dispatch-plan.json:37 - executor gemini from seat-binding tierFallback.standard, model gemini-4-hydrogen-medium
> .fgos/assignments/unit-run-1797818727731-e1f88699/unit-summary.json:12 - infrastructureReason run-error, settled 2026-12-21T02:05:27.887Z, no seats
> .fgos/runtime/watcher/review-1797818695.log:1 - 'fgos: held-low-disk: 16 GiB free, floor 20 GiB', file mtime 2026-12-21 09:05:27.928 +0700
> .fgos/assignments/unit-run-1798104380889-b46c58c3/producer/1/runs/01/result.json - executor gemini, gemini-4-hydrogen-medium, status completed
> core/watcher/definitions/session-no-result.query.json - groups fgos.run.settled by subject.id, excluding pass and findings verdicts
> plans/261220-1401-orchestration-reacts-faster/reports/closing.md:19 - p-hiuuaescu3 is left as live-proof debt: one watcher-started review must settle on the claude seat
> `ls` of the three rc.18 run directories named in the item - none exists any more, so their causes cannot be re-read

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The hourly periodic review still binds to gemini and dies before reaching a model on rc.18 (run-error not-sent in 0.3 s, or infra-exec-failed), so no review returns a claim
> 
> 
> # Why
> 
> Three watcher review runs on rc.18 failed in infrastructure: unit-run-1796763877886-f0f4bce5 (21:04Z, run-error, delivery not-sent, 0.4 s), unit-run-1796767557801-b48af3a7 (22:07Z, infra-exec-failed, gemini-4-hydrogen-medium, account tetnu, 98 s, empty output) and unit-run-1796771151833-46064ae9 (23:05Z, run-error, not-sent, 0.3 s). The dispatch plan binds executor gemini through seat-binding tierFallback.standard because `decide --for review` answers selector.unregistered. The unbindable guard of p-vxklimatrs does not fire because gemini binds and fails only at run time. Core criterion 8 of plan 261208-1813-no-waiting-on-people cannot be proven until one review reaches a model.
> 
> # Done when
> 
> One watcher-started periodic review on the current release reaches a model and returns a result claim, and a review whose executor fails at spawn raises at most one event per cause.
> 
> # Notes
> 
> Recurrence of p-vxklimatrs (done) with a new cause. Related: p-ate7pcs23w (claude fallback refused in an untrusted folder), p-k264v7n6an. Raised by help event 1c6975b6dd03642a from the 261208-1813 lead.

**Open point**

> One watcher-started periodic review on the current release, observed to its end, to show whether an executor-side failure still exists. Without it the change (none, a registered `review` capability preferring another executor, or a fix to the gemini seat or the event raising) cannot be chosen. Also open: (a) why no review run appears after 2026-12-21 although review-due is set to start-review; (b) plan 261220-1401 expects the live review to settle on the claude seat while the route tries gemini first; (c) which events a spawn-failed review raises, because session-no-result groups by run, not by cause. Disk now shows 89G free, so the 12-21 refusal would not recur for that reason at this moment.

Source: p-hiuuaescu3
