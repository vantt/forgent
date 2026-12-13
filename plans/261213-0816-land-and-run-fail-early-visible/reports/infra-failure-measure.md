# Phase 5 Measurement: Local Infrastructure Run Failures

Date: 2026-12-13
Plan: `plans/261213-0816-land-and-run-fail-early-visible` (phase 05, criterion 8)
Scope: Read-only audit of all local assignment records under `/home/vantt/projects/forgent/.fgos/assignments/` (`unit-summary.json`, `result.json`, `run.json`, `agent-binding.json`, `start-refused.json`, `stop-requested.json`, `gate-exit.json`, `receipt.json`, `closed.json`, `supervisor.log`, `stdout.log`, `stderr.log`).

## Summary Verdict

**Class (a) ("the worker died and the attempt waited on") accounts for 0 runs and 0.0 s (0.0 min) of local infrastructure time.**

In every local run where a `gate-exit.json` was published, `supervisor` published `receipt.json` **0.03 s to 0.23 s** after the worker/gate exited. The attempt wait loop (`supervise.rs` `watch_gate` and `supervise/terminal.rs` `Sup::tick`) already settles dead workers immediately because `gate` (`gate/unix.rs`) is the direct parent of `agent_pid`, wakes on `SIGCHLD`, reaps `agent_pid` via `reap_all`, clears the domain, writes `gate-exit.json`, and exits; `supervise` polls `gate` every `TICK` (50 ms). Additionally, under `bwrap-pidns`, `agent-binding.json` records the worker inside its child PID namespace (`pid: 2`, `pidNs: pid:[...]`) without an `anchor`, so `fgos_process::facts::judge_here` from the host-namespace supervisor returns `Verdict::Unknown` while `gate` is alive.

Per phase 05 step 3 ("If the measure shows the time is class (b) or (c) and not (a), the fix of step 2 still lands only when a test shows the loop waits past a dead worker today; otherwise record the finding and the class that holds the time in the report"), **step 2's 10 s polling addition in `supervise.rs` / `supervise/unix.rs` is not needed and does not land**. The new crash test in `packages/run-supervisor/rust/tests/supervise_crash.rs` (`a_worker_that_dies_without_a_report_ends_its_attempt_within_a_minute`) proves that both a killed worker (`SIGKILL`) and a silent `exit 0` worker with no claim/report already settle within 60 s (in ~1 s) and well before their deadlines.

## Note on Audit 1 Counts vs Current Disk State

Audit 1 (`plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-1-request-transport.md` §3a) reported `7 infra-exec-failed (135 min)` and `3 infra-no-report (40 min)` from `.fgos/assignments/*/unit-summary.json` across the machine at audit time. On disk in `/home/vantt/projects/forgent/.fgos/assignments/` today:
- `grep -l -E "infra-exec-failed|infra-no-report" .fgos/assignments/*/unit-summary.json` matches **11** `unit-summary.json` files (all `infra-exec-failed`: `65d6890c` from 2026-11-26, `ab62566a` and `c5a3b732` from 2026-12-11, 5 `lane-pool-full` runs from 2026-12-13, and 3 `soft-deadline` timeout runs from 2026-12-13 `04:31..05:25` UTC). `infra-no-report` appears 0 times in local `unit-summary.json` and `result.json` files (though `declare_report` records `"incompleteReason": "no-report"` when a settled run lacks a report).
- Scanning all `unit-run-*/**/runs/*/result.json` under `/home/vantt/projects/forgent/.fgos/assignments/` finds **26** attempt runs with `classification.outcome.category == "infra"` (19 `infra-exec-failed` from 2026-11-26..2026-12-13, plus 7 pre-v3 `nonzero-process-exit` / `provider-limit` from 2026-10-21..22). Note also `/home/vantt/projects/pkm/.fgos/assignments/unit-run-1794802723511-b27aca54` (2026-11-16, external repo `pkm`, `soft-deadline` at 919 s = 15.3 min, class (b)).
- Separately, 5 `unit-summary.json` files carry `infrastructure: true` with `commit-failed:hook-refused` / `commit-failed:git-error` (2026-11-27 x4, 2026-12-13 x1), which belong to phase 04, not phase 05.

