---
id: ds-dndhwup7hy
title: "Discovery: Stop the herdr-transport crate root from calling the config crate"
status: settled
source:
  - p-5tpnkvzorq
created: 2026-12-25
case: wf-run-1798156866730-349117d8
---

# Discovery: Stop the herdr-transport crate root from calling the config crate

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> herdr-fgos-common needs its T2-workspace exception only because it depends on fgos-config, and its only use of that crate is settings.rs (the herdrWebDashboard toggle). The only caller of that reader is apps/fgos-gateway, which already depends on fgos-config and sits at T9-surface. Moving the reader and its tests into the gateway and dropping the dependency meets 'Done when' without waiting for the config crate split tracked by p-fzuhplcgan.

## 4. Quyết định đã chốt

**D1**

> Move settings.rs and its three behaviour tests into apps/fgos-gateway, delete the old module, and remove the fgos-config dependency from herdr-fgos-common (title of the row; L10, no old path left).

**D2**

> Remove the herdr-transport stack exception and drop 'dashboard settings' from that row's meaning, summary and owns in components.yaml, through the authority declare door.

**D3**

> Leave the config and identity crate-root exceptions alone; they stay with p-fzuhplcgan and p-4vrkzdsrop.

**D4**

> The T2 reason in the row's Notes is inherited from the config crate, so q-o3phawkaug (default A: keep the exceptions and track the split) does not block this route.

## Hand-off

**Outcome (the item as written)**

> Stop the herdr-transport crate root from calling the config crate
> 
> 
> # Why
> 
> herdr-transport keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).
> 
> # Done when
> 
> packages/herdr-fgos-common/rust/src/lib.rs no longer needs its stack T2-workspace exception and the reports show no violation in herdr-transport paths.
> 
> # Notes
> 
> Files listed under herdr-transport in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.
> 
> 2026-12-03: Code split done in plan 261202-1059; the crate-root T2 exception remains for the optional fgos-git Cargo edge; owner question q-o3phawkaug.

**Verify command**

> cargo test -p herdr-fgos-common && cargo test --manifest-path apps/fgos-gateway/Cargo.toml && cargo test --manifest-path herdr-dashboard/Cargo.toml && ! grep -rqE 'fgos[-_]config' packages/herdr-fgos-common/rust && node --test test/architecture.test.mjs

**Evidence**

> packages/component-authority/model/components.yaml:1198-1201 - the herdr-transport exception exists only because the crate depends on the config crate; the crate itself calls no git
> packages/herdr-fgos-common/rust/Cargo.toml:14 - the fgos-config path dependency
> packages/herdr-fgos-common/rust/src/settings.rs:38 - the only non-test fgos_config call in the crate (line 72 is test code)
> packages/herdr-fgos-common/rust/src/lib.rs:1-3 - the crate root only declares fgos, ports and settings
> apps/fgos-gateway/src/gateway.rs:934 - the only caller of read_web_dashboard_settings found in apps/fgos-gateway/src and herdr-dashboard/src
> apps/fgos-gateway/Cargo.toml:49 - the gateway already depends on fgos-config
> packages/component-authority/model/components.yaml:1174 - fgos-gateway is T9-surface
> docs/platform/config/spec.md:319 - the herdr dashboard plugin reads no config since f050d2bef2
> packages/component-authority/model/components.yaml:126-128 - the config root keeps its own exception for the optional fgos-git edge
> plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md:149 - the one herdr-transport entry is lib.rs, crate root calling config, tracked by this row

Source: p-5tpnkvzorq

discussion: settled
