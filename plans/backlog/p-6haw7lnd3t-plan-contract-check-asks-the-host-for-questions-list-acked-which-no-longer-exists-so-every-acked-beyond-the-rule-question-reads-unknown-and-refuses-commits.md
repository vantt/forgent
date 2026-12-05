---
id: p-6haw7lnd3t
title: plan-contract-check asks the host for questions list --acked, which no longer exists, so every acked beyond-the-rule question reads unknown and refuses commits
status: done
priority: P1
area: work-state
created: 2026-12-04
createdBy: lead:fgos-rqxe@fg-server2
---

# Why

The title and this section describe the state on 2026-12-04. The `--acked` half of the title was fixed at 91bd1b2948; what remained, and what plan 261204-2320 fixed, is the reply limit (see the first Notes line below).

scripts/plan-contract-check.mjs QUESTIONS.read calls `questions list --acked --json`; the host answers 'unknown flag --acked (valid: --all, --answered, --dir, --json)'. The non-required read swallows the error, so acked questions vanish from the map. On 2026-12-04 q-bazhsottln was acked and plan 261204-1134-tiers-0-8-late-rows started failing the pre-commit plan contract check; tier-9 lanes running `fgos run --sync main` had their sync merge commit refused (4 of 4 units, unit-run-1796367548731-6e5599c5 and siblings).

# Done when

The check reads acked questions through a read the host accepts and that fits a head's reply limit, a failure of that read is reported rather than swallowed, and node scripts/plan-contract-check.mjs --plan plans/261204-1134-tiers-0-8-late-rows passes while q-bazhsottln is acked; its owning test covers an acked question.

# Notes

Found by the tier-9 lead (plans/261204-0915-tier-9-surface). Workaround used: run without --sync so the commit touches no other plan.

2026-12-05: the Why above was stale. The `--acked` flag half was fixed at 91bd1b2948 ("read acked questions through one --all listing"), so no acked question reads unknown any more. What remained at plan 261204-2320 was the reply limit: `--all` returns about 171 KB, over the 60000-byte reply cap a confined head gets from the host, so the check fetched a listing the head cannot carry. `QUESTIONS.read()` now runs `fgos questions list --answered --json` (about 5.6 KB) and reads any cited question the answered map lacks through `QUESTIONS.show(id)` (`fgos questions show <id> --json`, taking `state`); `QUESTIONS.stateOf` is the single door the Beyond-the-rule check uses, both reads are cached per process including failures, and a failed `show` is reported as `cannot read the question store: cannot read owner question <id> ...` and is never read as unanswered or answered (b88dc5f0f8). The owning test `test/scripts/plan-contract-check.test.mjs` covers an acked question absent from `--answered` passing through `show` and an open one refused; the lead's live check passed the check on a copy of plan 261204-1134 set to `ready` while `q-bazhsottln` was `acked`.
