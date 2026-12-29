---
id: ds-ceysvom532
title: "Discovery: The authority check does not see a Rust dependency written as an inline path or as a use of another crate"
status: settled
source:
  - p-y6kt3hpykj
created: 2026-12-24
case: wf-run-1798155655622-19f4dde8
---

# Discovery: The authority check does not see a Rust dependency written as an inline path or as a use of another crate

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The Rust reader makes edges only from `mod x;` and `use crate::...;`, so an inline `crate::` path or a `use` of a workspace crate adds no file-level edge. The intended change is to extend that one reader, measure with `authority check --all` under the old and new reader, and put the number to the owner before the plan is approved. If the owner keeps the reader as it is, the change is only a named limit in the spec.

## 4. Quyết định đã chốt

**D1**

> Default direction is the item's first arm: extend the existing Rust reader behind the EdgeReader port, with no second reader and no new rule. The second arm (name the limit in the spec) stays the owner's choice, asked with the measured count at end-state approval.

**D2**

> The measure is the plan's first step and compares all violations under the current and extended reader. In --diff mode base and head are read by the same binary, so violations already in the tree are reported as old and only added ones refuse.

**D3**

> The extended reader must not read paths inside string literals: code_text blanks comments and cfg(test) code but leaves string text.

**D4**

> Planning settles, against the measure, where a re-exported item resolves (`use crate::Item` or `use fgos_x::Item` through lib.rs). Today it makes no edge, and resolving every one to a crate root would judge it by the root's layering label.

**D5**

> Crate names must be mapped to crate directories from the Cargo.toml files (package name, or [lib] name where declared).

**D6**

> The locked crate-root decision (component-authority spec, line 349) is not reopened here. p-bvyl3pda2x depends on this item.

## Hand-off

**Outcome (the item as written)**

> The authority check does not see a Rust dependency written as an inline path or as a use of another crate
> 
> 
> # Why
> 
> The Rust reader (domains/coding/rust/src/authority/check/rust.rs) reads only `mod x;` and `use crate::...;`. A call written inline, such as `crate::pull_order::commitment_hold(...)` in packages/supervision/rust/src/portfolio.rs, makes no edge, and a `use fgos_git::...` is judged only as the Cargo edge between the two crate root files, never on the file that uses it. A text count on 2026-12-18 found about 1015 inline `crate::` path lines outside test code in 223 source files. So the answer of no violation covers less than it says, and a file can break a layering without the land check seeing it.
> 
> # Done when
> 
> The reader reports an edge for an inline crate path and for a use of a workspace crate, on the file that writes it, or the owner decides the reader stays as it is and docs/platform/component-authority/spec.md names the limit. The number of new violations is measured before the change starts to refuse lands.
> 
> # Notes
> 
> Found while planning p-qshb4uhujq. This widens what the check refuses, so the measure comes first and the owner decides. Different from p-prmd22ehtl, which is about contract consumption by exec, request, event or document.

**Verify command**

> cargo test -p fgos-coding --test authority_check_edges

**Evidence**

> domains/coding/rust/src/authority/check/rust.rs:181-207 - only bodies of `use crate::...;` are collected
> domains/coding/rust/src/authority/check/rust.rs:274-284 - edges come only from mod names and those use bodies, resolved inside the file's own crate
> domains/coding/rust/src/authority/check/rust.rs:207-230 - a path that names no module file resolves to nothing, so a re-exported item makes no edge
> domains/coding/rust/src/authority/check/cargo.rs:101-145 - a crate dependency is an edge from the entry file only
> domains/coding/rust/src/authority/check/rust_lex.rs:1-5 - string literal text is left as written
> domains/coding/rust/src/authority/check/run.rs:450-482 - diff mode reads base and head with the same readers; a violation the base has is old
> docs/platform/component-authority/spec.md:188 - the spec says Rust reads `use` and `mod`, wider than what is built
> docs/platform/component-authority/spec.md:349 - judging Cargo dependencies on the file that uses them is this row
> Rough text count on 2026-12-25 over packages/*/rust/src, apps/fgos/src and domains/coding/rust/src, test code included: 1539 `use fgos_*` lines and 1117 non-use lines with `crate::x::`. These are line counts, not violations.

Source: p-y6kt3hpykj

discussion: settled
