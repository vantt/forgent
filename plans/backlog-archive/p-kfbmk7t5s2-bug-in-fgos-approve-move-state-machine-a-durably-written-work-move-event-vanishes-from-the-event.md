---
id: p-kfbmk7t5s2
title: "Bug in fgos approve/move state machine: a durably-written work.move event vanishes from the event…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug in fgos approve/move state machine: a durably-written work.move event vanishes from the event log within ~1 minute, then the next fgos approve call crashes with a raw CAS error instead of a clean block. Repro: get an item stuck in a merge-failed-unclassified block caused by live .fgos/ event-log dirt on the main checkout (easy to trigger since fgOS's own CLI calls constantly append to .fgos/events/<writer>-*.jsonl on the main checkout, and approve's git merge --no-commit --no-ff refuses outright on any dirty tracked path under .fgos/). Then loop `fgos move <id> --to awaiting-approval --expect blocked` followed immediately by `fgos approve <id> --acknowledge-iron-law` a few times in quick succession. Observed on item tsk-3uc (forgentX repo): fgos move returned success JSON with a seq that was NOT actually written durably in two calls (confirmed via direct grep of .fgos/events/*.jsonl raw files, not fgos list, which itself appeared to show the moved status even when the underlying event never landed). On a later call a real event DID land (seq 16, work.move to awaiting-approval, confirmed present in the raw log via grep immediately after). Within about a minute, after fgos approve failed again with the same recurring merge-failed-unclassified reason, that same seq-16 event had disappeared entirely from the raw event log (rechecked twice, gone both times, not present in any .fgos/events/archive/ or baseline-*.jsonl file either). The very next fgos approve call then crashed with the message `fgos: transitionWork: expected status "awaiting-approval" for work "tsk-3uc" but found "blocked" — refusing to overwrite blindly` and exit code 3 -- this is a raw uncaught-looking error, not the normal structured {to:"blocked", reason:...} JSON envelope approve produces for every other classified block reason (merge-conflict, verify-fail-post-merge, etc). No other session or agent was touching this item (explicitly confirmed with the user before the final repro). Suspected but NOT verified root cause: approve's own internal retry/cleanup path on a second consecutive merge failure may perform a git-level reset/checkout under .fgos/ that discards a just-appended live event before its own second internal precondition re-check runs, producing the CAS mismatch -- needs real source-level investigation in src/runner/merge.mjs (mergeRunnerItemLocked area) and src/state/store.mjs (transitionWork). Impact: approve/move become unusable for an item stuck in repeated merge-failed-unclassified blocks -- forces a manual git-merge bypass of the whole approve verb to land the item, skipping approve's blast-radius display, verify re-run, and proper mergedSha/mergedInto metadata recording. Evidence: forgentX repo, item id tsk-3uc, event-log seq 12-17 in .fgos/events/f9ffb383-f6a6-4b9c-b9c6-e3a1cc338244-*.jsonl, decision log entries on tsk-3uc at 2026-08-27T03:00:44Z and 2026-08-27T03:21:21Z narrate the full timeline. Workaround used: manual git merge --no-commit --no-ff, manual .fgos/ conflict resolution keeping main's own current content per ADR0020, full npm test (4238 pass), manual commit (36433e5), then fgos move --to delivered directly, each move step verified against the raw event log rather than trusting the CLI's JSON response.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5rg
old status: todo
kind: bug
deps: tsk-tr9, tsk-4uv, tsk-3rg5
refs: none
