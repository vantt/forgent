# Phase 11: The program: network and process

Capability: `code:implement`. Decisions D1, D2, D8, D9. Criteria 7, 8.

## Inputs

- Phases 2, 3 and 4; the file table under Approach in `plans/261224-1547-fgosd-machine-daemon/plan.md` (one JSON file per project with its directory and
  environment). That contract is not built yet: read only those two fields, and phase 8 checks them against what landed.

## Files it may write

`packages/message-bus/rust/program`, `Cargo.lock`.

## Steps

1. `run(args)` in a small library, and a thin binary `fgos-message-bus` with `run` and `--version --json`. The home directory, state root, project list directory and, optionally, the address and port to publish are
   arguments of `run(args)`; only the binary fills in the real ones, and it has no option for the last.
2. Lock `message-bus`, held for life: a second one exits. Lock `message-bus-open`, held only while the bus accepts items: enabled, and at least one usable
   peer. Senders look at the second, so nothing is written for a bus that is off, unpaired or gone.
3. Read projects, pins, usable peers and config every 2 s. When `messageBus.enabled` turns false: close the link, release `message-bus-open`, stay up and report
   `disabled`; exiting would only make `fgosd` start it again.
4. Open the link while a confirmed other pin exists; close it when none is left. Make the bridge key once (private file, mode 600). Own addresses and same-user
   peers come from `tailscale status --json`, asked with a time limit every 30 s. Without Tailscale the link stays closed and the status file says why. The port
   is chosen once and kept; when it is taken, choose and keep another.
5. Write addresses, port and bridge public key to `<state root>/message-bus/endpoint.json`; phase 6 has the host sign and publish them.
6. Say "ready" once, end when the parent is gone, write a status file that is only a view (peers, last contact, last error).
7. Tests, always with a temporary home and a stand-in `tailscale` on `PATH`: no confirmed machine means no socket is opened; items reach usable peers only; three
   processes on loopback with one off, and the other still gets a notice within 2 s; disabled while running; a second instance. The library never asks for the account's home or default state root: a source check in this crate's tests
   proves it on all three systems.

## Verify

`cargo test --locked -p fgos-message-bus-program` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; no release ships the program.
