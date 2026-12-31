---
id: p-hbzdqxn2uk
title: The keeper routes every pulled row through the coding domain's route table
status: proposed
area: supervision
workType: task
created: 2026-12-29
createdBy: lead:fgos-rgyy@fg-server2
---

# Why

The keeper, the standing order and the fast lane read the route table of `coding` for every item (apps/fgos/src/wiring/supervision.rs, domain_routes(root, "coding")), while a direct start and the allocator read the item's own domain. Today only `domains/coding/registry.yaml` has a table, so they agree. A committed row of another domain is already handed to a coding workflow, and once a second domain declares `onIntent` two entries can name different workflows for one item. Older than the plan that found it (261228-2356-shaper-self-serve-and-intent-router, phase 7 review).

# Done when

One item of a second domain with its own route table gets the same workflow from the keeper, a direct start, the standing order and the allocator, proven by one test over the four; a row whose domain has no table is held with a named reason and never handed to a coding workflow.

# Notes

Found by the phase 7 review, finding F5.
