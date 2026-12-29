---
id: ds-4sz5mt3itd
title: "Discovery: Backlog door: a row with a wrong id can be re-minted, and a dropped row's file leaves the naming scope"
status: settled
source:
  - p-qszir5m3y4
created: 2026-12-24
case: wf-run-1798147270265-09d8c9c6
---

# Discovery: Backlog door: a row with a wrong id can be re-minted, and a dropped row's file leaves the naming scope

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Re-minting is new work: the door has no verb or event that changes an id. It needs one event that moves the row to a minted id and repoints its links, plus a checkpoint that renames the row file and keeps an off-rule name out of the two naming roots. The friction subject clause is already met in current code (backlog:<id> is accepted and a refusal lists the kinds); only help strings are stale. The open points are design choices planning can make inside the stated outcome.

## 4. Quyết định đã chốt

**D1**

> Eligible rows are those whose id the naming validator refuses; older accepted ids (p-<8 hex>, STR*) keep their ids, as the backlog-id convention rule says.

**D2**

> The friction subject criterion needs no new behaviour and no item: alias; correct the stale --subject help text.

**D3**

> Recommendation for planning, not locked: keep the old id as a resolvable alias, so plan and discussion citations, events written elsewhere and stale files do not lose writes or recreate the old row.

**D4**

> Recommendation for planning, not locked: the checkpoint renames the file on re-mint. An off-rule file of a row dropped without re-mint must leave both naming roots, because plans/backlog-archive is also in the rule's scope.

## Hand-off

**Outcome (the item as written)**

> Backlog door: a row with a wrong id can be re-minted, and a dropped row's file leaves the naming scope
> 
> 
> # Why
> 
> On 2026-12-15 four rows carried hand-written ids (wf-coding-cutover, wf-nested-frame-refund, wf-physical-rename, wf-reopen-watch-measurements) that broke the backlog-item naming rule and kept convention-conformance red locally. The door has no verb to change an id, so the rows were dropped and re-added under minted ids (p-62wxgseejr, p-dnmw63gtn6, p-oyp6kke6dh, p-ajh6wqjubq), which splits each row's history in two. A dropped row's file also stays in plans/backlog under its old name (only done and wontfix move to the archive, keeping the name), so the red stayed until the four files were removed by hand with git rm. Separately, `fgos friction record` refused every --subject tried (backlog:<id>, item:<id>) with 'Expected format kind:id', so the obstacle could not be recorded.
> 
> # Done when
> 
> A row whose id was not minted can be given a minted id through the door, keeping its history and repointing its links and file in one event; a dropped row's file no longer trips the naming rule without a hand edit; the friction subject format a backlog row needs is accepted or named in the refusal.
> 
> # Notes
> 
> Owner chose this on 2026-12-15 (option B), next to removing the four files now (option A, landed as plan/drop-wf-files).

**Verify command**

> cargo test -p fgos-work-item --test all && cargo test -p fgos --test all --test backlog_door --test backlog_add --test backlog_checkpoint && cargo test -p fgos-convention && node --test test/scripts/convention-conformance.test.mjs

**Evidence**

> packages/work-item/contracts/backlog-door.v1.json:7 - the door's verbs (add, set, link, claim, show, query, import, checkpoint) include no rename or re-mint
> packages/work-item/rust/src/model/view.rs:12 - the fold keys items, versions and replay keys by item id
> packages/work-item/rust/src/model/view.rs:249 - an event for an unknown id creates a blank item, so a stale file could recreate an old id
> packages/work-item/rust/src/render/index.rs:170 - archive_moves already moves done and wontfix (dropped) rows and keeps the file name
> packages/convention/contracts/convention.rules.v1.json:216 - the backlog-item naming scope covers plans/backlog-archive as well as plans/backlog
> packages/observe/rust/src/friction.rs:146 - parse_subject accepts the listed kinds and its refusal names them
> packages/host-runtime/contracts/command-manifest.json:668 - --subject help omits plan, phase and backlog (also line 735)

Source: p-qszir5m3y4

discussion: settled
