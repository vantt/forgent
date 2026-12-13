---
id: p-aotskcx4ys
title: Quota quarantine ignores the provider's reset time, and decide keeps answering a quota-exhausted executor
status: done
priority: P1
area: runner
created: 2026-12-03
createdBy: supervisor:fgos-x7p4@fg-server2
---

# Why

On 2026-12-03 Gemini returned RESOURCE_EXHAUSTED 429 with a reset about 123 hours away. The capacity selection quarantined accounts tetnu (gemini) and mucdong (gemini-lite) only until 04:06 (resetKnown false), and `fgos dispatch decide --for code:implement` still answered gemini. Each tier-2 worker unit (unit-run-1796267152648-74e895ad and others) spent about 13 minutes failing over gemini, gemini-lite, then deepseek (non-zero exit) before failing, so the lead had to rerun with --provider claude by hand.

# Done when

A provider quota stop that names a reset time quarantines the account until that time, and decide or bind stops answering an executor whose every account is quarantined, proven by a fixture that replays a RESOURCE_EXHAUSTED stop with a multi-day reset.

# Notes

Evidence: .fgos/assignments/unit-run-1796267152648-74e895ad/producer/{1,1-fb1,1-fb2}/runs/01/provider-capacity-selection.json and result.json; supervision help event 80daeb5cad55fdbf. Related done rows: p-njgws5wsex (head seat ranking skips quarantined accounts), p-2gucjbaqev (live fallback pool explain).

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 2148440a8e: a quota stop naming a reset quarantines until that reset, capped at 7 days, one reset grammar (agent-protocol reset_window_ms, real Gemini 'Resets in 123h15m37s.' text); live decide, the seat-binding plan op and purpose-seat pass the lease overlay so a fully quarantined executor is skipped. Live effect waits for a release carrying 2148440a8e.
