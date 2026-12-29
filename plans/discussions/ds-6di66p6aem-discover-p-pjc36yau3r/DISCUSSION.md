---
id: ds-6di66p6aem
title: "Discovery: Windows clippy is not clean and nothing gates it (CI, priority low)"
status: settled
source:
  - p-pjc36yau3r
created: 2026-12-25
case: wf-run-1798166779502-6247f175
---

# Discovery: Windows clippy is not clean and nothing gates it (CI, priority low)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal and the done condition are unambiguous. A Windows clippy step already exists for fgos-process and fgos-holder-lock in process-containment.yml, but that leg is non-blocking and does not cover fgos-distribution. The required Windows job in ci.yml (cross-os-windows-cargo) is the place for a blocking gate. The private pkm-core clone that stopped CI in the 2026-12-03 note now has a build-env step. The named files now live in src/platform/, and the fetch.rs unused_mut warning appears already silenced. Current Windows lint output is unknown and will be found when the work runs.

## 4. Quyết định đã chốt

**D1**

> Gate rather than record a waiver: add a clippy -D warnings step for fgos-process and fgos-distribution to cross-os-windows-cargo in ci.yml, which its comment names a required leg.

**D2**

> Leave the owner's 2026-12-08 non-blocking setting on process-containment.yml unchanged.

**D3**

> Land-time clippy is a separate row (p-cjwu5qtesl) and is out of scope.

## Hand-off

**Outcome (the item as written)**

> Windows clippy is not clean and nothing gates it (CI, priority low)
> 
> 
> # Why
> 
> `cargo clippy -D warnings` for `x86_64-pc-windows-msvc` fails in `packages/process/rust/src/windows_job.rs` and `windows_spawn.rs`, and the msvc check warns `unused_mut` at `packages/distribution/rust/src/fetch.rs:316`. CI runs Windows tests but not Windows clippy, so new warnings land unseen.
> 
> # Done when
> 
> Windows clippy is clean on the touched crates and a CI job gates it, or the decision not to gate it is recorded.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> Supervisor, 2026-12-03: plan 261202-0538 closed without this row. Windows clippy is still not clean and CI cannot reach that step, because cargo cannot clone the private `pkm-core` dependency (plan closing report, criterion 3 debt). Its plan-done commit 4eb40e3022 had set it `done` by mistake; it stays open.

**Verify command**

> cargo clippy --locked --target x86_64-pc-windows-msvc -p fgos-process -p fgos-distribution --all-targets -- -D warnings

**Evidence**

> .github/workflows/process-containment.yml:36 - continue-on-error for every non-ubuntu leg (owner deferral 2026-12-08)
> .github/workflows/process-containment.yml:61 - Windows clippy covers only fgos-process and fgos-holder-lock
> .github/workflows/ci.yml:294 - workspace clippy runs in the ubuntu-only rust-workspace job
> .github/workflows/ci.yml:371 - comment states the macOS and Windows legs are required
> .github/workflows/ci.yml:443 - cross-os-windows-cargo runs cargo test with pkm-build-env and no clippy step
> packages/distribution/rust/src/fetch.rs:324 - cfg_attr(not(unix), allow(unused_mut)) is present on the DirBuilder binding
> packages/process/rust/src/platform/windows_job.rs:1 - current location of the file the item names; windows_spawn.rs is beside it
> plans/backlog-archive/p-3tokhhkr3t-ci-process-containment-workflow-is-red-on-all-three-legs-cargo-cannot-clone-the-private-pkm-core-dependency.md:25 - row done: pkm-build-env runs before every cargo step

Source: p-pjc36yau3r

discussion: settled
