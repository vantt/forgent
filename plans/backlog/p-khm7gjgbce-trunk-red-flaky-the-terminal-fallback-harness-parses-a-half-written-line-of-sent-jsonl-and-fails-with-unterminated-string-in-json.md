---
id: p-khm7gjgbce
title: "Trunk red, flaky: the terminal-fallback harness parses a half-written line of sent.jsonl and fails with Unterminated string in JSON"
status: proposed
area: runner
workType: bug
created: 2026-12-28
createdBy: agent:claude-onxd@fg-server2
---

# Why

CI run 52205909243 on main 5095216e7a, test shard (3/5): test/run-supervisor/terminal-fallback.test.mjs:109 fails with SyntaxError: Unterminated string in JSON at position 178, thrown at test/run-supervisor/support/terminal-harness.mjs:242 (sent() parses every line while the fake herdr may still be appending the last one). The same shard was green on run 52135865893.

# Done when

sent() cannot see a partly written line, and the terminal-fallback tests pass repeatedly.

# Notes

Test harness only; no product defect seen.
