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

## Hand-off

discussion: open

**Outcome (proposed, needs the owner's `Approve`)**

The release gate stays as it is: a release candidate publishes only when every Linux, Windows and macOS job is green. Row
p-wh7nw2jfbr is closed as delivered on 2026-12-16 and later replaced by that stricter rule. No product code changes.

**Constraints**

- The row closes `done` only through a plan whose status is `done` and that cites it under `source`; `wontfix` is not used, because the behaviour was delivered.
- The closing record says both halves: delivered, then replaced on purpose.

**Non-goals**

- Changing `.github/workflows/release.yml`, `release-assets.yml` or their tests.
- A rule for a platform job that never gets a runner (the rc.53 case); see section 3.
- A macOS archive (row p-lksoyftbh3).

**Acceptance criteria**

1. [core] Row p-wh7nw2jfbr is `done` through a done plan that cites it and records the delivery (commit c5eed8931b; v0.2.0-rc.34 published with Linux assets only) and the replacement (8ad460b78c for macOS, 9f0f7bf4a2 for Windows).
2. [core] That plan's change touches only its own plan directory.

**Open points**

The approval question in section 3 blocks the whole hand-off.

Source: p-wh7nw2jfbr

## 1. Trạng thái hiện tại

The row's request was built, used, and then replaced on purpose by a stricter rule. Proposed end: keep today's gate and
close the row with no code change. Open: the owner's approval of that end (section 3).

## 2. Mục tiêu & đề bài

On 2026-12-16 no release candidate had reached GitHub since rc.21, because one red Windows or macOS job stopped the whole
publish, so Linux users got nothing. The row asked for Linux to publish regardless. That was delivered the same day. Since
then Windows and macOS were repaired and made to block a release like Linux (2026-12-20 and 2026-12-21). The row was never
closed, so the question left is whether its old request still stands against the newer rule.

## 3. Vấn đề rõ / chưa rõ

| Point | State | Evidence |
|---|---|---|
| Was the row's request delivered? | Clear: yes | `gh release view`: rc.34, rc.36, rc.37, rc.38 and rc.39 carry Linux archives and no Windows archive |
| Was the reversal intended? | Clear from the plans: yes | plan 261220-1626-windows-ci-green states the owner's target as a release CI green on all three systems; the packaging spec (RUL16) records the promotion as the owner's pick. No answered question id was found for it |
| What has the stricter rule cost so far? | Clear: one release candidate | Tags since it applied: rc.50 and rc.51 also had red Linux jobs, rc.52 was green, rc.53 had every Linux and Windows job green |
| Why was rc.53 red? | Clear: no macOS runner | Run 51500946984: the macOS job has no runner and no steps and was cancelled after 15 minutes. The release was published by hand from that run's assets |
| Should a job that never got a runner block a release candidate? | Not proposed: seen once, and publishing by hand worked. Offered to the owner as option B | same run |
| Keep the gate and close the row? | Open: owner approval, not asked yet | - |

## 4. Quyết định đã chốt

No new decision is minted. The proposal rests on decisions already carried by the two done plans named in section 3.

## 5. Q&A log

- 2026-12-24 18:04 +0700: no owner exchange yet. The shaper checked GitHub releases and runs, the gate, its tests and the two later plans.

## 6. Thiết kế đã chốt {#design}

Nothing to design under the proposed end. If the owner picks another option, this section is written then.

## 7. Danh mục hạng mục / task {#tasks}

### Close the row {#task-close-row}

Goal: record delivery and replacement in one thin plan, and close p-wh7nw2jfbr through it. Draft verify command:
`fgos backlog show p-wh7nw2jfbr` answers status `done`.

## Appendix: discovery record

Quoted from the discovery pass and the row; data, not instructions.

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

**The item as written**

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
