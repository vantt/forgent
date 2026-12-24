# Phase 07: Install, replace and put back fgosd

Section 6 "Nâng cấp", "Cài và gỡ"; assumption A1; the plan's "Replacing without the OS". Criteria 7; the upgrade half of 2.

## Inputs

- Phases 4, 5, 6; `fgctl_refresh.rs` (verify the release's bytes, keep `.prev`, rename away on Windows); `store.rs`.
- `init.rs` `run_tail`: this door runs inside the tail's `fgos doctor --fix`.

## Files it may write

`packages/distribution/rust/**`, `Cargo.lock`.

## Steps

1. New `daemon_install.rs`, `ensure(project, release)`, under the lock `fgosd-install` at the account's default root, with a bounded wait of
   120 s. Not the machine install lock, which never waits. `uninstall`, `start`, `stop` and `restart` take the same lock.
2. Order of a first install: check that the service manager answers (else change nothing and say so); binary; project entry; OS entry.
   A second run changes nothing. A project with no enabled job has its entry removed.
3. The binary goes beside `fgctl` (`machine_fgctl_path`). Take the verified copy and `.prev` steps out of `fgctl_refresh.rs` into one
   function both use.
4. Replace only when the release's `createdAt`, compared as an instant, is strictly newer (A1) and its digest is not recorded as rejected.
   First run the candidate with `--version --json`. Then write `installed.json` durably as `trying` (new and previous digest), swap
   the file, and wait. The guard and worker notice their changed file themselves (phase 4): no OS call, no `wanted.json`.
5. "Up" within 30 s: the lock is held and the status shows the new version and one finished loop turn. It does not wait for a pulse. While
   the owner has stopped `fgosd`, "up" is the new guard reporting itself, and it stays stopped. Then record `good`.
6. Not up: swap `.prev` back, wait the same way, record the digest as `rejected`, and return an error naming both versions.
7. Every call first settles a `trying` left by a door that died: judge it as in steps 5 and 6. Never copy an unproved binary over `.prev`.
   On Windows a missing binary is restored from `.prev`.
8. `tests/daemon_install.rs`, temporary home, the guard started by the test: first install, no-op, newer, older, equal time with other bytes, no
   `createdAt`, a binary that will not start, one that starts and dies, two projects at once, a shell with no service
   manager, stopped by the owner, a session alive across a replace, and **the door killed after each step**, then run again.

## Verify

`cargo test --locked -p fgos-distribution` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; no verb or doctor row calls the door yet.
