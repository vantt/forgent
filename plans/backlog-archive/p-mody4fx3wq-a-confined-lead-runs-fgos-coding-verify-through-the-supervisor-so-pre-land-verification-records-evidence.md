---
id: p-mody4fx3wq
title: A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence
status: done
statusC: done
area: run-supervisor
workType: bug
ceiling: execute
created: 2026-12-23
createdBy: agent:claude-ybfe@fg-server2
---

# Why

The lead procedure and the coding doctrine require `fgos coding verify --base <target>` before a land. A lead cannot run it: the head permission table has no `coding verify` row for any persona, so the request becomes an owner question, and the sandbox cannot write the evidence under the main checkout. Leads run the checks one by one instead (lead closing reports of 2026-12-22 and 2026-12-23), with no evidence recorded. Of 150 lead build/test calls since 2026-12-21 on fg-server2, about 73 were checking a result before a merge or land (hand classification).

# Done when

1. [core] A lead runs `fgos coding verify --base <ref>` for a registered linked worktree with no owner question: the run supervisor runs it outside the cage, answering with a ticket that `request result` reads, the same way it answers `release check`. No shell; the checks come from the trusted main checkout config as today.
2. [core] The evidence file is written under the main checkout's .fgos/runtime/coding/verify/<tree>/, and the ticket result names each check and whether verify passed.
3. [core] Refusals: any persona other than the lead, the main checkout or an unregistered path as the worktree, and any flag beyond --base and the worktree.
4. [core] The run-supervisor spec records the grant, why it differs from the 2026-12-18 decision that a lead's `run` carries no `--verify` (owner answer q-kvrn4kccs2: an arbitrary shell string), and that the checks execute the worktree's code unconfined, as `release check` already does.
5. [core][live-proof: supervisor] On the activated release, one lead run records verify evidence.

# Notes

Approved by the owner in the supervisor session on 2026-12-23 (first of two proposals). Out of scope: the wording of the fgos-lead skill (second proposal) and the lead-reproduces-a-bug habit. Related: p-hc35ui3oos, p-iebggzhqg6 (done), p-f5uizcjv7d.
