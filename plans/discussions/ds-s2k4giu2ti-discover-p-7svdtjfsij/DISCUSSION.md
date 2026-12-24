---
id: ds-s2k4giu2ti
title: "Discovery: A confined head's private /tmp lives in RAM and the agent CLI's task outputs fill it (13 GB in one lead), exhausting host memory"
status: open
source:
  - p-7svdtjfsij
created: 2026-12-24
case: wf-run-1798115018000-bc84dbbb
---

# Discovery: A confined head's private /tmp lives in RAM and the agent CLI's task outputs fill it (13 GB in one lead), exhausting host memory

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The harm in the title is already addressed in the source: each bwrap launch binds its own on-disk directory at /tmp (phase 9 of plan 261213-0816-stop-self-congestion, done), removed at settle or finalize-home. The plan keeps this row open. I found no mechanism that cleans the agent CLI's finished task outputs and no size cap on the sandbox /tmp.

**Open: the missing point**

> One scope decision: now that /tmp is on disk and no longer consumes RAM, should the row still deliver (a) cleanup of the agent CLI's finished task outputs on rotation and (b) a stated size cap for an 8-hour lead, or be closed or narrowed to what landed? The row asks for 'a stated cap' but states no value, and does not say what 'rotation' means. If (a) and (b) stay, shaping must fix the cap, the rotation event, and what happens when the cap is exceeded. Not checked: whether the agent CLI has its own retention or size setting for task outputs (web search was not permitted); it affects the design of (a), not this scope question. Also note that the measured 6 GB in one lead was a cargo target in the scratchpad, not task outputs, so cleaning task outputs alone would not have bounded that case.

**Evidence**

> packages/execution/engine/src/confinement/driver/bwrap.rs:963-973 - each launch allocates a private tmp directory and uses --bind <dir> /tmp; no --tmpfs /tmp remains
> packages/execution/engine/src/confinement/cleanup/marker.rs:65-74 - the default root is under XDG_CACHE_HOME or ~/.cache
> docs/platform/agent-confinement/spec.md:453-460 - settled fact: /tmp of a launch is on disk and removed at settle or finalize-home
> plans/261213-0816-stop-self-congestion/plan.md:4,10-12 - the plan is done and lists p-7svdtjfsij under keepOpen
> plans/261215-2006-plan-close-brings-source-rows-to-done/reports/rows-under-done-plans.md:43 - /tmp on disk since dee0cfb63d; not shown: task outputs cleaned on rotation, and an 8-hour lead under a stated cap
> plans/261213-0816-stop-self-congestion/phase-09-sandbox-tmp-on-disk.md:9-11 - 13 GB after about 7 hours; 6 GB of a later sample was a cargo target in the scratchpad
> plans/backlog/p-exymdhjk7h-an-ended-head-s-private-tmp-under-cache-fgos-confinement-is-never-cleaned-so-each-lead-that-builds-or-clones-there-leaves-gigabytes-behind.md:13-17 - cleanup of /tmp directories orphaned by an unclean end is a separate proposed row

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A confined head's private /tmp lives in RAM and the agent CLI's task outputs fill it (13 GB in one lead), exhausting host memory
> 
> 
> # Why
> 
> On 2026-12-13 host memory ran out (about 1 GB of 30 GB available, swap full, Shmem 19.9 GB) while two lead heads ran the speed plans 261213-0816-fast-lane-and-unblocking and 261213-0816-land-and-run-fail-early-visible. Each confined head runs under bwrap with a private --tmpfs /tmp; the agent CLI's own tool-output directory (/tmp/claude-1000) inside it is never cleaned and reached 13 GB in one sandbox and 2.6 GB in the other (du on /proc/<pid>/root/tmp). Workers then timed out in cold cargo compiles, land and resource-check gates hit ETIMEDOUT, and one lead's request socket died. Sleeping both leads freed about 15 GB at once. Friction class confined-tmpfs-fills-ram. Changing what the sandbox mounts is a trust-boundary change and needs the owner's choice.
> 
> # Done when
> 
> A confined head's /tmp (or at least the agent CLI's temp directory) no longer grows host RAM without bound: it is bound to disk under the assignment directory or size-capped, and the agent CLI's finished task outputs are cleaned on rotation; a lead running for 8 hours keeps its sandbox /tmp under a stated cap, measured with du on /proc/<pid>/root/tmp.
> 
> # Notes
> 
> Source: plans/reports/audit-261213-0036-coding-domain-speed-audit.md (follow-up found while running plan 261213-0816-stop-self-congestion). Candidate home: a new phase of 261213-0816-stop-self-congestion once the owner chooses.

**Open point**

> One scope decision: now that /tmp is on disk and no longer consumes RAM, should the row still deliver (a) cleanup of the agent CLI's finished task outputs on rotation and (b) a stated size cap for an 8-hour lead, or be closed or narrowed to what landed? The row asks for 'a stated cap' but states no value, and does not say what 'rotation' means. If (a) and (b) stay, shaping must fix the cap, the rotation event, and what happens when the cap is exceeded. Not checked: whether the agent CLI has its own retention or size setting for task outputs (web search was not permitted); it affects the design of (a), not this scope question. Also note that the measured 6 GB in one lead was a cargo target in the scratchpad, not task outputs, so cleaning task outputs alone would not have bounded that case.

Source: p-7svdtjfsij
