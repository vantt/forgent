---
id: ds-ojphuz26rd
title: "Discovery: A release candidate publishes its Linux assets even when the Windows or macOS legs fail"
status: open
source:
  - p-wh7nw2jfbr
created: 2026-12-24
case: wf-run-1798107723019-c8652111
---

# Discovery: A release candidate publishes its Linux assets even when the Windows or macOS legs fail

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row's behaviour was built and landed (c5eed8931b, merge 84755231d9), then reversed by two plans now marked done: macOS legs bound the release on 2026-12-20 and Windows legs on 2026-12-21. The row is still 'proposed' and asks for Linux publishing 'whatever the Windows and macOS legs do', which today's gate and its tests forbid.

**Open: the missing point**

> Does the owner still want a release candidate to publish from Linux assets when a Windows or macOS job is red? If no (what the later plans and the packaging spec indicate), the row needs no code and someone must decide how to close it as delivered then superseded. If yes, that reverses acceptance criterion 4 of plan 261220-1626-windows-ci-green and criterion 3 of plan 261220-1049-macos-ci-green.

**Evidence**

> git show --stat 84755231d9 - 'land fast-p-wh7nw2jfbr/p01' (2026-12-16) changed release.yml, release-assets.yml, the packaging spec, the how-to, the packaging test and a changelog fragment
> .github/workflows/release.yml:52 - the publish job comment says Windows and macOS legs decide like a Linux job, for a release candidate and a release alike
> .github/workflows/release.yml:93 - every job except publish must be 'success', otherwise publish refuses
> test/scripts/release-packaging.test.mjs:306 and :322 - tests require a red Windows job or macOS leg to refuse a release candidate
> docs/platform/packaging-distribution/spec.md:870 - until 2026-12-21 a release candidate shipped from the Linux assets when a Windows job failed; it no longer does
> docs/platform/packaging-distribution/spec.md:872 - macOS and Windows legs are required; promoting a leg to required was the owner's pick once it was green on main
> plans/261220-1626-windows-ci-green/plan.md (status done), criterion 4 - Release fails a release candidate when any Windows job is red; its outcome states the owner's target of a release CI green on all three systems
> plans/261220-1049-macos-ci-green/plan.md (status done), criterion 3 - Release fails when a macOS leg is red
> git log: 8ad460b78c (macOS bound) and 9f0f7bf4a2 (Windows bound) are the commits that replaced the fallback
> .fgos/distribution.json (uncommitted working-tree change) - pins v0.2.0-rc.53, which suggests releases past rc.32 are being published; not confirmed on GitHub because gh needed an approval this session does not have

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A release candidate publishes its Linux assets even when the Windows or macOS legs fail
> 
> 
> # Why
> 
> Release runs for v0.2.0-rc.22 to rc.31 were all red and skipped publish. On rc.31 the failing jobs were: assets for x86_64-pc-windows-msvc (failing step 'External consumer proof (Windows PowerShell 5.1)'), the addon reproducibility job for the same target, and cross-os on windows and macos. publish needs [assets, suite], and assets builds every target, so one Windows step keeps Linux users from getting any rc. The newest published release is still v0.2.0-rc.21. The owner ordered on 2026-12-16: release Linux first, then keep fixing Windows, then macOS.
> 
> # Done when
> 
> A tagged rc publishes a GitHub pre-release carrying the Linux assets when the Linux deciding jobs are green, whatever the Windows and macOS legs do; the release page names the platforms that were not published; the next rc (v0.2.0-rc.32 or later) is cut from main and appears on GitHub with Linux assets. Windows and macOS publishing is restored by the follow-up fix rows, not by this row.
> 
> # Notes
> 
> Evidence: gh run 49522923559 (rc.31 release run). Do not change what the suite checks on Linux. Related rows: p-ef3z4balgk (macOS doctor Git tests, Windows jobs, flaky containment test).
> 
> Planner input, 2026-12-16: the fast lane refused this row because the fix edits `.github/workflows/release.yml` and `release-assets.yml`, so it needs a full plan. Design and footprint (not built or tested): plans/261216-1300-fast-p-wh7nw2jfbr/reports/lead-261216-1304-linux-first-release-escalation.md. Kept worktree, no changes in it: /home/vantt/projects/forgent-worktrees/261216-1300-fast-p-wh7nw2jfbr-p01, branch `fast-p-wh7nw2jfbr/p01`. The criterion "the next rc appears on GitHub with Linux assets" is provable only after land: mark it `[core][live-proof: supervisor]`.
> 
> Result of v0.2.0-rc.33 (run 49739969707), 2026-12-16: the publish gate worked as designed and refused, so nothing is on GitHub. Its only red Linux job was `suite / addon reproducibility / compare addon digests (x86_64-unknown-linux-gnu)`. The release's own Linux assets and their digest comparison were green. Four builds of the Linux addon ran: three on runner image ubuntu22/20261207.385.1 gave the same digest (f52f53fc...), and the one on 20261213.390.1 (suite independent addon, job 153226165385) gave 316e5438.... The newer image has libc6-dev 2.35-0ubuntu3.19 instead of 3.18. Likely cause, not proven by a rebuild: GitHub was rolling out a new image during the run, so the two builds being compared used different C library files. `runs-on: ubuntu-22.04` does not pin the image, so this can return at every image rollout. A lasting fix makes both builds use the same pinned build environment, or makes the comparison recognise different images.
> 
> Second case, 2026-12-16: the main run 49792622290 (Release assets check, commit abc3676cae) failed the same Linux comparison. Its shipped addon was built on runner image 20261213.390.1 and its independent addon on 20261207.385.1. In the release run of v0.2.0-rc.34 (49780549871) all four Linux addon builds ran on 20261207.385.1, and the `assets` comparison passed. This fits the runner-image cause above; still not proven by a rebuild. While both images are in rotation, any release run can fail this way by chance.

**Open point**

> Does the owner still want a release candidate to publish from Linux assets when a Windows or macOS job is red? If no (what the later plans and the packaging spec indicate), the row needs no code and someone must decide how to close it as delivered then superseded. If yes, that reverses acceptance criterion 4 of plan 261220-1626-windows-ci-green and criterion 3 of plan 261220-1049-macos-ci-green.

Source: p-wh7nw2jfbr
