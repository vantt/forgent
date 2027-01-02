---
id: p-6uykgsw5m3
title: A live lead of a done plan whose activity reads unknown is never stopped by the wake close step, yet it still counts against maxLeads
status: proposed
area: supervision
workType: bug
created: 2026-12-28
createdBy: supervisor:fgos-4ej4@fg-server2
---

# Why

On 2026-12-28 at 07:32 on fg-server2 four leads whose plans were done in the record were still live, the oldest since 2026-12-26: 261226-1233, 261226-1418, 261226-1419 and 261226-1646. `fgos session read` showed an empty prompt and activity `unknown` for each. `close_finished` in packages/supervision/rust/src/wake.rs stops only an Idle head, or an Unknown one whose socket is confirmed dead, so they stay. `lead_load` in packages/supervision/rust/src/supervisor.rs counts each live lead no running plan accounts for, and maxLeads is 1 here, so finished leads can hold back every ready plan. Plans 261226-1648 and 261226-1819 were ready since 2026-12-26 and not started; that this was their hold is likely but was not confirmed, because `fgos supervisor plans` answers reply-too-large.

# Done when

A live lead of a done plan that has ended its turn is stopped by the wake close step without a supervisor doing it by hand, and a lead with work in progress is still never stopped. A test at the owner of the close step covers a finished lead whose activity is first read as unknown.

# Notes

Workaround used: the supervisor read each screen, checked plan and phase were done, then ran `fgos session stop lead --name <headName> --reason "plan done"` one at a time; the slot view then showed 0 held heads. Not checked: why the activity of these panes reads unknown.
