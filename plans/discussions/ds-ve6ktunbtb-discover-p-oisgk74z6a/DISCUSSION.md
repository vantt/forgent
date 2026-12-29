---
id: ds-ve6ktunbtb
title: "Discovery: Measure the real effect of the Agent Context Engine and the start-context composer after they are released: real tokens per start, rules refused at write, and how often heads ask the owner for missing context (tests, priority P1; source: owner via Miu, 2026-11-27 23:3x)"
status: settled
source:
  - p-oisgk74z6a
created: 2026-12-25
case: wf-run-1798160654943-324ae367
---

# Discovery: Measure the real effect of the Agent Context Engine and the start-context composer after they are released: real tokens per start, rules refused at write, and how often heads ask the owner for missing context (tests, priority P1; source: owner via Miu, 2026-11-27 23:3x)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both source plans are done and their changes shipped in v0.2.0-rc.13 (dated 2026-11-28), so the item's note that they sit under [Unreleased] is stale and it is no longer waiting on that release. Real first-turn token counts per head persona and for workers already have a read door and a 2026-12-22 baseline, so no live head needs to be started for that number. One limit is known before the work starts: no recording of rule-write refusals was found, so that one-week count is likely to be reported as not measured, or recovered only partially from transcripts, which the item allows.

## 4. Quyết định đã chốt

**D1**

> Deliverable is one report in plans/reports/ (name from fgos convention, slug containing context-engine-effect); no code change.

**D2**

> Token number: use metrics definition startup-tokens.v1 with an explicit --since, plus fgos internal start-context compose on the activated release. Compare composed bytes/4 with the estimate table; report first-turn totals separately, because they include what the agent CLI adds.

**D3**

> Count live first-turn records as the item's live starts; mark rows matched by 'nearest' as approximate. Worker records carry no composed bytes, so compare workers by prompt and AGENTS.md size.

**D4**

> Question and help-request windows are one week each side of the rc.13 date (about 2026-11-21 to 11-28, and 11-28 to 12-05); confirm the actual activation instant first. Whether a text names missing context is judged by reading it, and the report states the criterion used.

**D5**

> Where rule-write refusals or refusals later judged wrong have no record, report them as not measured rather than as zero; adding a recorder is outside this item.

## Hand-off

**Outcome (the item as written)**

> Measure the real effect of the Agent Context Engine and the start-context composer after they are released: real tokens per start, rules refused at write, and how often heads ask the owner for missing context (tests, priority P1; source: owner via Miu, 2026-11-27 23:3x)
> 
> 
> # Why
> 
> Plans `261125-1631-agent-context-engine` and `261122-1946-agent-start-context` are `done` and their CHANGELOG lines sit under `[Unreleased]`. The only measurement so far is `plans/261122-1946-agent-start-context/reports/start-token-table.md`: an estimate (bytes / 4) made on fg-server before release, with no live head started. The Agent Context Engine has no result measure at all. Without a before and after, nobody can say whether either one helps.
> 
> # Done when
> 
> - A before value is recorded from the existing table: AGENTS.md 61,705 bytes before, 48,855 after; head opening about 14 to 15 KB.
> - After the release runs, the same compose door is run on the activated release and real token counts are taken from live starts of one head of each persona and one worker, and compared with the table.
> - For the Agent Context Engine: the count of rule writes refused by kind (duplicate id, conflict, near-duplicate above 0.93), and the count of refusals later judged wrong, over one week.
> - For both: the number of owner questions and help requests that name missing context, one week before and one week after the release.
> - One short report in `plans/reports/` with the four numbers and a verdict per component (keep, tune, revert), listing what could not be measured.
> 
> # Notes
> 
> Depends on the release that carries both plans (release recipe, `fgos release run`) and on plan `261127-1224-release-checks-clean-tip` finishing first. Needs one worker; no code change expected.

**Verify command**

> grep -qi 'could not be measured' plans/reports/*context-engine-effect*.md && grep -qi 'verdict' plans/reports/*context-engine-effect*.md

**Evidence**

> plans/261125-1631-agent-context-engine/plan.md - status: done
> plans/261122-1946-agent-start-context/plan.md - status: done
> plans/261127-1224-release-checks-clean-tip/plan.md - status: done
> CHANGELOG.md:636 - section v0.2.0-rc.13 dated 2026-11-28
> CHANGELOG.md:645 - rules are checked at write time, inside the rc.13 section
> CHANGELOG.md:102 - fgos metrics query reports first-turn input tokens per persona (startup-tokens.v1)
> plans/261221-1732-startup-tokens-first-turn-metric/reports/baseline-startup-tokens.md:14 - table covers lead, planner, secretary, shaper, supervisor and worker
> plans/261122-1946-agent-start-context/reports/start-token-table.md:8 - before and after are bytes/4 estimates with no live head started
> packages/agent-context-engine/rust/src/check.rs:249 - near-duplicate refusal is returned to the caller; a search of packages/agent-context-engine/rust/src for metrics, friction and event-store recording found none
> packages/questions/rust/observe-kinds.json:26 - fgos.question.asked is a recorded kind with asker persona

Source: p-oisgk74z6a

discussion: settled
