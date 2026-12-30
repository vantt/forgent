---
id: p-m3cd73p4cf
title: "Trunk red at release: test_run_without_a_diff_selects_by_the_named_paths_of_the_compared_change gets --workspace instead of -p one"
status: done
statusC: done
area: coding-pack
workType: bug
created: 2026-12-29
createdBy: supervisor:fgos-coag@fg-server2
---

# Why

Release run keeper-release-1798568371417 (commit a670147603, fg-server2) ended checks-failed on this one Rust test, so no release activates while it is red. It failed in the full run and again when its target was rerun alone.

# Done when

The cause is named with evidence, the test passes in the release's own check command, and a requested release gets past its Rust check. The assertion is not weakened.

# Notes

Test: domains/coding/rust/tests/test_verbs.rs:228, crate fgos-coding, target all. Expected cargo args: 'test --no-fail-fast -p one -- --exact breaks'; got 'test --no-fail-fast --workspace -- --exact breaks'. Check command: env -u FGOS_STATE_ROOT TMPDIR=/var/tmp/r fgos coding test run --only rust --base HEAD. Log on fg-server2: .fgos/runtime/head-tickets/keeper/keeper-release-1798568371417.log lines 12582 and 20387. The test came in with 3257d40328 and was last changed by 8c79ce0da2 (both 2026-12-29). In the source, job_args in domains/coding/rust/src/test/cargo.rs answers --workspace when the plan is full or reached no crate list; which of the two happened, and whether the release environment is what causes it, is not established. The previous release run, keeper-release-1798563991425, stopped earlier on a different (Node) test and never reached Rust.

2026-12-30: release runs keeper-release-1798573591554 and keeper-release-1798576471818 ended on the same single test, each twice. The daily full run on the same machine at ee4a14a0b0 passed it (.fgos/runtime/scheduler/nightly-full-suite.log line 36295). So the difference between the release's check environment or command and the nightly's is the first place to look; whether the tested code also differed between those commits was not established.
