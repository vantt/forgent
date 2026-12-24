---
id: ds-c644qjkukg
title: "Discovery: Re-measure fgos doctor wall time on the activated release (H2: 15 s vs 12 s)"
status: settled
source:
  - p-ssablbty6c
created: 2026-12-24
case: wf-run-1798098637188-2730336f
---

# Discovery: Re-measure fgos doctor wall time on the activated release (H2: 15 s vs 12 s)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Measure `fgos doctor` wall time on the activated post-HNR release (v0.2.0-rc.53 in this checkout, which contains land point 2, 6843667507) and record it against 12 s. No product code change is needed. Missing the target is still a valid recorded result.

## 4. Quyết định đã chốt

**D1**

> Done means the measured figure is recorded against 12 s; meeting the target is not required by the item's Done when.

**D2**

> Follow the earlier measuring convention: 3 runs of `/usr/bin/time -f %e fgos doctor --json </dev/null` in the main checkout at load <= 2, with median, load average, host, release version, each row's elapsedMs and the 10 slowest rows.

**D3**

> The source criterion names fg-server2 as the measurer, so run it there, or name the host actually used in the record.

**D4**

> Write the result as one line of the form `p-ssablbty6c: fgos doctor median <n> s on <release> at <host>, target 12 s` in a report under plans/, so the verify command can find it.

## Hand-off

**Outcome (the item as written)**

> Re-measure fgos doctor wall time on the activated release (H2: 15 s vs 12 s)
> 
> 
> # Why
> 
> harden-next-round live-proof follow-up for the H2 doctor-time item. Source: plans/261124-1026-harden-next-round/reports/program-close.md
> 
> # Done when
> 
> fgos doctor wall time on the activated post-HNR release is recorded against the 12 s target.
> 
> # Notes
> 
> Opened at the close of plans/261124-1026-harden-next-round (phase 5r).

**Verify command**

> grep -rE 'p-ssablbty6c: fgos doctor median [0-9.]+ s .*target 12 s' plans

**Evidence**

> plans/backlog/p-ssablbty6c-re-measure-fgos-doctor-wall-time-on-the-activated-release-h2-15-s-vs-12-s.md:20 - Done when: wall time on the activated post-HNR release is recorded against the 12 s target
> plans/261124-1026-harden-next-round/plan.md:105 - doctor wall time at or below 12 s (HARDEN H2), measured by fg-server2 on the activated release
> plans/261124-1026-harden-next-round/reports/program-close.md:75 - p-ssablbty6c is the live-proof follow-up for this re-measure
> .fgos/installation/activation.json - the activated release is v0.2.0-rc.53, activated 2026-12-24T06:50:43Z; `git tag --contains 6843667507` includes v0.2.0-rc.53
> plans/261106-1216-doctor-readiness-only/phase-13-remeasure-and-close.md:15 - earlier measuring method: 3 runs at load <= 2 with per-row elapsedMs
> packages/distribution/rust/src/doctor.rs:68 - `timed` stamps each doctor row with elapsed milliseconds
> plans/reports/closing-261113-1947-harden-t9-host-surface.md:56 - earlier figure of 14990 ms with 109 rows against the 12 s target

Source: p-ssablbty6c

discussion: settled
