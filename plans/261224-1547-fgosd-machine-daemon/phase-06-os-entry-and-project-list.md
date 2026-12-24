# Phase 06: One OS entry, the project list, and the old timer's removal half

Decisions D1, D2, D3. Criteria 4, 9; the refusal that keeps tests off the real machine.

## Inputs

- `packages/distribution/rust/src/timer.rs` whole; `reports/windows-facts.md` (phase 2); the files contract (phase 3).
- `packages/component-authority/model/doors/managed-timer.yaml`; `test/architecture.test.mjs` ("managed timer" cases).

## Files it may write

The phase row's footprint in `plan.md`. Not `manifest.rs`: phase 5 owns it in this wave.

## Steps

1. New `daemon_entry.rs`. It renders, compares, enables and removes one entry, as data on any host, marker `fgos-managed: fgosd`:
   - systemd `fgosd.service`: `Restart=always` (a plain `kill` counts as a clean exit under `on-failure`), `RestartSec=3`, no start limit,
     `KillMode=process`, `OOMPolicy=continue`, `TasksMax=infinity`, `WantedBy=default.target`;
   - launchd `dev.fgos.fgosd`: `RunAtLoad`, `KeepAlive=true`, `AbandonProcessGroup`, `ThrottleInterval` 1;
   - Task Scheduler `fgOS\fgosd`: at log-on, repeated each minute, ignore while running, no time limit, both battery flags off.
2. Skip with a stated reason, making no OS call, when: `HOME` is not `account_home()` (compared as real paths); the state root is not the account's default;
   the project is in a scratch folder; the platform has no supported service manager. Test the first with a recording runner.
3. Keep the bounded runner as the one place that calls the OS; allow `schtasks` beside `systemctl` and `launchctl`.
4. Project entries: directory and environment only, never a program. On Unix use today's environment rules. On Windows write their counterpart:
   `split_paths`, `join_paths`, and names with the extensions of `PATHEXT`. When the project's old unit is
   installed, read PATH and the herdr variables from it (the reading half of `pin_installed_caller_env`), else from the
   caller. An installed entry keeps its own environment, except for a tool it cannot reach.
5. Functions for `present and current`, `write`, `remove`, `list`, and `gone directories`.
6. Golden and unit tests: the three entry texts; read-back of the Windows settings; environment equality for systemd and
   launchd units; values holding `%`, `$` or control characters are refused as today.
7. Extend the door row and its architecture cases to the new file and `schtasks`. `timer.rs` still serves its callers until phase 10.

## Verify

`cargo test --locked -p fgos-distribution`, `node scripts/run-tests.mjs test/architecture.test.mjs`,
`fgos coding authority check --diff <branch point>` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; no caller uses the module yet.
