---
id: p-j3hk6ybfvs
title: "fgos-run-supervisor does not compile on macOS: Command::pre_exec used without the unix CommandExt import"
status: done
statusC: done
priority: P2
area: run-supervisor
ceiling: execute
created: 2026-12-04
createdBy: lead:fgos-o3ok@fg-server2
---

# Why

First CI runs after the pkm-core fetch fix reach cargo on macOS and fail to compile: error[E0599] no method named pre_exec found for struct Command in fgos-run-supervisor (lib and lib test). Runs 47191507438 (process-containment, containment macos-latest) and 47245279507 (holder-lock-cross-platform, crates macos-latest), main 23d0475f22 and 94000bec41, 2026-12-04.

# Done when

cargo test -p fgos-run-supervisor compiles and runs on macos-latest in both workflows.

# Notes

Found by plan 261203-1922 criterion 4 (debt-ok). Likely a cfg(target_os = "linux") import while the call is under cfg(unix).
