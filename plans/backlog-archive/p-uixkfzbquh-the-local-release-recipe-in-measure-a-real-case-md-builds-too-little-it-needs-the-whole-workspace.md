---
id: p-uixkfzbquh
title: "The local release recipe in measure-a-real-case.md builds too little: it needs the whole workspace"
status: wontfix
statusC: dropped
priority: P3
area: docs
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Step 1 of the local release recipe in docs/how-to/measure-a-real-case.md runs cargo build --release -p fgos -p fgctl, but the distribution step (scripts/build-rust-distribution.mjs) also needs the coding domain pack, so it stops with 'Compiled domain pack coding not found'. Building the whole workspace worked (2026-12-20).

# Done when

Step 1 in docs/how-to/measure-a-real-case.md reads cargo build --release --workspace, with one clause saying why; no other file changes.

# Notes

One-hunk docs row; also the live proof of plan 261219-2354-fast-lane-hardening criterion 7 (p-blfp65bwfp), second try after p-3y4wu5fmbw was refused as guarded-path.
