---
id: p-qknszvskai
title: "A writing run on a large open merge always fails: its result record passes the 1 MiB read limit and is reported as run-control-superseded"
status: proposed
area: execution
workType: bug
discoveredFrom: p-5tprbf4be4
created: 2027-01-02
createdBy: lead:fgos-gsmf@fg-server
---

# Why

On 2027-01-02 two writing runs (unit-run-1798880097560-54298827 and unit-run-1798880692196-f2d2e43b) started with fgos run --sync origin/main on a plan branch about 2400 commits behind. Both workers passed, and both runs ended execution-failure with nothing committed and no reviewer started. result.json was 2.1 MB because its warnings and evidence list every path the merge staged. read_settled_result reads at most AGENT_FILE_READ_CAP (1 MiB) and turns the too-large error into no result, and the controller then answers run-control-superseded, which names a cause that did not happen. It cost the plan two of its three approved writing runs.

# Done when

A writing run on an open merge that staged several thousand files settles with its worker's outcome and its merge is committed; a result record that cannot be read for its size is refused by that name, never as run-control-superseded; a test covers both.

# Notes

Code: packages/execution/rust/src/run_result/reader.rs (read_settled_result), packages/durable-file/rust/src/lib.rs (AGENT_FILE_READ_CAP), packages/execution/engine/src/assignment_runner/launch.rs (the superseded answer). Workaround that starts no worker: make the merge conflict-free first. Friction: rnd:a0c390809a3b4f26612d0d3bacac14aa. Related: p-uakc3mczcz (a head cannot resume a run).
