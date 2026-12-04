---
id: p-jiiyn2oteu
title: CI runs macOS and Windows as a separate, non-blocking stage after Linux so feature lanes keep moving on Linux while platform compatibility is fixed (CI, priority high; owner 2026-12-04)
status: proposed
priority: P1
area: unplaced
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

The owner wants fgOS to support macOS and Windows as well as Linux (spec 23.2, p-ychq22hffn; Windows p-ffz65fjo6u). The project is public, so hosted runners are free of limits, but there is no local machine for those systems and the runs may be slow. If the macOS and Windows legs gate every land, feature lanes wait on compatibility work that has not been done yet.

# Done when

The CI workflow runs the macOS and Windows legs as their own stage that starts after the Linux stage passes, caches Rust builds so the legs stay short, and reports pass or fail without blocking the land door or Linux feature lanes until the owner promotes a leg to required; each leg's known failures are listed as backlog rows, and a leg is promoted to required once it is green on main for an agreed run count.

# Notes

Owner answer on p-ychq22hffn, 2026-12-04. Related: p-ffz65fjo6u (Windows runtime support), p-s7lnni5443 (CI Rust cache, done), p-3tokhhkr3t and p-23svpbx35t (pkm-core fetch on every OS). The rule for promoting a leg to required is an owner pick, to be asked when the first leg is green.
