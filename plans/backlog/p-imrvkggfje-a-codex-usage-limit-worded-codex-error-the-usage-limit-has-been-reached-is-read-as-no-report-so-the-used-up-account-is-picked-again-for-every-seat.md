---
id: p-imrvkggfje
title: "A Codex usage limit worded 'Codex error: The usage limit has been reached' is read as no-report, so the used-up account is picked again for every seat"
status: proposed
area: agent-protocol
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-calz@fg-server2
---

# Why

On 2026-12-23 between 08:46 and 08:51 (+07) on fg-server2 four red-team seats on executor openai (provider openai-codex) ended with exit 0 and no report: unit-run-1797989449287-789ae1cb, 1797990405545-9b7daaa7, 1797990416855-41a60e9c and 1797990406503-bdb2adc9. Each stdout log ends on stopReason error with errorMessage 'Codex error: The usage limit has been reached'. The runs were classified failure unknown/no-report, outcome infra-no-report, not a quota stop. The three later seats were given the same account after the first had failed at 08:46:44. Every seat was replaced by its fallback, so no unit was lost, but each one costs a wasted start and a session-no-result wake, and this goes on until the quota resets.

# Done when

A pi-family run whose last error message is 'Codex error: The usage limit has been reached' settles as a usage-limit stop, and the next seat does not pick that account while the quota stop holds. The existing direct vectors of agent-protocol carry this exact wording, and a sentence that only quotes it still does not match.

# Notes

Cause read in code, not yet tested by a fix: is_quota_limit in packages/agent-protocol/rust/src/direct/mod.rs strips only the label 'error' and then needs the line to start with 'usage limit has been reached'; the new wording has the label 'codex error' and the word 'the' before it. The message carries no 429 in the events read, so last_event_stop returns nothing. last_error_message itself does skip the trailing agent_settled event. Not checked: whether the terminal (pane) path shows the same wording.
