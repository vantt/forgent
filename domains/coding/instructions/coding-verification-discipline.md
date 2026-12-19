---
id: coding-verification-discipline
kind: procedure
owner: coding
scope: domain
mode: append
specificity: 30
title: Coding Verification Discipline
description: Verification discipline for coding-domain agents — targeted proof per unit, full suite only at declared gates
lifecycle: live
valid_from: 2026-09-15
when:
  domain:
    - coding
---

# Coding Verification Discipline

A coding worker runs the verification its unit declares (a Work item's `verify`, a cell's phase `## Verification`) and reports the real outcome. A unit's default `verify` is its own tests plus the project's affected-test command (`fgos coding test run`, which reads the project's `verify.tests`). The full test suite belongs to declared gates — release, a declared full-suite gate phase — never to a unit's verify/reverify or to any implement or fix round. A reviewer or red-team who believes the declared verification is insufficient reports a coverage finding as an advisory; it never expands its own run. The Lead holds sole escalation authority: an accepted finding upgrades the proof requirement for the current cell only (`Proof: escalated-to-full`), or the Lead provides an evidence-backed rejection.

When the unit's diff touches a coverage root of a project with a component authority model, also run `fgos coding authority check --diff <base>` in the unit's worktree before claiming done (`<base>` is the commit the unit's branch started from). A refused edge is fixed, or gets an `exceptions` line with a `reason` and the backlog row that removes it. Where the project answers `authority: inactive`, skip the check and say so in the return note.

**Compile loop for Rust: check while editing, test once when done.** While editing a cargo crate, climb this ladder from cheap to costly, and enter each rung only after the one above is green:

1. After each edit: `cargo check -p <crate>`, with `--all-targets` when test, bench or example code changed.
2. Once before handing over: `cargo clippy -p <crate> --all-targets`.
3. To run behaviour: `cargo test -p <crate> <filter>`, only in the crate that owns the behaviour.
4. The affected set and the closing gate: `fgos coding test run --base <branch point>` and `fgos release check --worktree <path>`; they go through the machine-wide build queue.
5. Never by hand: `cargo build --release` and any `--workspace` cargo command. To run working-tree code use `npm run fgos:dev -- <verb>`, not `cargo run`.

After a one-line edit, `cargo check` costs 77-96 % less CPU than `cargo test --no-run` of the same crate, and `clippy --all-targets` about what `check --all-targets` costs; check and test share no compile products, so running both after every edit costs 7-25 % more than the test build alone. Numbers and method: `plans/261218-2353-rust-test-run-faster/reports/compile-loop.md`.
