---
id: ds-z3o7arjib2
title: "Discovery: Re-measure fgos doctor wall time on the activated release (H2: 15 s vs 12 s)"
status: settled
source:
  - p-ssablbty6c
created: 2026-12-24
case: wf-run-1798098566709-d93cf780
---

# Discovery: Re-measure fgos doctor wall time on the activated release (H2: 15 s vs 12 s)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row asks only for a recorded measurement, and the target (12 s), the subject (the activated post-HNR release) and the measuring host named at plan close (fg-server2) are all on record.

## 4. Quyết định đã chốt

**D1**

> Done is a recorded wall time compared with 12 s; a miss still satisfies the row, and speeding doctor up is outside this item.

**D2**

> Measure on fg-server2, the live-proof owner named at plan close, through the activated plain fgos, not the dev host.

**D3**

> Follow the earlier measurements' method: three timed runs with the load noted, the artifact digest recorded, and confirmation that the activated build contains 6843667507 (this was not confirmed at discovery).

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

> f=plans/reports/measure-p-ssablbty6c-doctor-wall-time.md; grep -q 'sha256:' "$f" && grep -q '12 s' "$f" && grep -qiE 'wall[^0-9]*[0-9]+(\.[0-9]+)? s' "$f"

**Evidence**

> plans/backlog/p-ssablbty6c-re-measure-fgos-doctor-wall-time-on-the-activated-release-h2-15-s-vs-12-s.md:20 - done when the wall time on the activated post-HNR release is recorded against the 12 s target
> plans/261124-1026-harden-next-round/reports/program-close.md:70 - live-proof follow-ups are owned by fg-server2
> plans/261124-1026-harden-next-round/reports/program-close.md:75 - p-ssablbty6c is the H2 re-measure of fgos doctor against 12 s
> plans/261124-1026-harden-next-round/reports/phase-04h-close.md:77-78 - doctor runs green on the activated release after the land, with wall time at or below 12 s as the H2 target
> .fgos/installation/activation.json:8 - the activated artifact is sha256:cccf0bd4478a8d3ed430e258eac06de86631c00714fe6e36f6dc5591e001a95c, activated 2026-12-24 from a local build
> packages/distribution/rust/src/doctor.rs:490 - doctor rows carry elapsedMs, so a miss can be broken down by row

Source: p-ssablbty6c

discussion: settled
