---
id: p-h4iivn52op
title: "A pi seat that gets HTTP 402 (OpenRouter out of credits) exits 0 with no report, so the fallback walk stops there instead of trying the next executor (runner, priority P1; source: supervisor wake, 2026-11-28)"
status: done
priority: P1
area: run-result
created: 2026-11-28
---

# Why

The keeper's independent periodic review failed 4 of its last 5 runs (unit runs `unit-run-1795838217177-5a3cc4ac`, `-1795842474900-651c1382`, `-1795846794744-c4a7e7bc`, `-1795850877452-c10431d2`). Each time gemini was skipped (`provider-limit` or `lease-conflict`) and the walk fell back to `deepseek` through pi on the `openrouter` account. Every deepseek attempt's `stdout.log` ends in OpenRouter `402` errors ("requires more credits, or fewer max_tokens. You requested up to 908527 tokens, but can only afford 40000"), then `agent_settled`, exit 0. The runner settles it as `execution-failure` / `infra-no-report` with zero usage, so the walk ends there and never reaches claude, which passed the one run where it was picked (`unit-run-1795844344549-2f5e8604`).

Two defects show together: a 402 credit refusal is not read as a provider limit that moves the walk on (and quarantines the account), and the pi seat asks for `max_tokens` near the full context window, which turns a low balance into a refusal of every request.

# Done when

The pi seat's `max_tokens` request is bounded by the seat's output budget, not the model's context size: either through a pi launch flag that `transport/provider_adapter.rs` passes, or, while pi has none, through a documented `models.json` setting per account.

# Notes

Topping up the OpenRouter balance is the owner's call and does not fix the walk. Check p-3jtwwzchjl (pi stream events counted as output) first: same seat path, different cause.

Narrowed 2026-12-02 by the supervisor on the closing report of plan 261201-1536-provider-stop-moves-the-walk-on: the first defect (a 402 ends the walk) is fixed and proven there. Only the `max_tokens` bound remains (that plan's criterion 5, named debt). pi v1.3.0 has no launch flag for it; the bound lives in the account's own `models.json`, which is the owner's file. The backlog door refused a separate row as a near-duplicate of this one.

Done 2026-12-08 (plan 261208-1153-p1-stability-and-ci-group2, phase 2): pi 1.4.0 still has no launch flag or env var for the bound; `models.json` `modelOverrides.<model id>.maxTokens` was measured to change the request from `max_completion_tokens` 943717 to 4096. The setting, the snippet for the deepseek pool and the owner-file boundary are in `docs/platform/agent-confinement/spec.md` section 13.1 point 5; facts in `plans/261208-1153-p1-stability-and-ci-group2/reports/pi-facts.md`.
