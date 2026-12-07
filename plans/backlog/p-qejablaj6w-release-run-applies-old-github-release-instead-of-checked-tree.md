---
id: p-qejablaj6w
title: "A release run with green checks applies the old v0.1.0 from GitHub instead of the tree it checked, fails git-addon-missing, and its rollback fails git-wal-unreadable (packaging-distribution, P1; source: supervisor wake 2026-11-30, help event e1170dd809648c0b)"
status: done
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

Recurred 2026-12-04 (supervisor release ticket `c-3020880-1796344944048`, 00:42Z to 01:17Z, help event d4b406b490c6f8de). This time the apply did activate the checked tree (activation sha256:352ee2b6…, 01:11Z), then exited 1 because the post-activation doctor answered "not ready" on four standing items (work-step-vocabulary tsk-5db, provider-capacity quarantine, active-release-matches-checkout, credential-copies-retained). The rollback still printed "no local release given; downloading latest release", fetched GitHub v0.1.0 and exited 2 on `git-addon-missing`. The new release stayed active and plain `fgos` works. Log: `.fgos/runtime/head-tickets/supervisor-forgent/c-3020880-1796344944048.log`, lines 18132-18143.

Merged 2026-12-05 from the duplicate p-7bpw76lws4: also done when fgos release run leaves .fgos/distribution.json byte-identical on the local-build upgrade path, and the doctor fix text at packages/distribution/rust/src/release_rows.rs:734 (still says commit the moved pin) matches.

Plan 261205-1653 (2026-12-07): landed in 835aa5612a, 5748c34e69 and 81186b9cc9 (owner answer q-k3mfipgecd A): recipe key release.stage stages the checked tree in the check checkout, the apply step gets it as FGCTL_FROM, and fgctl upgrade in a release run with no source refuses release-run-needs-source instead of downloading. The recipe value is the owner's argv, listed in the plan's closing report.
