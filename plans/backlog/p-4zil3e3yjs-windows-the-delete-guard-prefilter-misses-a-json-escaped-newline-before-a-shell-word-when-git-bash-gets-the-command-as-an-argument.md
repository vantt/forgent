---
id: p-4zil3e3yjs
title: "Windows: the delete guard prefilter misses a JSON-escaped newline before a shell word when Git Bash gets the command as an argument"
status: proposed
priority: P2
area: distribution
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

A Windows run (scratch run 50653281025) showed that Git Bash 5.3 started from Node halves a run of backslashes in a `-c` argument, so the generated glob `*\\[bfnrt]sh*` reads `*\[bfnrt]sh*` and the payload `ls\nsh` (a shell word after a JSON-escaped newline) is not matched: the delete guard shim is not started for it. The same payload matches on Linux. Variants that survive the halving were measured: `*[\\][bfnrt]sh*` (a bracket class for the backslash) and `*[!A-Za-z0-9][bfnrt]sh*` match on both.

# Done when

The prefilter data renders a glob that matches the escaped-newline vector under the Windows Git Bash argument handling; the contract, its goldens and the rendered hook rows are regenerated together, and the named gap argv-backslash is deleted from test/cli/helpers/windows-gaps.mjs.

# Notes

Generator: packages/distribution/rust/src/agent_hooks.rs globs(); data: packages/distribution/contracts/delete-guard-prefilter.v1.json (caseGlobs, trapCaseGlobs), goldens packages/distribution/rust/tests/goldens/agent-hooks-vectors.json (80 lines), agent-hooks.v1.json (3), the project's own .claude/settings.json. Changing the text makes every installed hook row drift once until doctor --fix; needs an owner call on that. Test: test/setup/agent-hooks.test.mjs (the three delete guard cases skip only the vector ls then newline then sh on Windows).
