---
id: p-6haw7lnd3t
title: plan-contract-check asks the host for questions list --acked, which no longer exists, so every acked beyond-the-rule question reads unknown and refuses commits
status: proposed
priority: P1
area: work-state
created: 2026-12-04
createdBy: lead:fgos-rqxe@fg-server2
---

# Why

scripts/plan-contract-check.mjs QUESTIONS.read calls `questions list --acked --json`; the host answers 'unknown flag --acked (valid: --all, --answered, --dir, --json)'. The non-required read swallows the error, so acked questions vanish from the map. On 2026-12-04 q-bazhsottln was acked and plan 261204-1134-tiers-0-8-late-rows started failing the pre-commit plan contract check; tier-9 lanes running `fgos run --sync main` had their sync merge commit refused (4 of 4 units, unit-run-1796367548731-6e5599c5 and siblings).

# Done when

The check reads acked questions through a flag the host accepts (e.g. --all filtered by state), a failure of that read is reported rather than swallowed, and node scripts/plan-contract-check.mjs --plan plans/261204-1134-tiers-0-8-late-rows passes while q-bazhsottln is acked; its owning test covers an acked question.

# Notes

Found by the tier-9 lead (plans/261204-0915-tier-9-surface). Workaround used: run without --sync so the commit touches no other plan.
