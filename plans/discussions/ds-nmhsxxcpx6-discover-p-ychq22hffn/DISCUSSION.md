---
id: ds-nmhsxxcpx6
title: "Discovery: Event store: prove the non-Linux platforms for spec §23.2 items 9 and 10 (windows-x64 addon, APFS, NTFS, WSL2 power loss)"
status: open
source:
  - p-ychq22hffn
created: 2026-12-25
case: wf-run-1798167429193-56071591
---

# Discovery: Event store: prove the non-Linux platforms for spec §23.2 items 9 and 10 (windows-x64 addon, APFS, NTFS, WSL2 power loss)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Item 9: CI already builds and tests the whole workspace, node addon included, on windows-latest, and releases stopped shipping a native addon on 2026-12-16, so the status row's wording is out of date. Item 10: still open. The only harness is Linux ext4 with dm-flakey, so it cannot produce APFS or NTFS results, and no hosted runner can cut power.

**Open: the missing point**

> Which proof closes item 10 on APFS, NTFS and WSL2, with no machines for them: (a) a new power-cut method per platform (for example a hard reset of a virtual machine, and where it runs), or (b) a recorded decision that accepts the reasoned, unmeasured durability claim and narrows the stated guarantee. The spec already records an unanswered-in-text owner question of exactly this kind for NTFS (spec.md:1296). The owner's 2026-12-04 answer puts macOS and Windows in scope but does not say which proof is enough, and does not name WSL2.

**Evidence**

> docs/platform/event-store/spec.md:736 - item 10: ext4 power-loss simulation loses no acked event; APFS, NTFS and WSL2 stay unsupported claims until measured
> docs/platform/event-store/spec.md:754 - status table: ext4 PASS 20/20; APFS, NTFS, WSL2 unmeasured, waiting on p-ychq22hffn
> docs/platform/event-store/spec.md:649 - Event Store runs on Linux, macOS and Windows; APFS and NTFS power-loss proofs unmeasured because a CI runner cannot cut power
> docs/platform/event-store/spec.md:1296 - NTFS durability is reasoned, not measured; owner question: accept it as macOS was accepted for APFS, or keep Windows writes refused until measured
> scripts/event-store/power-loss.sh:59 - requires dmsetup, losetup, mkfs.ext4 and dm-flakey; line 74 refuses an image directory not on ext4
> Inference, not measured: running power-loss.sh inside WSL2 would cut a dm device inside the guest, so it would not measure loss of the WSL2 virtual disk on a Windows host
> Cargo.toml:6 - packages/execution/node-addon is a workspace member
> .github/workflows/ci.yml:443 - cross-os-windows-cargo job; line 489 runs cargo test --locked --workspace on windows-latest
> plans/261220-1626-windows-ci-green/reports/phase-09.md:13 - scratch run 50678577510: whole-workspace cargo test on windows-latest succeeded, 0 failed (interim report; the current main run was not checked)
> packages/distribution/rust/src/manifest.rs:12 - version 2 releases, the shape now built, carry no components.nativeAddon (commit 13b163ff55, 2026-12-16)
> docs/platform/event-store/spec.md:753 - item 9 row still cites activation refusing a linux-x64 payload without components.nativeAddon and a retired test
> Footprint of a likely change: docs/platform/event-store/spec.md (sections 22, 23.2 and decision history); if a measurement is chosen, also scripts/event-store/power-loss.sh, scripts/event-store/power-loss-driver.mjs and a workflow or host procedure for the reset

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Event store: prove the non-Linux platforms for spec §23.2 items 9 and 10 (windows-x64 addon, APFS, NTFS, WSL2 power loss)
> 
> 
> # Why
> 
> Item 9 has no windows-x64 native-addon build result. Item 10 passed power loss 20/20 only on ext4 (verification-261021-1202); APFS, NTFS and WSL2 are unmeasured. Both items stay open before acceptance. Found by tier-3 plan 261203-0930 phase 10 while rechecking event-store spec §23.2 on main (docs/platform/event-store/spec.md §23.2 status table).
> 
> # Done when
> 
> A windows-x64 addon build result exists and power-loss.sh results for APFS, NTFS and WSL2 are recorded, or the spec narrows the supported filesystems with a recorded decision; the §23.2 table cites the result.
> 
> # Notes
> 
> Needs hosts this machine does not have; the owner decides which platforms are in scope.
> 
> 2026-12-04, plan 261203-1922: owner item, needs macOS, Windows and WSL2 hosts and the owner's platform scope for section 23.2; handed to the secretary by plan 261203-1922.
> 
> Owner answer 2026-12-04 12:18 (in chat with the secretary): spec 23.2 must cover macOS and Windows as well as Linux. Constraints he gave: the project is public, so hosted runners are not limited; the worry is no machine to run on and CI being too slow. Feature lanes keep working on Linux and are not held by the macOS and Windows runs; those runs come after the compatibility fixes and report separately. The CI shape is backlog row opened beside this one.

**Open point**

> Which proof closes item 10 on APFS, NTFS and WSL2, with no machines for them: (a) a new power-cut method per platform (for example a hard reset of a virtual machine, and where it runs), or (b) a recorded decision that accepts the reasoned, unmeasured durability claim and narrows the stated guarantee. The spec already records an unanswered-in-text owner question of exactly this kind for NTFS (spec.md:1296). The owner's 2026-12-04 answer puts macOS and Windows in scope but does not say which proof is enough, and does not name WSL2.

Source: p-ychq22hffn
