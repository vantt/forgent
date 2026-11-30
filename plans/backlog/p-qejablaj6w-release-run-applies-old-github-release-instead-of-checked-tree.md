---
id: p-qejablaj6w
title: "A release run with green checks applies the old v0.1.0 from GitHub instead of the tree it checked, fails git-addon-missing, and its rollback fails git-wal-unreadable (packaging-distribution, P1; source: supervisor wake 2026-11-30, help event e1170dd809648c0b)"
status: proposed
priority: P1
area: packaging-distribution
created: 2026-11-30
---

# Why

The supervisor's release run of 2026-11-29 16:04Z (`.fgos/runtime/head-tickets/supervisor-forgent/c-420473-1795968267669.log`) passed its checks. The apply step then printed "no local release given; downloading latest release". It downloaded and verified `fgos-v0.1.0-x86_64-unknown-linux-gnu.tar.gz` from GitHub. That release predates the `git-wal-v1` addon, so the apply refused `git-addon-missing: linux-x64 requires components.nativeAddon with git-wal-v1`. The rollback then failed `git-wal-unreadable: incomplete or corrupt operation scan`. Supervisor releases have been stopped since then (owner question q-gnb3nojqce). Disk and memory are not the cause; discussion ds-sk6z2kthec found this while shaping release resource use.

The same discussion (F4/F9) also found 8 dead release-check checkouts in `forgent-worktrees/release-check-c-*`, about 8.4G each, whose release-run tickets still read `running`.

# Done when

The release recipe hands the apply step the release it just built and checked, so a release run never applies anything else. A missing local release is refused by name, never answered with a download of `latest`. The rollback after a failed apply restores the previous activation, or names exactly what it could not read. One owning test runs a release whose apply input is missing and shows the refusal with no download. A settled or dead release run also settles its ticket and removes its release-check checkout.

# Notes

Related: `p-yfpixqfmdq` (what `fgctl` does with a release that predates `git-wal-v1`, an owner decision), `p-7lbid77g4g` (`git-addon-missing` has no recovery), discussion `ds-sk6z2kthec-release-stops-filling-disk-and-memory`.
