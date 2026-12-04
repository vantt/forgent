---
id: p-i3ljk3empb
title: "`fgctl upgrade` leaves the machine fgctl stale when run from another fgctl binary (packaging-distribution, priority medium)"
status: done
priority: P2
area: packaging-distribution
created: 2026-11-19
---

# Why

On 2026-11-19 lead:OPC ran `fgctl upgrade` with a cargo-built fgctl; `refresh_fgctl` compares the RUNNING binary (current_exe) to the release and reported 'up to date', so ~/.local/bin/fgctl stayed at release 4685ac59 (before the WAL intent change). That fgctl then refused later upgrades with `git-wal-unreadable` (it cannot read blob-form intents) and would have blocked a rollback. Fixed by hand from release ae71ed18 (prev kept as fgctl.prev).

# Done when

`refresh_fgctl` judges and refreshes the machine fgctl path (the installed shim location), not current_exe; a test runs upgrade from a different fgctl binary and asserts the machine fgctl matches the release.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 3, landed at b1f2a1e4ee (2026-12-04). `machine_fgctl_path` (`fgctl_refresh.rs`) resolves the installed fgctl — `FGCTL_INSTALL_DIR`, else `%LOCALAPPDATA%\fgos\bin` on Windows or `~/.local/bin` — and `fgctl upgrade` refreshes that file, falling back to `current_exe` only where no fgctl is installed there; `the_machine_fgctl_is_the_installed_file_and_the_running_binary_only_when_none_is_installed` owns the resolution. The upgrade-from-another-binary proof runs in `test/rust-host/fgctl-upgrade.test.mjs`.
