---
id: ds-otxqmnn6dt
title: "Discovery: Live proof of stop-self-congestion criterion 9 after the release that carries it"
status: settled
source:
  - p-juxlgebsmu
created: 2026-12-24
case: wf-run-1798110965734-e2191ba2
---

# Discovery: Live proof of stop-self-congestion criterion 9 after the release that carries it

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Criterion 9 gives the measures and thresholds, the measurement owner is the supervisor, and the results go in reports/live-measure.md, which no search hit shows as existing yet. No product decision is open. The plan also defines a cold call as the first call after 60 s idle.

## 4. Quyết định đã chốt

**D1**

> Record the results in plans/261213-0816-stop-self-congestion/reports/live-measure.md, including any measure that misses its threshold

**D2**

> A cold read is the first call after 60 s idle, with no heavy job running

**D3**

> Check a head's /tmp with stat -f on /proc/<pid>/root/tmp of a fresh head, and also record that Shmem stays flat, as the closing report asks

## Hand-off

**Outcome (the item as written)**

> Live proof of stop-self-congestion criterion 9 after the release that carries it
> 
> 
> # Why
> 
> Named follow-up of plan 261213-0816-stop-self-congestion: criterion 9 is [core][live-proof: supervisor] and can only be measured on an activated release carrying the plan.
> 
> # Done when
> 
> On the activated release: a burst of 20 cold read verbs leaves at most 1 `events sync --opportunistic` 3 s after; a cold `fgos backlog query ready` runs under 1 s and a cold `fgos questions list` under 2 s with no heavy job running; 24 h after activation `find .git/fgos/git/compacted -name 'remote-*' -mmin +1440 | wc -l` reads 0; a head's /tmp is on disk. Results recorded in the plan's reports.
> 
> # Notes
> 
> Owner of the measurement: supervisor. Full measure list: plans/261213-0816-stop-self-congestion/reports/closing-report.md, Named follow-ups.

**Verify command**

> f=plans/261213-0816-stop-self-congestion/reports/live-measure.md; test -s "$f" && grep -q 'events sync' "$f" && grep -q 'backlog query ready' "$f" && grep -q 'questions list' "$f" && grep -q 'remote-' "$f" && grep -q '/tmp' "$f"

**Evidence**

> plans/261213-0816-stop-self-congestion/plan.md:153 - criterion 9 is [core][live-proof: supervisor] with its measures and thresholds, and defines cold as after 60 s idle
> plans/261213-0816-stop-self-congestion/plan.md:160 - results are recorded in reports/live-measure.md
> plans/261213-0816-stop-self-congestion/reports/closing-report.md:70 - named follow-up adds that a head's /tmp is on the disk filesystem and Shmem stays flat
> plans/261213-0816-stop-self-congestion/phase-09-sandbox-tmp-on-disk.md:82 - the head /tmp live check is stat -f on /proc/<pid>/root/tmp
> .fgos/installation/activation.json:10 - the current release was activated 2026-12-24T02:38:46Z, after the plan's last land 2f4c389e75 (2026-12-14); that the release contains that land is inferred from the dates, not checked

Source: p-juxlgebsmu

discussion: settled
