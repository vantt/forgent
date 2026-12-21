---
id: p-ychq22hffn
title: "Event store: prove the non-Linux platforms for spec §23.2 items 9 and 10 (windows-x64 addon, APFS, NTFS, WSL2 power loss)"
status: proposed
priority: P3
area: event-store
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-03
createdBy: lead:fgos-xao4@fg-server2
---

# Why

Item 9 has no windows-x64 native-addon build result. Item 10 passed power loss 20/20 only on ext4 (verification-261021-1202); APFS, NTFS and WSL2 are unmeasured. Both items stay open before acceptance. Found by tier-3 plan 261203-0930 phase 10 while rechecking event-store spec §23.2 on main (docs/platform/event-store/spec.md §23.2 status table).

# Done when

A windows-x64 addon build result exists and power-loss.sh results for APFS, NTFS and WSL2 are recorded, or the spec narrows the supported filesystems with a recorded decision; the §23.2 table cites the result.

# Notes

Needs hosts this machine does not have; the owner decides which platforms are in scope.

2026-12-04, plan 261203-1922: owner item, needs macOS, Windows and WSL2 hosts and the owner's platform scope for section 23.2; handed to the secretary by plan 261203-1922.

Owner answer 2026-12-04 12:18 (in chat with the secretary): spec 23.2 must cover macOS and Windows as well as Linux. Constraints he gave: the project is public, so hosted runners are not limited; the worry is no machine to run on and CI being too slow. Feature lanes keep working on Linux and are not held by the macOS and Windows runs; those runs come after the compatibility fixes and report separately. The CI shape is backlog row opened beside this one.
