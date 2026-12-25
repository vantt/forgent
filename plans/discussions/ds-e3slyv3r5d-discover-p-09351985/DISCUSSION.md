---
id: ds-e3slyv3r5d
title: "Discovery: Tách core verb-logic thành lib gọi được độc lập CLI"
status: open
source:
  - p-09351985
created: 2026-12-24
case: wf-run-1798149751794-f0cd5ed4
---

# Discovery: Tách core verb-logic thành lib gọi được độc lập CLI

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row (created 2026-07-27) asks for Node-callable verb logic, a thin CLI over that lib, and unchanged tests as proof. Its subject no longer exists: the Node CLI and Node Work store were deleted, git tracks no file under bin/ or src/, and Rust fgos is the only door for every verb. The Done-when cannot be met as written without rebuilding Node verb logic.

**Open: the missing point**

> Owner intent for the row now that Node verb logic is gone. (a) Recommended: close it as obsolete and open a new row only when a named same-process consumer needs a library. (b) Re-target it to Rust, moving verb logic from apps/fgos/src/wiring into library crates; this needs a new Done-when and a named consumer. (c) Keep the Node-caller requirement, which means a new Node binding over the Rust verb logic and a re-check of D-ADR0014's 'Node reference client lib' clause. Scope of the answer: this row and its Done-when only. No locked decision or record found during this pass picks one of the three.

**Evidence**

> plans/backlog/p-09351985-t-ch-core-verb-logic-th-nh-lib-g-i-c-c-l-p-cli.md:18 - Done-when requires verb logic callable from Node without spawning the CLI, the CLI as a thin client of that lib, and existing tests green with no assertion changed
> git commit 8b8c023a49 (2026-12-16) - the legacy Node entry runs no verb; Node CLI, Event Store, observe and dispatch-depth facades deleted
> git commit 84d165f7ae (2026-12-16) - the Node entry is deleted; git ls-files 'bin/*' 'src/*' now returns nothing
> git commit c59e306753 (2026-12-16) - the Node Work store core is deleted
> AGENTS.md (Legacy-Node CLI Ownership Boundary) - Rust fgos is the only door for every verb and a release ships no Node entry
> package.json:62 - exports is empty, so the package offers no Node library
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:58 - earlier verdict was partial (Node import already worked, CLI not thin); it cites src/ and bin/fgos.mjs, which are now gone
> docs/platform/platform-foundations.md:646 - D-ADR0014 names the extraction as a base prerequisite, written when the logic lived in the Node CLI
> docs/platform/platform-foundations.md:616 - the lib is only a Node reference client of the contract, not the contract
> apps/fgos/Cargo.toml:11 - the Rust CLI app depends on many library crates; its manifest declares no [lib] target, and verb wiring lives under apps/fgos/src/wiring/
> apps/fgos-gateway/src/remote_invocation.rs:33 - the gateway already runs an operation in process through InvocationService, registered for build show
> plans/backlog-archive/p-kfduy25qnm-t-ch-core-verb-logic-th-nh-lib-g-i-c-c-l-p-cli.md - a dropped copy of this row with the same text, created 2026-12-15, records no reason for dropping

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Tách core verb-logic thành lib gọi được độc lập CLI
> 
> 
> # Why
> 
> — prerequisite móng mà decision 0014 nêu ("tách core (verb-logic) thành lib gọi được độc lập CLI — hôm nay logic nằm trong CLI thì kéo ra, CLI thành client mỏng"). Refactor nội bộ thuần, KHÔNG đổi hành vi; đường ghi single-door (CTR002) và lock giữ nguyên. Tách khỏi STR46 khi mở exploring 2026-07-27 vì verify của nó khác hẳn phần hợp đồng in/out (tương đương hành vi, không phải hình dạng contract). Đứng dưới mọi consumer sau: daemon (STR48) không link lib theo 0014, nhưng TUI local và code cùng-tiến-trình thì có.
> 
> # Done when
> 
> Verb-logic gọi được từ code Node mà không spawn CLI; CLI trở thành client mỏng của chính lib đó; toàn bộ test hiện có xanh không sửa một assertion nào (chứng minh không đổi hành vi)
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Owner intent for the row now that Node verb logic is gone. (a) Recommended: close it as obsolete and open a new row only when a named same-process consumer needs a library. (b) Re-target it to Rust, moving verb logic from apps/fgos/src/wiring into library crates; this needs a new Done-when and a named consumer. (c) Keep the Node-caller requirement, which means a new Node binding over the Rust verb logic and a re-check of D-ADR0014's 'Node reference client lib' clause. Scope of the answer: this row and its Done-when only. No locked decision or record found during this pass picks one of the three.

Source: p-09351985