## Class Totals (Forgent Local `infra` Attempts, n = 26)

| Class | Meaning | Count | Wall time (s) | Wall time (min) |
|---|---|---|---|---|
| **(a)** | Worker died and attempt wait loop kept waiting | **0** | **0.0** | **0.0** |
| **(b)** | Worker stayed alive and silent/streaming/waiting until ceiling (`idle`, `output-limit`, `soft-deadline`) | **5** | **10 297.1** | **171.6** |
| **(c) / ENOSPC** | Worker ran/ended and disk full (`ENOSPC`) prevented gate-exit / receipt / settle step | **2** | **5 796.4** | **96.6** |
| **Pre-start: `lane-pool-full`** | Waited 15 min in `lanes::take_for` for 1 of 4 seats; worker never started | **5** | **4 674.3** | **77.9** |
| **Pre-start: `no-envelope` / other** | Controller died before envelope (`adopt` closed), `ENOSPC` on lease, or capacity lease-conflict | **4** | **79 666.4** | **1 327.8** |
| **`gate-lost`** | Gate or supervisor disappeared mid-run (`supervisor` settled `abandoned` / `adopt` closed) | **4** | **7 545.4** | **125.8** |
| **Early end / cancel** | Terminal setup/foreground refusal, immediate `exit 1`, or external `cancel` (< 5 min) | **6** | **569.9** | **9.5** |
| **Total** | | **26** | **108 549.5** | **1 809.2** |

## Per-Run Measurement Table

All timestamps are UTC (`run.json` `startedAt`, `gate-exit.json` `exitedAt`, `receipt.json` `publishedAt`, `closed.json` `at` or `result.json` `settledAt`). `Δ(rec - exit)` is `receipt.publishedAt - gateExit.exitedAt`.

