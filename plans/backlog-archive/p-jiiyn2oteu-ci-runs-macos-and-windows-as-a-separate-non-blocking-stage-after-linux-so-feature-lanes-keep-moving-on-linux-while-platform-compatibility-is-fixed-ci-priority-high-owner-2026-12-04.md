---
id: p-jiiyn2oteu
title: CI runs macOS and Windows as a separate, non-blocking stage after Linux so feature lanes keep moving on Linux while platform compatibility is fixed (CI, priority high; owner 2026-12-04)
status: done
priority: P1
area: unplaced
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

The owner wants fgOS to support macOS and Windows as well as Linux (spec 23.2, p-ychq22hffn; Windows p-ffz65fjo6u). The project is public, so hosted runners are free of limits, but there is no local machine for those systems and the runs may be slow. If the macOS and Windows legs gate every land, feature lanes wait on compatibility work that has not been done yet.

# Done when

The CI workflow runs the macOS and Windows legs as their own stage that starts after the Linux stage passes, caches Rust builds so the legs stay short, and reports pass or fail without blocking the land door or Linux feature lanes until the owner promotes a leg to required; each leg's known failures are listed as backlog rows, and a leg is promoted to required once it is green on main for an agreed run count.

# Notes

Owner answer on p-ychq22hffn, 2026-12-04. Related: p-ffz65fjo6u (Windows runtime support), p-s7lnni5443 (CI Rust cache, done), p-3tokhhkr3t and p-23svpbx35t (pkm-core fetch on every OS). The rule for promoting a leg to required is an owner pick, to be asked when the first leg is green.

2026-12-05, plan 261204-2320: the legs landed at be14cec3c3. `.github/workflows/ci.yml` gained `cross-os-macos` and `cross-os-windows`, each with `needs: [test, rust-workspace]`, `continue-on-error: true`, `timeout-minutes: 60` and `if: ${{ !cancelled() }}`, mirroring the Linux steps with the same pinned `Swatinem/rust-cache` SHA. Branch protection for main answers 404 "Branch not protected", so no check is required and a leg cannot block a merge. First run https://github.com/vantt/forgent/actions/runs/47496882529: the order held (`rust-workspace` finished 08:10:29, `test` 08:25:38 UTC, both legs started 08:25:40), and both legs failed at `cargo test` on compile, after about two minutes; that run's overall result was decided by Linux jobs failing independently of this plan, so it shows the order but cannot by itself show a failing leg leaving the result alone. That half rests on the job-level `continue-on-error: true`, and the first main run whose Linux jobs pass settles it (row p-sr2f5prpnl holds the Linux redness).

The phase-8 failure rows asked of the secretary on 2026-12-05, one per distinct leg failure (criterion 8, `debt-ok`): both failures already have rows, so the debt is recorded there rather than needing new ones. macOS: `fgos-run-supervisor` does not compile — `head_request.rs:2268` calls `Command::pre_exec` while `use std::os::unix::process::CommandExt` is gated `#[cfg(target_os = "linux")]` at line 18 — row p-j3hk6ybfvs. Windows: `fgos-git` does not compile — Unix-only APIs with no cfg gate, `std::os::unix::fs::MetadataExt` in `wal.rs` `same_entry` and `libc::EACCES`/`libc::EROFS` in `driver.rs:1771` — rows p-255ethjzzt and p-uaodratg6d (the secretary opened p-uaodratg6d on 2026-12-05 as a duplicate of p-255ethjzzt). Both predate this plan.

Still open: a leg is promoted to required only when it is green on main for an agreed run count, which is the owner's pick.

2026-12-08, plan 261208-1153: the missing proof landed as `test/repo/ci-workflow-advisory-legs.test.mjs` (each `cross-os-*` job has `continue-on-error: true`, needs `test` and `rust-workspace`, and no job needs it); the spec records the legs and the `!cancelled()` start decision under RUL16 (Windows is a native release target: same assets, an installer and launchers that need no POSIX shell). The leg failures stay on p-j3hk6ybfvs, p-255ethjzzt and p-uaodratg6d; promotion to required stays the owner's pick.
