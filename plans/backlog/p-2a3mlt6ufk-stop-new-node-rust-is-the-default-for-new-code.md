---
id: p-2a3mlt6ufk
title: "Stop new Node from entering: Rust is the default for new code (core/platform, priority high; source: owner order 2026-11-23 14:2x via lead:SUPERVISOR)"
status: proposed
priority: P1
area: platform-foundations
created: 2026-11-23
---

# Why

Since 2026-11-18 the repo gained 400 new .rs files and 12 new .mjs: src/native/dispatch-depth.mjs, dispatch-error.mjs, execution-door.mjs, legacy-view.mjs; src/runner/dispatch/assignment-layout-twin.mjs, config-twin.mjs; src/runner/confinement/authority-twin.mjs; src/runner/execution/unit-summary-twin.mjs; src/session-host/head-plan.mjs, head-stop.mjs; src/state/graph-adapter.mjs; src/workflow/admission-peer.mjs. The owner rule of 2026-11-18 (new code in Rust) lives only in supervisor briefs, design principle 4 covers only foundations, nothing guards it mechanically, and twins have no retire date.

# Done when

A plain text list of the existing `src/**/*.mjs` and `scripts/**/*.mjs` files (no digests), and one small test in `npm test` that lists the real `.mjs` files and turns red when one is not on the list, saying new code is Rust or the reason must be recorded next to the new list entry. The list may only shrink. Wording of the rule (a) and the twin retire dates (c) are split out into p-ob4tkazsbg and p-po4nkcyzfq; no pre-commit hook in this item.

# Notes

A small plan, ordered before p-vwpnx4gpow. Owner approved 2026-11-23.

Narrowed 2026-11-30 by the owner (via the secretary): the guard only stops new `.mjs` files, not growth of existing ones; the digest census and the pre-commit hook were dropped as heavier than the goal needs.
