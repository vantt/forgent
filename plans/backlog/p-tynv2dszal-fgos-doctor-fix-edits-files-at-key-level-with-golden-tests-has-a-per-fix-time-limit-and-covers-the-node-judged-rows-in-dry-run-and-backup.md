---
id: p-tynv2dszal
title: "`fgos doctor --fix` edits files at key level with golden tests, has a per-fix time limit, and covers the Node-judged rows in dry run and backup"
status: proposed
priority: P3
area: packaging-distribution
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-09
createdBy: lead:fgos-lti6@fg-server2
---

# Why

`--fix --dry-run`, a timestamped backup and file:line:column parse errors landed for the Rust-judged fixes (2581ea32ec, c5a44b1fb0, d45810653b). Still open: fixes rewrite whole files rather than making minimal key-level edits, there are no golden tests on real-world config samples, no per-fix time limit, and the 13 Node-judged rows and 1 Node fix (`src/setup/registrations.mjs`) get neither dry run nor backup.

# Done when

Every fix that edits a file makes a minimal key-level edit that keeps unrelated keys, order and formatting, proven by golden tests on real config samples; each fix has a time limit; the Node-judged rows are moved to Rust (a migration, owner's choice) so dry run and backup cover every fix.

# Notes

Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-68be2ae3 that is still open.
