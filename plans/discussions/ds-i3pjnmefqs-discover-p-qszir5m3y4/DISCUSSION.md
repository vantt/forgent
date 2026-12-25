---
id: ds-i3pjnmefqs
title: "Discovery: Backlog door: a row with a wrong id can be re-minted, and a dropped row's file leaves the naming scope"
status: settled
source:
  - p-qszir5m3y4
created: 2026-12-24
case: wf-run-1798147091883-8af7138e
---

# Discovery: Backlog door: a row with a wrong id can be re-minted, and a dropped row's file leaves the naming scope

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> All three outcomes are decidable from the code. (1) The door has no id-change event: a re-mint needs a new appended event that moves the item key, repoints references to the old id and renames the row file. (2) 'Dropped' is stored as wontfix. The commit that removed the four wf- files removed them from plans/backlog-archive/, not plans/backlog/, so the item's account of where they stayed is inaccurate. The problem still holds because the naming rule also covers the archive; a re-mint that renames the file solves it, including for a dropped row. (3) Current source already accepts backlog:<id> as a friction subject and the refusal names the accepted kinds; only the manifest help text is stale.

## 4. Quyết định đã chốt

**D1**

> Planning constraint: add the id change as a new appended event and never rewrite recorded events (law L3).

**D2**

> Planning constraint: a host that does not know an event kind refuses work-item-event-unreadable, so the plan must say how the new event meets release activation and other machines.

**D3**

> Planning choice: cover dropped rows by re-minting them (file renamed in the archive) rather than deleting the file, because the index requires a file path for every row.

**D4**

> The friction criterion needs no behaviour change in current source; correct the --subject help text to include plan, phase and backlog.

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

> cargo test -p fgos-work-item && cargo test -p fgos --test backlog_door && cargo test -p fgos --test backlog_checkpoint

**Evidence**

> packages/work-item/rust/src/model/event.rs:475 - the list of event kinds starts at work-item.created; no id-change kind is in it
> apps/fgos/src/wiring/backlog_host.rs:79 - an event that does not deserialize refuses work-item-event-unreadable
> domains/coding/registry.yaml:83 - dropped maps to wontfix
> packages/work-item/rust/src/render/index.rs:170 - done and wontfix rows move to plans/backlog-archive/ keeping the file name
> packages/work-item/rust/src/render/index.rs:115 - a row with no file path refuses unknown-item
> packages/convention/contracts/convention.rules.v1.json:216 - the backlog-item rule covers plans/backlog/ and plans/backlog-archive/
> packages/convention/rust/src/operations.rs:638 - the id template passes only a valid backlog id
> packages/observe/rust/friction-kinds.json:26 - fgos.friction.recorded subjects include backlog
> packages/observe/rust/src/friction.rs:154 - the refusal names the accepted kinds
> packages/host-runtime/contracts/command-manifest.json:668 - help for --subject lists only run, session, executor, case, work
> plans/backlog-archive/wf-physical-rename-*.md - git show ec1e76cee8 lists the four wf- files renamed from the archive to plans/backlog/p-*

Source: p-qszir5m3y4

discussion: settled
