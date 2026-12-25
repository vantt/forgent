---
id: ds-pnj2lbcazh
title: "Discovery: design-lap upgrade faults (a) and (e): the build path pins the toolchain outside a worktree, and the default pick through agy-herdr is explained or fixed"
status: settled
source:
  - p-sr57vj5afx
created: 2026-12-25
case: wf-run-1798165828295-9a31b639
---

# Discovery: design-lap upgrade faults (a) and (e): the build path pins the toolchain outside a worktree, and the default pick through agy-herdr is explained or fixed

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Neither fault needs a product decision. (a): rustup picks the toolchain file from the working directory, so a cargo command started outside the checkout takes the machine default; the documented local build in measure-a-real-case section 5 names neither the directory nor the pin. (e): gemini through agy-herdr is picked because it is configured first in the preference lists; the pane failure matches the long-brief delivery fault fixed by dd26e81dd after the 2026-11-15 report, and a real agy-herdr-bwrap run on design-lap passed on 2026-11-18. That this fix explains the original failure is an inference, and that run is not recorded as a no-provider pick, so one such run on design-lap is still required.

## 4. Quyết định đã chốt

**D1**

> (a) Pin in the documented build path (run cargo from the checkout root, where rust-toolchain.toml applies, or pass +1.99.0). No doctor row: release installs need no Rust toolchain, and a rule about the repository's own files does not go into doctor.

**D2**

> (e) Keep gemini/agy-herdr-bwrap as the default pick. Run `fgos run` without --provider on design-lap on the current release; if it passes, record dd26e81dd as the cause and fix, and if it fails, diagnose that run's evidence before closing (e).

**D3**

> Planning must treat the design-lap run as a live proof with a named executor; it cannot be proven from another checkout.

## Hand-off

**Outcome (the item as written)**

> design-lap upgrade faults (a) and (e): the build path pins the toolchain outside a worktree, and the default pick through agy-herdr is explained or fixed
> 
> 
> # Why
> 
> Upgrading design-lap to rc.10 surfaced five faults; (b), (c) and (d) were fixed or written down (d17ff9760d, c402f5043d). (a) the documented build path does not pin the Rust toolchain outside a worktree, and (e) the default executor pick through agy-herdr was not explained; both need a session on design-lap.
> 
> # Done when
> 
> (a) the documented build path pins the toolchain, or doctor names the missing pin; (e) the default pick through agy-herdr has a cause and a fix or a decision, checked on design-lap.
> 
> # Notes
> 
> Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-lndtbwbjjl that is still open.

**Verify command**

> rg -q 'rust-toolchain' docs/how-to/measure-a-real-case.md

**Evidence**

> docs/how-to/measure-a-real-case.md:117 - the local build is `cargo build --release --workspace`, with no working directory or toolchain named
> Cargo.toml:91 - rust-version = "1.99", so an older default cargo stops with a named error
> CHANGELOG.md:897 - rust-toolchain.toml pins 1.99.0 for source builds; release installs do not build
> scripts/run-rust-dev-host.mjs:120 - fgos:dev already runs cargo with cwd set to the checkout root, so that path is pinned
> README.md:27 - a release install needs no Rust toolchain
> core/config-standard/runner.yaml:429 - agy-herdr-bwrap gemini is first in the preference list shown (fgos-coding-implement); code:implement at line 437 is the same
> CHANGELOG.md:752 - execute.prefer's first executor is gemini
> plans/261117-0833-standardize-invocation-and-account-config/phase-01-fix-agy-herdr-brief-delivery.md:15 - agy-herdr ended `other` because a 6 KB brief is ingested slowly
> plans/reports/lead-claude-261117-1134-design-lap-account-and-invocation-config-for-other-machines.md:281 - design-lap avoided the herdr form because it failed on long briefs until dd26e81dd
> CHANGELOG.md:1001 - the agy 1.5.2 start banner that swallowed Enter is dismissed before the brief is typed (already in a release before rc.10)
> CHANGELOG.md:812 - rc.11 replaced a gemini flagship model that agy refuses
> plans/261017-1313-fgos-platform-program-board/log.md:404 - 2026-11-18, design-lap: agy-herdr-bwrap real run ok (75 s) with dd26e81dd

Source: p-sr57vj5afx

discussion: settled
