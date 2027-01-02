---
id: ds-67qlij47q7
title: "Discovery: Tách core verb-logic thành lib gọi được độc lập CLI"
status: paused
source:
  - p-09351985
created: 2026-12-24
case: wf-run-1798150054574-c9089c94
---

# Discovery: Tách core verb-logic thành lib gọi được độc lập CLI

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item cannot be done as written. It asks for verb logic callable from Node without spawning the CLI and for the CLI to become a thin client of that library. The Node entry bin/fgos.mjs and the Node Work store core are gone, and verbs are served by the Rust host. The tier-9 plan already records 'close as superseded or keep' for this row as an owner pick, and no answer to that pick was found in the sources read.

**Open: the missing point**

> Owner scope pick: (a, recommended) close p-09351985 as superseded, because its Node target no longer exists and goal p-fu4fk62u5v aims to remove Node verb logic; or (b) restate it as a Rust requirement (verb composition now in apps/fgos/src/wiring moves to a library crate that in-process consumers such as a local TUI can link), which needs a new Done-when and a named consumer. Default until answered: the row stays proposed and nothing is planned from it.

**Evidence**

> plans/backlog/p-09351985-t-ch-core-verb-logic-th-nh-lib-g-i-c-c-l-p-cli.md:18 - Done-when requires calling verb logic from Node code without spawning the CLI, with the CLI a thin client and no test assertion changed
> git commit 84d165f7ae (2026-12-16) - 'delete the Node entry, move the dev host to manifest v2'; git ls-files shows no tracked bin/ or src/ files
> git commit c59e306753 (2026-12-16) - 'delete the Node Work store core and fgos rebuild'
> plans/261204-0915-tier-9-surface/plan.md:188 - p-09351985 is listed with Work verbs and Node arms on the frozen store; 'close as superseded or keep for the Work batch is an owner pick'
> plans/backlog/p-fu4fk62u5v-node-verb-logic-is-gone-every-verb-is-served-by-the-rust-host.md:21 - the row's goal wants no bin/fgos.mjs verb logic and no Node payload in a release
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:54-71 - earlier verdict 'partial' (lib half met, thin CLI not met), written against Node files that no longer exist
> docs/platform/platform-foundations.md:632-648 - only a local TUI touches the lib directly, other UIs go through the daemon; the lib split is named as a prerequisite
> apps/fgos/Cargo.toml:11-63 - the Rust host already depends on library crates under packages/; verb wiring still lives in apps/fgos/src/wiring and no apps/fgos/src/lib.rs is tracked
> apps/fgos-gateway/src/gateway.rs:416-423 - the gateway runs verbs by spawning the fgos CLI, not by linking a verb library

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

> Owner scope pick: (a, recommended) close p-09351985 as superseded, because its Node target no longer exists and goal p-fu4fk62u5v aims to remove Node verb logic; or (b) restate it as a Rust requirement (verb composition now in apps/fgos/src/wiring moves to a library crate that in-process consumers such as a local TUI can link), which needs a new Done-when and a named consumer. Default until answered: the row stays proposed and nothing is planned from it.

Source: p-09351985
