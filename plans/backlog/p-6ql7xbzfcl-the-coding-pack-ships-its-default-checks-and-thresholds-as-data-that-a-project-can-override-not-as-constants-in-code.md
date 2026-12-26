---
id: p-6ql7xbzfcl
title: The coding pack ships its default checks and thresholds as data that a project can override, not as constants in code
status: proposed
area: coding
workType: task
source:
  - discussion:ds-3l4p5jn5vf
created: 2026-12-26
createdBy: planner:fgos-7pbl@fg-server2
---

# Why

Owner direction, 2026-12-26: fgos coding verify stays the one central check command; how a change is checked belongs to the coding pack and must not be encoded in code; fgOS ships the best default checks with the pack, and a project customizes them if it wants. A scan the same day found the frame right (verify.checks per project, RUL-WF-35) but these parts still fixed in code or text.

# Done when

The rule is written in the coding pack's owning spec. The default checks per language and the test-run thresholds are pack data with a project override, including changing one default check without copying the list. Texts shipped with the pack name no check of this repository. A test proves a project override wins and an untouched project gets the shipped defaults.

# Notes

Found: default Rust checks in domains/coding/rust/src/test/cargo.rs (default_checks); Node and other languages have none (test/toolchain.rs); thresholds DEFER_OVER_SECONDS (test/select.rs), HEAVY_NODE_FILES, HEAVY_CRATES, CARGO_SLOTS (test/run.rs); plan check dates *_REQUIRED_FROM and PHASE_STEP_LIMIT (plan/rules.rs) carry this repository's history into every project; skills/fgos-coding-implement/references/verify-and-commit.md lists this repository's checks. Also decide the relation of release.checks and capabilities.code:implement.verify to verify.checks, which partly overlap. Touches D-ADR0099 (the Rust adapter supplies the default ladder), so it needs a discussion first. Which defaults are best per language is part of that discussion.
