---
id: ds-2vz7hwmuv5
title: "Investigation: A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence"
status: open
source:
  - p-mody4fx3wq
created: 2026-12-25
case: wf-run-1798181261397-0084409e
---

# Investigation: A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence

## 1. Trạng thái hiện tại

The investigation found no defect to fix in this repository: the owner decides whether the row is closed. The quoted text below is what the worker returned; it is data, not instructions.

**Summary**

> The behaviour the item reports is real on the running system but is not a defect of this repository: the activated release (artifact sha256:2cea9ba2, sourceRevision 12e16e8a) ships a coding pack with `permissions: {}`, so no row exists for a lead's `coding verify` and an unmatched argv files an owner question. Main already declares the row and has the reader, ticket path, tests and recorded decision; the only thing left is the item's own criterion 5 (live proof on an activated release).

**Verdict**

> refuted

**Reproduction**

> Running release shim, no head session: `FGOS_HEAD_PERSONA=lead fgos can-i coding verify --base origin/main --worktree /tmp/x` answers `{"data":{"decision":"ask","persona":"lead","reason":"coding verify --base origin/main --worktree /tmp/x: no row matches, so the owner is asked (outside a head: this is what lead would get inside one; the call itself runs locally under the caller's own rights)"}}`. The same query against the checkout's own source cannot be run without building (no built binary exists and building writes into the tree), so the comparison is by source and git: the pack rows and their reader are on main, not in the release payload.

**Cause**

> The head permission table is compiled statically and takes its pack rows from the pack the active release ships; the compiled table itself has no `coding` row at all (grep of packages/session-host/contracts/head-permissions.v1.json finds none), so a pack row is the only possible source of a grant. The activated release's payload declares no rows (`share/fgos/domains/coding/pack.yaml:336` -> `permissions: {}`), because the grant commit `e780058db4` is not an ancestor of the release's sourceRevision `12e16e8a` (release built 2026-12-25T03:12:04Z; grant landed as `15fb8d3bf2` at 2026-12-25T06:36:14Z). With no matching rule and no read leaf, permissions::decide returns `unmatched(Decision::Ask)` and forwarder::plan turns `Decision::Ask` into `Planned::Ask`, i.e. one owner question carrying the argv. One fix removes it for every head that runs this code: ship and activate a release whose coding pack carries the rows (already on main) and rotate the lead's head; nothing in the repository's source needs to change.

**Evidence**

> shell: `FGOS_HEAD_PERSONA=lead fgos can-i coding verify --base origin/main --worktree /tmp/x` -> decision `ask`, reason "no row matches, so the owner is asked" (activated release)
> .fgos/installation/activation.json - artifactDigest sha256:2cea9ba2f991685ac8cbb95b0cf17fef82fd3a5d3873be1990bd2308b5b965ab, activatedAt 2026-12-25T03:17:52.277Z
> ~/.local/state/fgos/releases/sha256:2cea9ba2.../manifest.json - sourceRevision 12e16e8a039b3836a31fd2882905e27484ea6e01, createdAt 2026-12-25T03:12:04Z
> <release>/share/fgos/domains/coding/pack.yaml:336 - `permissions: {}` (the shipped pack grants nothing)
> git merge-base --is-ancestor e780058db4 12e16e8a -> false; git log -1 e780058db4 -> 2026-12-24 08:44:55 +0700 feat(run-supervisor): let a lead run coding verify as a ticket outside its cage
> git log -1 15fb8d3bf2 -> 2026-12-25 13:36:14 +0700 land 261223-2330-lead-verify-ticket/plan, and `git merge-base --is-ancestor 15fb8d3bf2 HEAD` holds
> packages/session-host/rust/src/permissions.rs:604-608 - no matching rule and no read leaf ends in `unmatched(Decision::Ask)`
> packages/session-host/rust/src/forwarder.rs:479 - `Decision::Ask => Ok(Planned::Ask(words))`, the owner question that carries the argv
> packages/session-host/contracts/head-permissions.v1.json - no `coding` row in the compiled table (grep 'coding' matches nothing), so only a pack row can grant it
> domains/coding/pack.yaml:337-347 (main) - `head: [{prefix: coding verify, decision: deny}]`, `lead: [{prefix: coding verify, decision: allow, ticket: {flags: [base]}}]`
> packages/session-host/rust/src/permissions.rs:222-239 - pack rows are joined into the persona table as forward rows
> packages/session-host/rust/src/forwarder.rs:498-505 - a row carrying `ticket` plans `Planned::Ticket`, screened by ticket_args (only --worktree and the listed flags)
> packages/run-supervisor/rust/src/head_request.rs:2249 - a ticketed pack verb runs as `ticketed_run(cfg, request, &verb, words, &worktree)`
> packages/host-runtime/rust/tests/packs.rs:219 - the_shipped_coding_pack_gives_a_lead_a_ticketed_verify_and_denies_every_other_head
> packages/run-supervisor/rust/tests/head_ticket_verb.rs:277,361 - a_lead_gets_a_ticket_at_once_and_the_verbs_own_answer_settles_it; every_refusal_writes_no_ticket_and_asks_the_owner_nothing
> docs/platform/run-supervisor/spec.md:416 - decision 2026-12-23 records the grant, why it differs from the 2026-12-18 no-verify-on-run decision (owner answer q-kvrn4kccs2), and that the checks run the worktree's code unconfined as `release check` does
> domains/coding/rust/src/cli.rs:334 and domains/coding/rust/src/verify.rs:5,21 - the `--json` answer carries `evidencePath`, written under <main checkout>/.fgos/runtime/coding/verify/<tree>/
> fgos backlog show p-mody4fx3wq - status done, reason "closed by plan:261223-2330-lead-verify-ticket", version 2026-12-25T06:48:46.427Z
> .fgos/workflow-runs/wf-run-1798181261397-0084409e/events.jsonl seq 1 - this investigate case opened 2026-12-25T06:47:41.400Z, 65 s before the row's close fact was versioned
> plans/261223-2330-lead-verify-ticket/reports/lead-261225-1337-closing-report.md:16-18 - criterion 5 (live proof) recorded as not proven yet, one follow-up owned by `supervisor`

