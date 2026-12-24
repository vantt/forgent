---
id: p-6nza57zzsi
title: Stale Rust file digests in the mutation census reach main unnoticed
status: done
statusC: done
area: git
workType: task
discoveredFrom: p-k3wbwxevmc
created: 2026-12-23
createdBy: lead:fgos-ayv4@fg-server
---

# Why

packages/git/contracts/mutation-census.v1.json records a digest per scanned file, but its repository test compares only the Node-payload files. On 2026-12-23 main carried old digests for stop.rs, vectors.rs (both apps/fgos/src/wiring/head_session) and packages/terminal-control/rust/tests/herdr_driver_fake.rs, and nothing was red.

# Done when

Either a stale digest of a Rust file in the census is refused before it reaches main, or the census no longer records digests nothing checks.

# Notes

Found by the plan validation of plans/261223-0936-fast-p-k3wbwxevmc (finding 4). Related: p-uvb6zjvyaa (skill files), p-mvzxcjqlj2 (census conflicts between Rust branches).
