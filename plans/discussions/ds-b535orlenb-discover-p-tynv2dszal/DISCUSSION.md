---
id: ds-b535orlenb
title: "Discovery: `fgos doctor --fix` edits files at key level with golden tests, has a per-fix time limit, and covers the Node-judged rows in dry run and backup"
status: settled
source:
  - p-tynv2dszal
created: 2026-12-25
case: wf-run-1798165828740-fe47639f
---

# Discovery: `fgos doctor --fix` edits files at key level with golden tests, has a per-fix time limit, and covers the Node-judged rows in dry run and backup

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> p-tynv2dszal is clear: the Node-judged rows already moved to Rust (92af376cea), so what remains is key-level edits for the JSON hook fixes, golden tests on real config samples, and a per-fix time limit.

## 4. Quyết định đã chốt

**D1**

> The Node part of 'Done when' is already met: 92af376cea (2026-12-16) deleted the Node rows bridge and registrations.mjs, so planning should drop that migration from scope.

**D2**

> --dry-run already lists every Rust-owned fix without running it (apps/fgos/src/wiring/doctor/mod.rs:327-342). Only the hook fixes name the files they would write; the others say the files are known only when the fix runs.

**D3**

> No open owner choice was found. The JSON editing method, the golden tests, and the time limit's value and overrun behaviour are for the plan; a fix that downloads or writes cannot simply be abandoned mid-run.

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

> cargo test -p fgos-distribution -p fgos-config -p fgos

**Evidence**

> packages/distribution/rust/src/agent_hooks.rs:1068-1103 - hook fixes reserialize the whole JSON file with serde_json::to_string_pretty, copy the old file beside it, then replace it
> apps/fgos/Cargo.toml:68 - serde_json has preserve_order, so key order survives but the original formatting does not
> apps/fgos/src/wiring/doctor/mod.rs:327-342 - run_fixes runs each fix in turn with no time limit
> packages/config/rust/src/repair.rs:53-72 - config repairs keep a copy beside the file only when its bytes changed
> packages/yaml-doc/rust/src/edit.rs:76 - a path-level set on parsed documents exists, with golden tests in packages/yaml-doc/rust/tests/golden_edit.rs; whether it can serve JSON files was not checked
> apps/fgos/src/wiring/doctor/mod.rs:274-301 - a dry run names target files only for the hook fixes
> git 92af376cea - 'refactor(doctor): the host judges every doctor row; the Node rows bridge is deleted'

Source: p-tynv2dszal

discussion: settled
