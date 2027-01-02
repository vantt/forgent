---
id: p-cqzv55d2w6
title: Two machines discover the same backlog row at the same time because a discovery start takes no claim on origin
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-7r65@fg-server
---

# Why

On 2026-12-24 the keepers of fg-server and fg-server2 each ran coding/discover for the same row four times: p-5tprbf4be4 (ds-ijsog53bhr and ds-3kdhsjis37), p-du5zzobkqm (ds-vtpwbarjpr and ds-jieg7xav5m), p-quvc4z22xy (ds-fhazhmbnfz landed, ds-kpnjumlhdp written on the other machine) and p-kwhf2xc2mi (ds-rcbdjylwzh landed while fg-server still ran wf-run-1798092446704-3b99dc77). Each time one worker run is wasted, a row can hold two discussions and so get two planners or two shapers, and for p-kwhf2xc2mi a round-cap event woke the supervisor although the row was already discovered.

# Done when

While one machine discovers a row, a discovery start of the same row on another machine is refused or held and names the holding machine before any worker runs; a row that already has an open or settled discussion on origin gets no second one; a test with two machines and one origin proves both.

# Notes

Found by the supervisor from the discussion directories, their case ids and the workflow runs on fg-server. Reuse the claim door the planner start already uses instead of a second mechanism. Related: p-pfp2bf5vtp (the same gap for a shaper start) and p-6l2wynngvu (which machine takes an item, the wide design).
