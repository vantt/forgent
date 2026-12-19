---
id: p-jiyel5iw52
title: The release check's Rust step stops at the first failing test binary, so one known trunk red hides every later crate
status: done
statusC: done
priority: P1
area: packaging-distribution
workType: task
discoveredFrom: p-yncm5wec4t
created: 2026-12-16
createdBy: lead:fgos-hxkd@fg-server2
---

# Why

scripts/test-affected.mjs:259 runs cargo test without --no-fail-fast. On 2026-12-16 release check c-10006-1797390490026 had 20 crates to test and stopped in the fourth test binary on the known flake of row p-gh6ihriifc; the fgos integration tests and all of fgos-supervision never ran. The ticket names one failing test, the same one as at the branch point, so it reads as no new red while most of the evidence is missing. c-2725-1797386232468 failed on the same test the same morning.

# Done when

With one failing test in an early crate, the release check still runs every selected crate's tests and lists all failing tests; or the ticket names the crates that did not run. One test proves it.

# Notes

The same mailbox_body test failed in two release checks in a row, both with TMPDIR=/var/tmp/r, which may help row p-gh6ihriifc.

2026-12-16, a separate trunk red recorded here only because `fgos backlog add` refused it its own row as a near duplicate of this one: on main 96ff21f04f `cargo fmt --all --check` reports differences in 10 Rust files (apps/fgos/src: routing.rs, wiring/doc_locate.rs, wiring/knowledge_views.rs; apps/fgos/tests: head_relay.rs, questions_head.rs, supervision_verbs.rs; packages/documentation/rust: src/knowledge/decision_index.rs, tests/knowledge_indexes.rs, tests/knowledge_lints.rs; packages/git/rust/src/lib.rs). The land door no longer formats or regenerates, so nothing repairs it by itself. Fixing it means running the formatter and regenerating the git mutation census in the same change. It does not need the fix of this row; split it out once the duplicate check allows it.
