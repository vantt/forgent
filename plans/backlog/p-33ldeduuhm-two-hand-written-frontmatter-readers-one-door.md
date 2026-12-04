---
id: p-33ldeduuhm
title: Two hand-written frontmatter readers (one-door, priority low; needs OPC review)
status: done
priority: P3
area: packaging-distribution
created: 2026-11-21
---

# Why

`apps/fgos/src/wiring/uninstall.rs` (`frontmatter_source`) and `packages/distribution/rust/src/skill_stamp.rs` (`cut_frontmatter_body`) cut a leading `---` block with `strip_prefix`.

# Done when

Both read through the YAML door or one shared reader.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 6, landed at 00b8821478 (2026-12-04). One reader is left: `skill_stamp::cut_frontmatter` returns both halves (the fenced source and the body after it) and is `pub`; `uninstall.rs::frontmatter_source` is deleted and `skill_version` calls the shared reader through it, so the frontmatter block is parsed once by that one function and handed to the YAML door. Proof `the_frontmatter_cut_needs_a_closing_fence_line_and_leaves_other_text_whole`.
