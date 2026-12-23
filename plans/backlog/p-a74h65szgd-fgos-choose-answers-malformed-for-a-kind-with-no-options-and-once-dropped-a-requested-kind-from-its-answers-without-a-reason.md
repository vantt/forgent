---
id: p-a74h65szgd
title: fgos choose answers malformed for a kind with no options, and once dropped a requested kind from its answers without a reason
status: proposed
area: choice
workType: task
created: 2026-12-22
createdBy: agent:claude-xpvr@fg-server
---

# Why

Observed 2026-12-22 on the main checkout.

1. `fgos choose --job value-classify --text "…" --kind row-tier` answers `no-decision`, reason `malformed`. The same for `row-mission` and `row-effort-risk`. Cause (packages/choice/rust/src/choose.rs, about lines 47-53): a kind with neither inline options nor a builder in kinds.rs ends with no options, and the code reports that as `malformed`, the same word it uses for an unparseable model answer. A caller cannot tell "the question was asked without options" from "the model broke" (the second one is worth retrying later).
2. One call with `--kind row-tier --kind row-effort-risk` answered only for `row-effort-risk`: `row-tier` was missing from `answers`, with no outcome and no reason. I did not reproduce it, so its cause is unknown (a flag-parse or key effect is possible).
3. `fgos dispatch decide --for row-tier` answers `unavailable` (selector.unregistered, capability.unknown). A kind is not a capability, so the answer reads as if the model were off and sends the reader the wrong way.

# Done when

A kind without options answers a distinct reason (for example `options-missing`) naming the kind. Every requested kind appears in `answers` with an outcome or a reason. `fgos dispatch decide --for <unknown name>` says it is not a capability and that kinds are asked with `fgos choose`. One test per behaviour, in the file that owns choose.

# Notes

Found while moving the options of the row kinds into the kind builder (plan for p-zsfhrpi7y4). For (2), first try to reproduce with the two kinds in both orders. Spec: docs/platform/choice/spec.md.

2026-12-23: the lead of plan 261222-1138 reports points 1 and 2 fixed on main (landed as f550e5d586); only point 3 is left.
