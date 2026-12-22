---
id: p-st7nyijuwp
title: "Live check of the one pulse unit on an activated release: unit enabled, three old units gone, pulse lag measured"
status: done
statusC: done
area: scheduler
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261221-1511 phase 12 proved the pulse unit render, the retirement of the three old units (unit test with an injected scheduler call) and the lag on a scratch project, but a scratch run cannot enable a unit: the scratch is deliberately cut off from the real user service manager. What only an activated release on a real machine shows is that `fgos doctor --fix` enables fgos-scheduler-<hash>, that systemctl/launchctl accept it, that the three old units are removed and that the unit keeps a head a job started alive after the pulse ends (KillMode=process).

# Done when

After the release carrying plan 261221-1511 is activated on a machine that runs the pulse: `fgos doctor` shows scheduler-timer green and no mailbox-sync, account-probe or watcher unit of the project remains; `fgos scheduler jobs` shows runs recorded at about 60 s; the measured detection-to-action lag on that machine is written next to the scratch figures in the plan's reports/integration.md or in the follow-up.

# Notes

Live-proof follow-up of plan 261221-1511 phase 12, carried as one row (ready-plan-runs-unattended: a live-proof criterion is never dropped). Owner: the supervisor machine owner; run on a machine where the watcher is meant to be on (not the dev machine, watcher stays off there by owner decision 2026-12-21).
