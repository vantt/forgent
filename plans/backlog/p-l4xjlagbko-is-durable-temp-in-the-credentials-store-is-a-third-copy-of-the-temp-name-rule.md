---
id: p-l4xjlagbko
title: is_durable_temp in the credentials store is a third copy of the temp-name rule
status: done
priority: P3
area: process
created: 2026-12-02
createdBy: supervisor:fgos-2k7l@fg-server2
---

# Why

packages/execution/engine/src/credentials/store.rs:419 re-implements the atomic-write temp-name rule that already lives in the shared leaf, so the two copies can drift and leave temp files the sweep does not recognise.

# Done when

The credentials store uses the shared temp-name rule and its own copy is deleted.

# Notes

Follow-up named in plan 261202-0538 closing report (plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261203-0214-tier-0-close.md); refused earlier by backlog add as a near-duplicate while its source rows were open.

2026-12-04, plan 261203-1922: credentials store uses fgos_durable_file::is_own_temporary, copy deleted (9f31b40bde).
