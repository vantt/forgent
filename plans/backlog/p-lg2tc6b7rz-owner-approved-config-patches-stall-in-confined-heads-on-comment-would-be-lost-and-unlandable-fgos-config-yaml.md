---
id: p-lg2tc6b7rz
title: Owner-approved config patches stall in confined heads on comment-would-be-lost and unlandable .fgos/config.yaml
status: proposed
area: config
workType: bug
created: 2026-12-29
createdBy: agent:shell-227k@fg-server2
---

# Why

Goal: Ship Faster (core/instructions/product-priority-order.md:21) and Release con người (core/instructions/product-priority-order.md:22). When the owner approved q-nigrypkwu6 (supervisor.fastLaneLeads 0->1), the change stalled ~8 hours on 2026-12-29 (06:02Z to 14:37Z). packages/config/rust/src/provider.rs:58-61 prints a refusal hint naming --acknowledge-comment-loss (`unset` takes it), which config patch does not accept and replacing a key's @fgos:why with --reason still triggers comment-would-be-lost; head-permissions.v1.json:167 restricts heads to config patch <file> [--reason]; and supervisor/secretary cannot land .fgos/config.yaml, leaving the main checkout dirty.

# Done when

An owner-approved non-protected config patch from supervisor/secretary can update a key carrying @fgos:why using --reason (or a truthful refusal) without falsely pointing to an unset-only flag, and lands or cleanly settles .fgos/config.yaml without leaving the main checkout dirty; tests cover both the comment-preserving patch and the head-door landing/settlement path.

# Notes

Friction signatures: config-patch-acknowledge-not-granted (1), approved-config-change-has-no-head-door (1). Plans: 261229-1230-fast-p-oly34yhexh, 261229-1144-on-demand-observer. Question: q-nigrypkwu6. Source: packages/config/rust/src/provider.rs:58-61, packages/session-host/contracts/head-permissions.v1.json:167, packages/session-host/rust/src/forwarder.rs:225-248.
