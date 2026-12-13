---
id: p-2pbdhviq6w
title: "A head ticket whose runner process died stays `running` forever, so a lead waiting on it never wakes (run-supervisor, priority P2; source: supervisor wake, 2026-11-29)"
status: done
priority: P2
area: run-supervisor
created: 2026-11-29
---

# Why

Ticket `c-6700-1795943635363` (`release check` for plan 261129-0800-confined-heads-locks, started 2026-11-29 09:13Z) still read `state: running` at 10:00Z, while its recorded runner (host fg-server2, pid 3101265, same pid namespace and boot) no longer existed. Its lead sat idle 41 minutes waiting for a settlement that could never come, and could not be nudged because `session type` refused `no-cli-profile` (p-rruuyqwz3o). The supervisor had to stop and restart the lead.

# Done when

Reading a ticket (`fgos request result`, and any `--wait`) whose recorded runner identity (boot id, pid, start time) is no longer alive settles it as a distinct failed state instead of `running`, so a waiter wakes; proven by one test at the run-supervisor head-request layer with a ticket whose runner pid is dead.

# Notes

Record: `.fgos/runtime/head-tickets/lead-forgent-261129-0800-confined-hea/c-6700-1795943635363.json`. Wake report `plans/reports/supervisor-261129-1703-wake-drain.md`.

Full release gate green at a85112d263 (release check c-93082-1796319197385). Landed in cf0818ae22: `request result` settles a running ticket of any verb whose runner is dead, re-reading after the verdict; proof `tests/head_request.rs`.
