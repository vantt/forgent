---
id: p-7r4yxkqx3e
title: Idle leads on Claude CLI 2.1.340 cannot be woken by session type or mailbox
status: done
statusC: done
priority: P1
area: session-host
source:
  - discussion:ds-2zp4wajcnj
parent: p-fs3fn3enlo
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-10
createdBy: supervisor:fgos-udwl@fg-server2
---

# Why

On 2026-12-10, session type refused with untested-cli-version and mailbox --wake answered local-next-tool-call (version-not-tested) for two idle leads. The supervisor had to stop and restart each lead, which loses the lead context.

# Done when

session type and mailbox --wake deliver to an idle lead running the installed Claude CLI version, or the tested-version list follows the installed CLI automatically.

# Notes

Evidence: plans/reports/supervisor-261210-0728-wake-drain.md
