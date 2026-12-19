---
id: p-tdsq6msanu
title: A land that carries several plans files a both-sides owner question under the wrong plan, so the drain of moot questions can cancel a live one
status: done
statusC: done
priority: P2
area: work-item
workType: task
parent: p-u6geosaqa2
created: 2026-12-15
createdBy: supervisor:fgos-e2b4@fg-server2
---

# Why

The land's reverse load asks one question per field changed both in a plan file and in the store, but takes the question's ref from the paths the land is committing, not from the plan whose field conflicts. Seen 2026-12-15: question q-ppq2j2nyck is about the status of running plan 261215-2006-plan-close-brings-source-rows-to-done, yet its ref is plan:261124-1853-confinement-to-rust, which is done. The supervisor cancels open questions whose ref is a done plan, so a question about a running plan can be cancelled unseen, and priority by ref is wrong too.

# Done when

When a land carrying two or more plans meets a both-sides field, the question's ref names the plan whose field conflicts; the existing proof of the land's both-sides questions covers a land of two plans where the conflicting one is not first.

# Notes

apps/fgos/src/wiring/session_write_publish.rs: the both-sides loop sets question.reference with question_ref(request.committing, ...) although the conflicting path is in scope in the same loop. Evidence commit 5951fd95d7 (12 plan.md files). Found by reading the code, not by a reproduction. Until fixed, compare a question's headline with its ref before cancelling it as moot.
