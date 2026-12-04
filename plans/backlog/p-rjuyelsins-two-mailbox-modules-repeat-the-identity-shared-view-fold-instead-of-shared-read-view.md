---
id: p-rjuyelsins
title: Two mailbox modules repeat the identity shared-view fold instead of shared::read_view
status: done
priority: P3
area: identity
created: 2026-12-02
createdBy: lead:fgos-qt77@fg-server2
---

# Why

apps/fgos/src/wiring/mailbox_ingest.rs:238-239 and mailbox_remote.rs:112-113 each repeat read_cache + fold by hand, the body plan 261202-1059 phase 2 gave one name, fgos_identity::shared::read_view (reads never write the cache). Found by the review of that phase, outside its footprint.

# Done when

Both modules call shared::read_view; no read_cache followed by fold remains outside packages/identity/rust/src/shared.rs.

# Notes

RUL11 (mess, not weight: gather what is scattered in scope): one shape for the read of the shared directory.

2026-12-04, plan 261203-1922: both mailbox modules read through shared::read_view (21e9fe7ef5).
