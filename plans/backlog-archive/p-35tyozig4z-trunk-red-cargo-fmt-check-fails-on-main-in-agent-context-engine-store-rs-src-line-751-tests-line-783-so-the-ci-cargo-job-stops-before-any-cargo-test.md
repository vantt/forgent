---
id: p-35tyozig4z
title: "Trunk red: cargo fmt --check fails on main in agent-context-engine store.rs (src line 751, tests line 783), so the CI cargo job stops before any cargo test"
status: done
statusC: done
priority: P1
area: agent-context-engine
workType: task
created: 2026-12-15
createdBy: supervisor:fgos-lopq@fg-server2
---

# Why

The job cargo (workspace), step cargo fmt, fails on main in CI runs 49526925506 (7679d526fe) and 49533049618 (5d2f017474). cargo fmt --all -- --check on 5d2f017474 reports two places: packages/agent-context-engine/rust/src/store.rs:751 and packages/agent-context-engine/rust/tests/store.rs:783. The step stops the job, so the later steps of that job do not run on main and any other red in them is hidden.

# Done when

cargo fmt --all -- --check passes on main, and the cargo fmt step of the CI job cargo (workspace) is green, with only formatting changed in the two files.

# Notes

Owner: the lead that takes this row; it fits the fast lane (two files, formatting only). The last commit on both files is 1de1c74f33 (2026-12-15 18:11), so it probably introduced the drift; not bisected. Related: p-cjwu5qtesl (land gates do not run clippy).
