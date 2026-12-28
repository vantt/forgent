---
id: p-mkne6kdoh2
title: "Windows CI is red again since the last green trunk run: store tests cannot borrow git, seal/sync tests fail, asset job exceeds 45 minutes"
status: proposed
area: store
workType: bug
created: 2026-12-27
createdBy: agent:claude-onxd@fg-server2
---

# Why

release.yml runs the whole CI before it publishes, so a GitHub release is blocked. Windows was fully green on 940419752a (run 51940916495, 2026-12-26) and about 300 commits later is red. Seen on run 52114318191 of branch fix/lead-watch-findings, with Linux fully green: (1) cargo test: many fgos-store-git and fgos-store-open tests fail with 'borrow-spawn-failed: job-keeper did not acknowledge that it opened the job', and fgos-store-sqlite eight_writers fails; (2) Node: status/sync/seal/JSONL export tests and the activation conversion test fail; (3) the windows assets job is cancelled at its 45 minute limit inside the external consumer proofs (about 15 minutes each). A compile error (missing windows_private_dir module) had hidden all of these; it is fixed on that branch.

# Done when

A CI run of main has every windows job green.

# Notes

Likely owned by the store work. Related: p-n42gaj6lc2 (a borrowed git child on Windows).