| Unit Run / Attempt | Date | Exec / Host | Reason (`receipt.outcome`) | `startedAt` | `gateExit.exitedAt` | `receipt.publishedAt` | `closed / settled` | Wall (s) | `Δ(rec - exit)` | Class & Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| `1792582826438-a8b80fe7/producer/1` | 10-21 | xai / - | `provider-limit` (`cancelled`) | `11:40:26.451` | `11:45:26.343` (`cancel`, 143) | `11:45:26.427` (`supervisor`) | `11:45:26.858` | 300.4 | 0.08 s | Early cancel (`stop-requested` `cancel`) |
| `1792584702284-04acd1bd/producer/1` | 10-21 | xai / - | `nonzero-process-exit` (`cancelled`) | `12:11:42.329` | `12:15:02.254` (`cancel`, 0) | `12:15:02.333` (`supervisor`) | `12:15:02.787` | 200.5 | 0.08 s | Early cancel (`stop-requested` `cancel`) |
| `1792588822710-867f76c7/panelist-3/1` | 10-21 | gemini / - | `nonzero-process-exit` (`exited`) | `13:20:23.152` | `13:20:24.152` (`agent`, 1) | `13:20:24.191` (`supervisor`) | `13:20:24.661` | 1.5 | 0.04 s | Early exit (`agent` exited 1 immediately) |
| `1792641651323-104e13d5/producer/1` | 10-22 | gemini / - | `nonzero-process-exit` (`cancelled`) | `04:00:51.353` | `04:01:09.674` (`cancel`, 143) | `04:01:09.751` (`supervisor`) | `04:01:10.203` | 18.9 | 0.08 s | Early end (`terminal:foreground-not-agent`) |
| `1792645758161-5ae5d454/red-team/1` | 10-22 | xai / - | `nonzero-process-exit` (`gate-lost`) | `05:19:30.521` | - | `06:12:24.906` (`adopt`) | `06:12:24.906` | 3 174.4 | - | `gate-lost` (supervisor/gate gone; `adopt`) |
| `1792645758161-5ae5d454/reviewer/1` | 10-22 | deepseek / - | `nonzero-process-exit` (`gate-lost`) | `05:19:30.463` | - | `06:12:25.577` (`adopt`) | `06:12:25.577` | 3 175.1 | - | `gate-lost` (supervisor/gate gone; `adopt`) |
| `1792691991881-bb9ea1d6/producer/1` | 10-22 | gemini / - | `nonzero-process-exit` (`cancelled`) | `17:59:52.111` | `18:00:13.086` (`cancel`, -) | `18:00:13.321` (`supervisor`) | `18:00:14.232` | 22.1 | 0.23 s | Early end (`terminal:foreground-not-agent`) |
| `1795665527157-65d6890c/producer/1` | 11-26 | xai / - | `infra-exec-failed` (-) | `03:58:47.351` | - | - | `03:58:48.966` | 1.6 | - | Pre-start (`provider-capacity.lease-conflict`) |
| `1795665527157-65d6890c/producer/1-fb1` | 11-26 | glm / direct | `infra-exec-failed` (`output-limit`) | `03:58:49.184` | `04:15:08.057` (`output-limit`, 143) | `04:15:08.087` (`supervisor`) | `04:15:08.822` | 979.6 | 0.03 s | **(b)** Alive & streaming 10 MB thinking deltas until `output-limit` |
| `1795708555422-4920ec56/producer/1` | 11-26 | deepseek / terminal | `infra-exec-failed` (`gate-lost`) | `15:55:56.110` | - | `15:58:16.363` (`adopt`) | `15:58:16.840` | 140.7 | - | `gate-lost` (supervisor/gate gone; `adopt`) |
| `1795769094559-5e60e5c7/producer/1` | 11-27 | deepseek / direct | `infra-exec-failed` (`gate-lost`) | `08:44:54.853` | - | `09:47:10.865` (`adopt`) | `09:47:11.315` | 3 736.5 | - | **(c) / ENOSPC**: `supervisor.log` `gate-exit.json not written: No space left on device`; `adopt` closed later |
| `1795770770825-4ef89bcb/producer/1` | 11-27 | deepseek / direct | `infra-exec-failed` (`exited`) | `09:12:51.848` | `09:19:04.639` (`agent`, 1) | `09:19:04.761` (`supervisor`) | `09:47:11.748` (`adopt`) | 2 059.9 | **0.12 s** | **(c) / ENOSPC**: worker crashed `ENOSPC`; wait loop ended in 0.12 s (`09:19:04.761`), `settle-attempt` hit `ENOSPC` (`step exited 70`) until `adopt` |
| `1795770994749-f948f952/producer/1` | 11-27 | claude / direct | `infra-exec-failed` (`abandoned-not-started`) | `09:16:37.086` | - | `09:19:05.268` (`adopt`) | `09:19:14.727` | 157.6 | - | Pre-start (`declare_domain on the cwd lease: No space left on device`) |
| `1796625913857-26467e41/member-3/1` | 12-07 | claude / terminal | `infra-exec-failed` (`abandoned-not-started`) | `06:45:13.999` | - | `07:30:58.584` (`adopt`) | `07:30:58.837` | 2 744.8 | - | Pre-start (`start-refused:no-envelope`, controller died) |
| `1796628658884-d221d2f4/member-3/1` | 12-07 | claude / terminal | `infra-exec-failed` (`abandoned-not-started`) | `07:30:59.076` | - | `04:50:21.160+1d` (`adopt`) | `04:50:21.435+1d` | 76 762.4 | - | Pre-start (`start-refused:no-envelope`, controller died) |
| `1796954933425-ab62566a/synthesis/1` | 12-11 | openai / terminal | `infra-exec-failed` (`timeout`) | `02:24:00.592` | `02:44:17.788` (`idle`, 0) | `02:44:17.974` (`supervisor`) | `02:44:22.646` | 1 222.1 | 0.19 s | **(b)** `pi` printed `OAuth refresh failed (401 Invalid refresh token)` and stayed alive & idle at prompt for 20 min until `idle` |
| `1796963405876-71030aa4/alternative/1` | 12-11 | openai / terminal | `infra-exec-failed` (`gate-lost`) | `04:30:17.423` | - | `04:47:52.244` (`supervisor`) | `04:47:52.603` | 1 055.2 | - | `gate-lost` (supervisor settled immediately when gate/pane died at `04:47:52`) |
| `1796965273740-c5a3b732/constraint/1` | 12-11 | gemini / terminal | `infra-exec-failed` (`cancelled`) | `05:01:14.043` | `05:01:40.109` (`cancel`, 0) | `05:01:40.180` (`supervisor`) | `05:01:40.505` | 26.5 | 0.07 s | Early end (`terminal:delivery-unknown`) |
| `1797135162334-2d043333/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`abandoned-not-started`) | `04:12:44.781` | - | `04:27:51.351` (`supervisor`) | `04:27:51.975` | 907.2 | - | Pre-start (`start-refused:lane-pool-full`, 15 min wait) |
| `1797135163353-0c73c605/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`abandoned-not-started`) | `04:12:45.641` | - | `04:27:52.876` (`supervisor`) | `04:27:57.405` | 911.8 | - | Pre-start (`start-refused:lane-pool-full`, 15 min wait) |
| `1797135164388-cb87771e/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`abandoned-not-started`) | `04:12:47.025` | - | `04:27:54.527` (`supervisor`) | `04:28:38.969` | 951.9 | - | Pre-start (`start-refused:lane-pool-full`, 15 min wait) |
| `1797135165366-90db9974/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`abandoned-not-started`) | `04:12:48.072` | - | `04:27:56.748` (`supervisor`) | `04:28:40.224` | 952.2 | - | Pre-start (`start-refused:lane-pool-full`, 15 min wait) |
| `1797135166301-7b44afda/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`abandoned-not-started`) | `04:12:49.039` | - | `04:27:57.083` (`supervisor`) | `04:28:40.288` | 951.2 | - | Pre-start (`start-refused:lane-pool-full`, 15 min wait) |
| `1797136318259-6ce3669a/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`timeout`) | `04:31:59.268` | `05:18:50.043` (`soft-deadline`, -) | `05:18:50.493` (`supervisor`) | `05:20:30.493` | 2 911.2 | 0.45 s | **(b)** Worker stayed alive waiting on background cargo/clippy build lock until `soft-deadline` |
| `1797136318262-fc6fd4f9/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`gate-lost`) | `04:31:59.312` | - | `05:20:16.628` (`supervisor`) | `05:22:31.944` | 3 032.6 | - | **(b)** Worker stayed alive waiting on background build until `soft-deadline` (`05:20:00.800`), then `gate-lost` during stop (`gate-exit.json` 0 B) |
| `1797137398566-e1ac1bdc/producer/1` | 12-13 | gemini / direct | `infra-exec-failed` (`timeout`) | `04:49:59.161` | `05:25:11.113` (`soft-deadline`, -) | `05:25:11.649` (`supervisor`) | `05:25:50.760` | 2 151.6 | 0.54 s | **(b)** Worker stayed alive waiting on background tasks until `soft-deadline` |

## Remainder / Named Debt for Closing Report

1. **Class (b) alive-but-stuck terminal agents (`ab62566a/synthesis/1`, 20.4 min):** In interactive `terminal` mode, `pi` printed `Error: OAuth refresh failed for openai-codex: OpenAI Codex token refresh failed (401): { ... "code": "invalid_refresh_token" }` and remained alive at its interactive prompt without exiting. Neither the terminal adapter's blocked-screen patterns nor `idle` sampling ended it before the 20-minute `idle` deadline. Recognizing OAuth refresh failure as `BlockedReason::Login` in the terminal adapter is outside phase 05's write scope and remains named debt.
2. **Class (b) runaway thinking output (`65d6890c/producer/1-fb1`, 16.3 min):** `glm` emitted 10 MB of thinking deltas until `output-limit` fired.
3. **Pre-start `lane-pool-full` waits (5 runs on 2026-12-13, 77.9 min):** When 4 worker lanes are held, queued attempts wait 15 minutes (`lanes.waitMs = 900000`) before failing `start-refused:lane-pool-full` without starting a worker.
