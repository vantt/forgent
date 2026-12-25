---
id: ds-zqfleib7uv
title: "Discovery: `fgos doctor --fix` edits files at key level with golden tests, has a per-fix time limit, and covers the Node-judged rows in dry run and backup"
status: settled
source:
  - p-tynv2dszal
created: 2026-12-25
case: wf-run-1798166360787-7a0c9065
---

# Discovery: `fgos doctor --fix` edits files at key level with golden tests, has a per-fix time limit, and covers the Node-judged rows in dry run and backup

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The Node migration named in the item is already done (92af376cea), so dry run covers every fix. Left: minimal key-level edits with golden tests for the JSON writers (agent hook files, shell pin, duplicate-hook removal, confinement backend registry), a backup for the confinement registry rewrite, and a per-fix time limit that names the fix still running.

## 4. Quyết định đã chốt

**D1**

> Drop the Node-to-Rust migration and Node dry-run parts of the item: commit 92af376cea already delivered them.

**D2**

> Config YAML fixes already edit through the YAML document with its comment contract, so the editing gap is in the JSON writers. The generated omp and pi extension files are fgOS-owned whole files; treating their regeneration with backup as acceptable is a reading for planning to confirm.

**D3**

> The time-limit value and how to report or stop a slow in-process fix are design choices for planning; archived row p-68be2ae3 already states the behaviour: a limit, and a report of which fix is still running instead of hanging.

## Hand-off

**Outcome (the item as written)**

> `fgos doctor --fix` edits files at key level with golden tests, has a per-fix time limit, and covers the Node-judged rows in dry run and backup
> 
> 
> # Why
> 
> `--fix --dry-run`, a timestamped backup and file:line:column parse errors landed for the Rust-judged fixes (2581ea32ec, c5a44b1fb0, d45810653b). Still open: fixes rewrite whole files rather than making minimal key-level edits, there are no golden tests on real-world config samples, no per-fix time limit, and the 13 Node-judged rows and 1 Node fix (`src/setup/registrations.mjs`) get neither dry run nor backup.
> 
> # Done when
> 
> Every fix that edits a file makes a minimal key-level edit that keeps unrelated keys, order and formatting, proven by golden tests on real config samples; each fix has a time limit; the Node-judged rows are moved to Rust (a migration, owner's choice) so dry run and backup cover every fix.
> 
> # Notes
> 
> Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-68be2ae3 that is still open.

**Verify command**

> cargo test -p fgos-distribution -p fgos-execution-engine -p fgos

**Evidence**

> packages/distribution/rust/src/agent_hooks.rs:1068-1102 - hook JSON writers re-serialize the whole file with serde_json::to_string_pretty and keep a backup
> packages/distribution/rust/src/agent_hooks.rs:1357-1360 - a hook install that changed anything writes the whole parsed config back
> packages/distribution/rust/Cargo.toml:20 - serde_json preserve_order and arbitrary_precision keep key order and numbers, not formatting
> packages/execution/engine/src/confinement/driver/registry.rs:413-434 - the confinement registry repair rebuilds the object from contract and confinementBackends only, dropping other top-level keys
> packages/execution/engine/src/confinement/driver/registry.rs:345-358 - that write keeps no backup
> packages/config/rust/src/write.rs:1-3 - config YAML fixes edit through YAML Document with the comment contract
> packages/distribution/rust/src/doctor.rs:677-702 - fixes run as one call with no time limit
> apps/fgos/src/wiring/doctor/mod.rs:1-3 - every row and fix runs in Rust; no row starts Node
> apps/fgos/src/wiring/doctor/mod.rs:335-343 - a dry run intercepts every registered fix
> commit 92af376cea (2026-12-16) - the Node rows bridge is deleted; src/setup/registrations.mjs no longer exists

Source: p-tynv2dszal

discussion: settled
