---
id: p-ne4dy2tgvr
title: "The coding domain has a per-language toolchain port, Rust first: project setup, test setup, lint, check, build and release test in one place (coding, priority P2; source: owner, 2026-12-19)"
status: done
statusC: done
priority: P2
area: coding
workType: task
created: 2026-12-19
createdBy: agent:claude-olc4@fg-server
---

# Why

Rust knowledge is scattered: cargo and node are hardcoded inside fgos coding test run (domains/coding/rust/src/test/cargo.rs, node.rs, run.rs), the Rust commands live in .fgos/config.yaml and CI, and the rules for what a Rust agent runs sit in language-free procedure units. Measured 2026-12-19: a whole-workspace cargo build is about 585 CPU-seconds but took 17 wall minutes because agents' builds starve each other, and agents have no cheap compile loop (cargo check first). Nothing owns Rust-only coding work as one unit.

# Done when

A settled discussion decides: the port's operations (project setup, test setup, lint setup, check, build, test, release test), where the Rust adapter lives (a plugin of the coding domain pack or elsewhere), what moves into it (test selection by crate, the check-clippy-test ladder, build slots and job caps, the opt-in compile cache), what stays in the domain, how Node is treated, the authority row and doctrine placement, and a plan or plans with one owning proof per behaviour.

# Notes

Related plan: plans/261218-2353-rust-test-run-faster (phases 8 and 9 keep Rust lines in clearly marked sections so they can move). Unknown today: whether domain-pack.v1 can carry a per-language sub-pack, and whether compiled.json and the skill projections survive such a split. New component means an authority declare and an owner question before ready.
