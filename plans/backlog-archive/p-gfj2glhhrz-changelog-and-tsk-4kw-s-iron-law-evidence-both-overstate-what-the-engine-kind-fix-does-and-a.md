---
id: p-gfj2glhhrz
title: CHANGELOG and tsk-4kw's Iron Law evidence both overstate what the engine-kind fix does, and a
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

CHANGELOG and tsk-4kw's Iron Law evidence both overstate what the engine-kind fix does, and a residual gap they hide is still open. tsk-4kw tagged sync-root and promote-to-component decisions kind engine so they stop satisfying the retrospective gate, and both the Unreleased Fixed entry in CHANGELOG.md and docs/history/tsk-4kw/iron-law-evidence.md state that items which were relying on this to pass will now be held at cleanup until real synthesis happens. That is false. The event log is append-only and replay folds each decision exactly as it was written, so every decision recorded before the fix keeps kind design forever. The fix is forward-only: it stops NEW sync-root and promote-to-component records from falsely satisfying the gate, and changes nothing for records already on disk. Verified on the live view immediately after the merge landed at bc25a194: the three items the pre-merge probe predicted would flip, tsk-25b, tsk-2mt and tsk-tku, all still return checkRetrospectiveContent ok true, with folded decision kinds design among them. The probe that produced the number 3 simulated the tag over historical records, which measures a counterfactual and is a sound way to bound the risk of the change, but it was then written up as a claim about real future behavior, which it never supported. Two things to fix, and they are different sizes. First and small: correct the wording in CHANGELOG.md and in docs/history/tsk-4kw/iron-law-evidence.md to say the change is forward-only and that pre-existing records are unaffected, so nobody reads either document and believes an audit already happened. Second and larger, needing its own shaping rather than a patch here: decide what should happen to items that already carry a falsely design-tagged mechanical record. Options include leaving them, a one-off migration that retags historical sync-root and promote-to-component decision events, or having checkRetrospectiveContent also refuse a decision whose text matches those two verbs regardless of kind. That is a real product decision about rewriting versus reinterpreting history and should not be chosen inside a wording fix. Found by verifying the merge result rather than trusting the merge report.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-33w9
old status: todo
kind: bug
deps: none
refs: none
