---
id: p-dzpm6r3k3h
title: The phase gate refuses a unit that just passed, because its test digest and its staleness check cover different paths
status: proposed
area: workflow
workType: task
discoveredFrom: p-y4b2b4ghha
created: 2027-01-01
createdBy: lead:fgos-vbcz@fg-server2
---

# Why

A lead runs every phase unit with --plan, and `fgos workflow gate` then answers entry-milestone-stale for child-verified although no file changed. The phase gate the workflow asks for can therefore not run, and each lead spends time finding out why (friction class child-verified-stale-right-after-settle, seen three times).

# Done when

A unit run with --plan that settles pass leaves child-verified achieved while its files are unchanged, `fgos workflow gate` is admitted right after it, an edit of a written path still makes the milestone stale, and one test owns this behaviour.

# Notes

Read in code on 2027-01-02: with planFootprintWrites the unit record's writeScope is the whole plan footprint, and packages/execution/engine/src/unit_run/run.rs computes testedDigest over effective_write_scope. delivery_subject_digests in packages/workflow/rust/src/digests.rs computes the current digest over the reservation's writes, which are only the requested scope. Example: case wf-run-1798826362360-344a1b6f, unit-run-1798826432703-f397bd63 (3 paths against 1). The fix has not been tried.
