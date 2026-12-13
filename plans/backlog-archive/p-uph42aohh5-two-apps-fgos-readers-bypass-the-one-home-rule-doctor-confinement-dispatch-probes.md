---
id: p-uph42aohh5
title: Two apps/fgos readers bypass the one home rule (doctor confinement, dispatch probes)
status: done
priority: P3
area: config
created: 2026-12-02
createdBy: lead:fgos-qt77@fg-server2
---

# Why

Plan 261202-1059 phase 3 made fgos_holder_lock::state_root the one home rule (OsString, blank is unset, HOME then USERPROFILE). apps/fgos/src/wiring/doctor/confinement.rs:929 still reads std::env::var(HOME_VAR) and apps/fgos/src/wiring/dispatch_subs/probes.rs:144 reads HOME only; on Windows under Git Bash they disagree with global_dir.

# Done when

No home lookup in apps/fgos/src reads HOME or USERPROFILE itself; both callers use state_root::home_dir or config machine::home_dir.

# Notes

Found by the review of 261202-1059 phase 3, outside its footprint.

2026-12-04, plan 261203-1922: every apps/fgos home lookup uses fgos_config::machine::home_dir (21e9fe7ef5).
