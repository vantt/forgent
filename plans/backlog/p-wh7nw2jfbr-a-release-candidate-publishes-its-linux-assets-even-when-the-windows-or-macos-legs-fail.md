---
id: p-wh7nw2jfbr
title: A release candidate publishes its Linux assets even when the Windows or macOS legs fail
status: proposed
priority: P1
area: packaging-distribution
workType: task
goal: p-tspf3xe4qr
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-x2in@fg-server2
---

# Why

Release runs for v0.2.0-rc.22 to rc.31 were all red and skipped publish. On rc.31 the failing jobs were: assets for x86_64-pc-windows-msvc (failing step 'External consumer proof (Windows PowerShell 5.1)'), the addon reproducibility job for the same target, and cross-os on windows and macos. publish needs [assets, suite], and assets builds every target, so one Windows step keeps Linux users from getting any rc. The newest published release is still v0.2.0-rc.21. The owner ordered on 2026-12-16: release Linux first, then keep fixing Windows, then macOS.

# Done when

A tagged rc publishes a GitHub pre-release carrying the Linux assets when the Linux deciding jobs are green, whatever the Windows and macOS legs do; the release page names the platforms that were not published; the next rc (v0.2.0-rc.32 or later) is cut from main and appears on GitHub with Linux assets. Windows and macOS publishing is restored by the follow-up fix rows, not by this row.

# Notes

Evidence: gh run 49522923559 (rc.31 release run). Do not change what the suite checks on Linux. Related rows: p-ef3z4balgk (macOS doctor Git tests, Windows jobs, flaky containment test).

Planner input, 2026-12-16: the fast lane refused this row because the fix edits `.github/workflows/release.yml` and `release-assets.yml`, so it needs a full plan. Design and footprint (not built or tested): plans/261216-1300-fast-p-wh7nw2jfbr/reports/lead-261216-1304-linux-first-release-escalation.md. Kept worktree, no changes in it: /home/vantt/projects/forgent-worktrees/261216-1300-fast-p-wh7nw2jfbr-p01, branch `fast-p-wh7nw2jfbr/p01`. The criterion "the next rc appears on GitHub with Linux assets" is provable only after land: mark it `[core][live-proof: supervisor]`.

Result of v0.2.0-rc.33 (run 49739969707), 2026-12-16: the publish gate worked as designed and refused, so nothing is on GitHub. Its only red Linux job was `suite / addon reproducibility / compare addon digests (x86_64-unknown-linux-gnu)`. The release's own Linux assets and their digest comparison were green. Four builds of the Linux addon ran: three on runner image ubuntu22/20261207.385.1 gave the same digest (f52f53fc...), and the one on 20261213.390.1 (suite independent addon, job 153226165385) gave 316e5438.... The newer image has libc6-dev 2.35-0ubuntu3.19 instead of 3.18. Likely cause, not proven by a rebuild: GitHub was rolling out a new image during the run, so the two builds being compared used different C library files. `runs-on: ubuntu-22.04` does not pin the image, so this can return at every image rollout. A lasting fix makes both builds use the same pinned build environment, or makes the comparison recognise different images.

Second case, 2026-12-16: the main run 49792622290 (Release assets check, commit abc3676cae) failed the same Linux comparison. Its shipped addon was built on runner image 20261213.390.1 and its independent addon on 20261207.385.1. In the release run of v0.2.0-rc.34 (49780549871) all four Linux addon builds ran on 20261207.385.1, and the `assets` comparison passed. This fits the runner-image cause above; still not proven by a rebuild. While both images are in rotation, any release run can fail this way by chance.
