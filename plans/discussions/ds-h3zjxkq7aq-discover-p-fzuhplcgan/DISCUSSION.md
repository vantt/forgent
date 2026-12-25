---
id: ds-h3zjxkq7aq
title: "Discovery: Split the config facade and the config crate root so config ranks without exceptions"
status: settled
source:
  - p-fzuhplcgan
created: 2026-12-25
case: wf-run-1798156999620-bc5efb39
---

# Discovery: Split the config facade and the config crate root so config ranks without exceptions

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> src/config/facade.mjs no longer exists and config has no held exception for it. The one config exception left is T2-workspace on packages/config/rust/src/lib.rs. It comes from the optional fgos-git path dependency and the module edge to provider.rs, which is the only config source that uses fgos_git (finding the trusted main root and listing tracked paths). Removing both edges meets 'Done when'. Where the provider code goes is a design choice for planning.

## 4. Quyết định đã chốt

**D1**

> The src/config/facade.mjs part of 'Done when' is already met: the file is deleted and no exception for it remains. It needs no further work.

**D2**

> The remaining work is that fgos-config loses its fgos-git path dependency and the lib.rs module edge to the Git-using code, and the config exception is removed from components.yaml. Old paths are deleted and every caller is moved in the same change (L10).

**D3**

> q-o3phawkaug does not block this: its default A keeps the exceptions while the split is tracked, and this row is that split for config. No owner answer to it was checked in the question store.

**D4**

> Planning chooses the route: move the provider to a crate both apps/fgos and domains/coding/rust can depend on, or put a port in config with the Git adapter above it. A new component must be named in the plan's approval question as beyond the rule. Re-ranking config only to pass the rule is not a route.

**D5**

> The identity crate-root exception (p-4vrkzdsrop) and the herdr-transport one (p-5tpnkvzorq) are outside this item.

## Hand-off

**Outcome (the item as written)**

> Split the config facade and the config crate root so config ranks without exceptions
> 
> 
> # Why
> 
> config keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).
> 
> # Done when
> 
> src/config/facade.mjs loses its held hexagon exception and packages/config/rust/src/lib.rs no longer needs its stack T2-workspace exception (the root no longer calls the git crate); the reports show no violation in config paths.
> 
> # Notes
> 
> Files listed under config in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.
> 
> 2026-12-03: Code split done in plan 261202-1059; the crate-root T2 exception remains for the optional fgos-git Cargo edge; owner question q-o3phawkaug.

**Verify command**

> ! grep -q 'fgos-git' packages/config/rust/Cargo.toml && ! grep -q 'path: packages/config/rust/src/lib.rs' packages/component-authority/model/components.yaml && fgos coding authority check --all && cargo test --workspace

**Evidence**

> packages/component-authority/model/components.yaml:125-128 - the only config exception is T2-workspace on packages/config/rust/src/lib.rs, and its reason says it goes when the provider module leaves the crate
> packages/component-authority/model/components.yaml:119-120 - config is hexagon infra, stack T1-identity
> packages/component-authority/model/components.yaml:192-193 - git is stack T2-workspace
> packages/config/rust/Cargo.toml:23 - optional fgos-git path dependency
> packages/config/rust/Cargo.toml:32 - feature host-provider enables dep:fgos-git
> domains/coding/rust/src/authority/check/cargo.rs:24-30 - every path dependency under [dependencies] counts as an edge, optional ones included
> packages/config/rust/src/lib.rs:37-38 - provider module declared behind the host-provider feature
> packages/config/rust/src/provider.rs:12 - use fgos_git::{GitDriver, OperationError}
> packages/config/rust/src/provider.rs:228 - roots() asks Git for the trusted main root
> packages/config/rust/src/provider.rs:248-261 - project_file_tracked() lists tracked paths
> packages/config/rust/src/provider.rs:319 - effective_value() is the in-process reader and goes through roots()
> apps/fgos/Cargo.toml:26 - apps/fgos enables host-provider
> domains/coding/rust/Cargo.toml:23 - the coding pack enables host-provider
> docs/platform/config/spec.md:8 - the Node facade src/config/facade.mjs was deleted after b9912669cd
> plans/261202-1059-tier-1-identity-config-holder-lock-one-door/reports/lead-261203-0822-closing.md:65 - p-fzuhplcgan is open only for the crate-root T2 exception

Source: p-fzuhplcgan

discussion: settled
