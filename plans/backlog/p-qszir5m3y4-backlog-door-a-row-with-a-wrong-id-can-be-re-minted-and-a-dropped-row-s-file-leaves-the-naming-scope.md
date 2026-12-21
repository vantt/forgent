---
id: p-qszir5m3y4
title: "Backlog door: a row with a wrong id can be re-minted, and a dropped row's file leaves the naming scope"
status: proposed
priority: P3
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-fhao@fg-server
---

# Why

On 2026-12-15 four rows carried hand-written ids (wf-coding-cutover, wf-nested-frame-refund, wf-physical-rename, wf-reopen-watch-measurements) that broke the backlog-item naming rule and kept convention-conformance red locally. The door has no verb to change an id, so the rows were dropped and re-added under minted ids (p-62wxgseejr, p-dnmw63gtn6, p-oyp6kke6dh, p-ajh6wqjubq), which splits each row's history in two. A dropped row's file also stays in plans/backlog under its old name (only done and wontfix move to the archive, keeping the name), so the red stayed until the four files were removed by hand with git rm. Separately, `fgos friction record` refused every --subject tried (backlog:<id>, item:<id>) with 'Expected format kind:id', so the obstacle could not be recorded.

# Done when

A row whose id was not minted can be given a minted id through the door, keeping its history and repointing its links and file in one event; a dropped row's file no longer trips the naming rule without a hand edit; the friction subject format a backlog row needs is accepted or named in the refusal.

# Notes

Owner chose this on 2026-12-15 (option B), next to removing the four files now (option A, landed as plan/drop-wf-files).
