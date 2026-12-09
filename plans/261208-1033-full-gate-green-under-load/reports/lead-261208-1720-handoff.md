# Lead handoff, 2026-12-08 17:20 (head:lead-forgent-261208-1033-full-g-42050)

Local, untracked. Replaces lead-261208-1510-handoff.md for the "next" list.

## Done this wake
- q-f6t2isjmw3 (A) written back: criterion 9 rewritten, criterion 14 added (phase 5), footprint widened with
  domains/coding/AGENTS.md; landed eb4e9d4176; acked.
- Phase 8 landed f5614a9bdd (rendered copies widened under criterion 9); set done at 55ca8ed866.

## Paused (supervisor mail 6afcaf27, owner order: no cargo, gate or new unit until 1709 w1 lands); park event 6e68a46d
1. Phase 5: ticket c-6656-1796722607902 (dispatch_subs test isolation) was still running at 17:20; read it first.
   Then one unit for criterion 14 (phase-05 step 4), then land p05 (tip d1115aa3f5 + the units).
2. Phase 4: rerun the continuation prompt of c-1552-1796719605932 (argv[1] of its ticket JSON) in -p04; the
   uncommitted edits are still there (411 lines).
3. Phase 6: wait for the host umask 002/022 runs (event 6938d240, lead:SUPERVISOR); the gc-in-own-PID-namespace
   half is named debt (proof in -p06 reports/phase-06-fgctl.md). Do not rerun c-1846 in a confined seat.
4. Phase 3: still parked under q-5gejrw2neo (host loops by lead:SUPERVISOR).
5. Phase 10: supervisor widened it with .fgos/config.yaml (mail 7064ce44): carry `fgos config check` fix
   (config-doc-drift at land.gates line 326, fix refresh-docs). Do not use --sync main on units until main is green
   on config check (a merge staging config.yaml is refused at commit).
- Disk/load: check `df -h /` before each build; one build-heavy unit at a time.
