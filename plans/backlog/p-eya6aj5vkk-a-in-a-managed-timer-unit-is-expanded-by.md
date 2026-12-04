---
id: p-eya6aj5vkk
title: A `$` in a managed timer unit is expanded by systemd even inside quotes (packaging, priority low; needs OPC review)
status: done
priority: P3
area: packaging-distribution
created: 2026-11-21
---

# Why

systemd expands `$` in `ExecStart=` and `Environment=` values even inside quotes, so a project path or binary path that holds `$` produces a unit that runs something else. The Node timer writer (`src/setup/managed-timer.mjs`) and the Rust `timer.rs` (S4) share the gap.

# Done when

Both writers refuse a `$` in a value or escape it as `$$`; one test per writer proves it; the rule is stated once in the packaging spec.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 2, landed at bc6f71cb09 (2026-12-04). The Node writer to share the gap was deleted in `06800f2c02`, so one writer is left: `timer.rs::refuse_unsafe_unit_values` refuses `%`, `$` and every control character in any interpolated value, by name, and `a_unit_is_never_written_with_percent_dollar_or_a_control_character` proves it. The rule is stated once in the packaging spec.
