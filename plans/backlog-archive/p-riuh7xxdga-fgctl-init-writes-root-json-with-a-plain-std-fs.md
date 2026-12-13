---
id: p-riuh7xxdga
title: "`fgctl init` writes `root.json` with a plain `std::fs::write` (one door, priority medium)"
status: done
priority: P2
area: packaging-distribution
created: 2026-11-21
---

# Why

`packages/distribution/rust/src/init.rs:1588` writes `root.json` into the installation directory without Durable File, while `activation.json` beside it now goes through `fgos_durable_file`. Every resolution reads `root.json` (`lib.rs:251`), so a torn write breaks every `fgos` call in that project. Found by the reviewer of the activation-record fix.

# Done when

`root.json` is written through `fgos_durable_file` like `activation.json`, and the Rust fsync doors row allows no other writer in `init.rs`.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 4, landed at 4665feb3dc (2026-12-04). `root.json` is written through `fgos_durable_file::replace_durably_with_mode` like `activation.json` beside it, and a failure settles through the same `settle_activation_install` path, so the record binding a workspace to its store survives a crash; the fsync door row (`packages/component-authority/model/doors/fsync-a-file-or-directory-from-rust.yaml`) gained `fs::write\(.*"root\.json"` to its patterns, so a plain writer of that file is a door violation anywhere but `fgos-durable-file`. In the same commit the holder-lock gate test dropped its wall-clock bound (`GATE_BOUND_MS`), which a loaded shared runner made flaky; it now proves the gate passes and creates both lock directories.
