# Phase 1: Log line names the problem

Capability: `code:implement`. Done when the criterion 1 test is green and the line lands on main.

Steps: add `friction::redact_credentials` (the existing redactor over an empty declared set), `TickReport::problem_line`, append it in the `watcher tick` text of `apps/fgos/src/wiring/supervision.rs`; one test in `packages/supervision/rust/tests/watcher.rs`.
