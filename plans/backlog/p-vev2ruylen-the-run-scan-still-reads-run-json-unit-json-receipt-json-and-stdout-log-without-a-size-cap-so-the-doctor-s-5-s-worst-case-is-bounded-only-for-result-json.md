---
id: p-vev2ruylen
title: The run scan still reads run.json, unit.json, receipt.json and stdout.log without a size cap, so the doctor's 5 s worst case is bounded only for result.json
status: proposed
priority: P3
area: run-result
created: 2026-12-03
createdBy: lead:fgos-4u7n@fg-server2
---

# Why

Row p-mvmu43qscr capped the run record (packages/execution/rust/src/run_result/reader.rs, 1 MiB, ReadError::TooLarge, landed 13afba10c9), but apps/fgos/src/wiring/dispatch_subs/observe.rs read_json (:28-31) reads run.json, unit.json and receipt.json in full and tail_log (:314) reads stdout.log in full; the worker writes stdout.log and it can be large. observe.rs also maps every read error, TooLarge included, to result_corrupt, dropping the reason. Found in review of plan 261204-0028 phase 7.

# Done when

Every file the run scan reads is size-capped (or tail-read) with a named reason, and the doctor's 5 s worst case is bounded with one owning proof.

# Notes

Same cap rule as the unit-summary reader (packages/run-result/rust/src/unit_summary.rs:11, 1 MiB).
