---
id: coding-rust-compile-loop
kind: procedure
owner: coding
scope: domain
mode: append
specificity: 40
title: Coding Rust Compile Loop
description: Compile loop for coding agents editing a cargo crate — check while editing, test once when done
lifecycle: live
valid_from: 2026-12-19
when:
  domain:
    - coding
  language:
    - rust
---

# Coding Rust Compile Loop

**Compile loop for Rust: check while editing, test once when done.** The general ladder is in rule `coding-verification-discipline`; this is its Rust form. While editing a cargo crate, climb this ladder from cheap to costly, and enter each rung only after the one above is green:

1. After each edit: `cargo check -p <crate>`, with `--all-targets` when test, bench or example code changed.
2. Once before handing over: `cargo clippy -p <crate> --all-targets`.
3. To run behaviour: `cargo test -p <crate> <filter>`, only in the crate that owns the behaviour.
4. The affected set and the closing gate: `fgos coding test run --base <branch point>` and `fgos release check --worktree <path>`; they go through the machine-wide build queue.
5. Never by hand: `cargo build --release` and any `--workspace` cargo command. To run working-tree code use `npm run fgos:dev -- <verb>`, not `cargo run`.

After a one-line edit, `cargo check` costs 77-96 % less CPU than `cargo test --no-run` of the same crate, and `clippy --all-targets` about what `check --all-targets` costs; check and test share no compile products, so running both after every edit costs 7-25 % more than the test build alone. Numbers and method: `plans/261218-2353-rust-test-run-faster/reports/compile-loop.md`.
