---
id: p-inxtc5dmzf
title: A discovered-work block's risk value outside the domain's own vocabulary silently drops the entire…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The fgos-discovered fenced-block schema every worker prompt template teaches (src/runner/prompt-templates/*.txt: '{"title": ..., "kind": "<optional>", "risk": "<optional>", "description": "<optional>"}') gives the worker zero guidance on what values 'risk' may actually take -- no enum, no example. A worker following ordinary English (e.g. "medium") produces a value outside the coding domain's own real vocabulary (light/standard/heavy, src/state/workflow-stage-graphs.mjs classification.risk). Confirmed live on tsk-5dnt (2026-08-20): the agy/gemini worker's own real discovered-work report used risk:"medium". In the real automated runner (src/runner/loop.mjs captureDiscoveredWork, ~line 690-747), the block's raw risk value is passed straight into addWork with no validation or coercion (risk: block.risk ?? derived.risk, ~line 722) -- addWork's own validateWorkShape then throws ('work.risk must be one of ["light","standard","heavy"] for domain "coding"'), which the outer try/catch silently swallows as 'discovery-report create skipped', per its own doc comment ('FAIL-SAFE by construction... a bad block is logged and skipped, never altering the dispatch outcome'). Net effect: a legitimate, real discovered-work item the worker correctly identified and reported is silently thrown away with only a log line -- no error surfaced to the driving session, no retry, no fallback value. Reproduced the same failure manually: 'fgos add --risk medium ...' -> exit 4, same validation error. Suggested fix (either or both): (a) update every fgos-discovered schema description across the prompt templates to name the real domain-specific enum (or, simpler, drop risk from the block schema entirely and let derived.risk/classify() always decide it, since the worker has no way to know a domain's own controlled vocabulary in advance); (b) make captureDiscoveredWork defensively coerce/clamp an out-of-vocabulary block.risk to derived.risk instead of passing it straight through and losing the whole item on any mismatch -- the same fail-safe spirit the surrounding code already claims, but the actual write path doesn't yet deliver it for this one field.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ck
old status: blocked
kind: bug
deps: none
refs: none