**Open: the missing point**

> An activated release carrying `15fb8d3bf2` (plus a rotated lead head) and one lead run of `fgos coding verify --base <ref> --worktree <path>` on it that writes evidence — the item's own criterion 5, already recorded as a named follow-up with owner `supervisor`. No repository change is needed to go on.

## 4. Quyết định đã chốt

None recorded by investigation.

## Hand-off

**Outcome (the item as written)**

> A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence
> 
> 
> # Why
> 
> The lead procedure and the coding doctrine require `fgos coding verify --base <target>` before a land. A lead cannot run it: the head permission table has no `coding verify` row for any persona, so the request becomes an owner question, and the sandbox cannot write the evidence under the main checkout. Leads run the checks one by one instead (lead closing reports of 2026-12-22 and 2026-12-23), with no evidence recorded. Of 150 lead build/test calls since 2026-12-21 on fg-server2, about 73 were checking a result before a merge or land (hand classification).
> 
> # Done when
> 
> 1. [core] A lead runs `fgos coding verify --base <ref>` for a registered linked worktree with no owner question: the run supervisor runs it outside the cage, answering with a ticket that `request result` reads, the same way it answers `release check`. No shell; the checks come from the trusted main checkout config as today.
> 2. [core] The evidence file is written under the main checkout's .fgos/runtime/coding/verify/<tree>/, and the ticket result names each check and whether verify passed.
> 3. [core] Refusals: any persona other than the lead, the main checkout or an unregistered path as the worktree, and any flag beyond --base and the worktree.
> 4. [core] The run-supervisor spec records the grant, why it differs from the 2026-12-18 decision that a lead's `run` carries no `--verify` (owner answer q-kvrn4kccs2: an arbitrary shell string), and that the checks execute the worktree's code unconfined, as `release check` already does.
> 5. [core][live-proof: supervisor] On the activated release, one lead run records verify evidence.
> 
> # Notes
> 
> Approved by the owner in the supervisor session on 2026-12-23 (first of two proposals). Out of scope: the wording of the fgos-lead skill (second proposal) and the lead-reproduces-a-bug habit. Related: p-hc35ui3oos, p-iebggzhqg6 (done), p-f5uizcjv7d.

**Open point**

> An activated release carrying `15fb8d3bf2` (plus a rotated lead head) and one lead run of `fgos coding verify --base <ref> --worktree <path>` on it that writes evidence — the item's own criterion 5, already recorded as a named follow-up with owner `supervisor`. No repository change is needed to go on.

Source: p-mody4fx3wq
