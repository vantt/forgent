---
id: p-4yfhylmh6h
title: "Trunk red on macOS: a conversion beside a writer that never pauses gives up with StoreLockTimeout after 30 s"
status: proposed
area: store
workType: bug
created: 2026-12-28
createdBy: agent:claude-onxd@fg-server2
---

# Why

CI run 52205909243 on main 5095216e7a, cross-os (macos-latest): packages/store/rust/open/tests/conversion.rs a_writer_that_never_pauses_loses_nothing_to_a_conversion, convert answers Err StoreLockTimeout 'event-append: Timeout { waited_ms: 30015 }' (21 other conversion tests pass). Cause not proven: either the writer starves the conversion of the hold on macOS (a product defect), or load from tests of the same binary that now run their killed steps at the same time (9985b89e86).

# Done when

The cause is proven and the macOS cargo job of CI is green.

# Notes

Before the combined land main failed 18 conversion and way-back tests on macOS, this one with StoreMoved; that part is gone.
