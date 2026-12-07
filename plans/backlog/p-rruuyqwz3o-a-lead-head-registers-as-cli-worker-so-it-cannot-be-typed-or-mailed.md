---
id: p-rruuyqwz3o
title: "A lead head started by session start registers with cli worker, so the supervisor can neither type into it (no-cli-profile) nor mail it (unknown-name) (session-host, priority high; source: supervisor wake, 2026-11-29)"
status: proposed
priority: P1
area: session-host
created: 2026-11-29
---

# Why

On 2026-11-29, the probe lead head:lead-forgent-261129-0800-confined-hea (worker-6eu4) and the real lead head:lead-forgent-261129-0800-confin-c6b5f (worker-ukbj) both resolve with cli worker. As a result, fgos session type answers no-cli-profile and fgos mailbox send --to <role or handle> answers unknown-name. A secretary head started the same way (claude-6wbw) resolves with cli claude, and both verbs work on it. The supervisor therefore has no way to steer or wake an idle lead short of stopping and restarting it. The skill's idle-lead rule (session type) and the head-mail rule both fail for every lead. Evidence: plans/261129-0800-confined-heads-locks/reports/live-check-supervisor-evidence.md.

# Done when

A lead head started by fgos session start lead resolves with the CLI it actually runs. fgos session type and fgos mailbox send reach it as they reach a secretary head. A test starts a lead head and types into it and mails it.

# Notes

Related: fgos session start lead --name accepts only a prefix of a plan directory that is not done, so a probe head for a live check cannot have a free name.

Plan 261205-1653 (2026-12-07): supervisor live check 2026-12-07: fgos mailbox send reached a lead head (earlier unknown-name); fgos session type was refused target-not-stuck (a stuck-session guard, not no-cli-profile). The row's test is not shown yet.
