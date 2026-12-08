---
id: p-7ww4jlg745
title: "A read-only git inspect call under host load says which step waited and for how long, before any retry or longer deadline is added (git, priority P2)"
status: proposed
priority: P2
area: git
created: 2026-11-23
---

# Why

On 2026-11-23 on design-lap the release landing for main 57087d7bd failed twice with "the Git read of the source set
failed: Refused: git-timeout". The failing call is `scripts/build-rust-distribution.mjs` `listLegacyNodeSourceFiles`
-> `fgos internal source-payload` (`packages/distribution/rust/src/source_payload.rs`, `tracked_paths` then `status`
with untracked=all) -> the inspect calls in `packages/git/rust/src/inspect.rs`, each with a fixed 30 s deadline
that no setting changes. The load average was 10 to 23 while other sessions ran test suites. `fgos git status --json`
also timed out on the same host that afternoon.

The untracked walk alone does not explain it: at load 7.7, `git status --porcelain --untracked-files=all` in the main
checkout took 0.56 s for 883 entries (`.fgos/runtime` is ignored and not walked). So the 30 s goes somewhere else:
waiting on a lock, a spawn queue, a different inspect call, or the host's start-up. This has not been proven.

A first failed attempt also leaves a half-written staging directory, and the next attempt refuses to stage into it.

# Done when

- A `git-timeout` refusal names the step that ran out of time and how long each step took (lock wait, spawn, git
  run), so the cause can be read from one failure.
- With that diagnosis, the fix addresses the measured cause, not a blind retry or a longer deadline that would hide
  a lock wait. A test reproduces the slow step and shows the read either finishes or refuses by name.
- A failed release build leaves no staging directory the next attempt refuses, or the refusal names how to clear it.

# Notes

Workaround until then: the landing session retries the whole release landing once, after the load drops below 6,
using a fresh staging directory for each attempt.

Plan 261203-0800 tier-2 phase 11 (fa735620e1): git-timeout now names the step and per-step times (prepare, spawn, run); the deadline covers only the run step, so a git-timeout proves the time went into the Git child. The load-only timeout of 2026-11-23 was not reproduced; open until a measured cause is named and fixed.

# Progress

Plan 261208-1813-release-land-no-false-fail, phase 2 diagnosis (reports/git-timeout-cause.md, commit 8b7a435363 on branch release-land-no-false-fail): the source-set read did not reproduce a timeout at host load 30-110 (0.15-0.20 s warm, 2.6 s cold, 10 runs); a git-timeout already names its step. Only a cold-cache walk of the ignored-files status was ever slow. Row stays open until a timeout recurs with its step breakdown; the staging-cleanup half is proven (native-addon test retries into the emptied directory).
