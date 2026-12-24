# Phase 04: The services and the process

Capability: `code:implement`. Decisions D1, D2, D4, D8, D9. Criteria 7, 8; the rule half of 2.

## Inputs

- Phases 1 to 3; the file table under Approach in `plans/261224-1547-fgosd-machine-daemon/plan.md` (project entries: one JSON file
  per project with its directory and environment); `activated_host_bin` in `packages/host-runtime/rust/src/activation.rs`.

## Files it may write

`packages/message-bus/rust/service`, `Cargo.lock`.

## Steps

1. `decide.rs`, pure, with the clock passed in: what to send, deliver, merge, drop or give back. `merge` means one running and at most
   one waiting per project and channel; `each` items go in batches of up to 20 per process; at most 4 deliveries at once; `mail` is
   sent again until its 30 s are over.
2. `network.rs`: open the link while a confirmed other pin exists, close it when none is left. Make the bridge key once (private file,
   mode 600). Own addresses and same-user peers come from `tailscale status --json`, asked with a time limit every 30 s; without
   Tailscale the link stays closed and the status file says why. The port is chosen once and kept; when it is taken, choose and
   keep another.
3. Write this machine's addresses, port and bridge public key to `<state root>/message-bus/endpoint.json`; phase 6 has the host sign
   and publish them.
4. `deliver.rs`: find the project by its project id among the listed projects, then its active release, and start the host door
   through `packages/process`. A project this machine does not have answers `not-ready`. A delivery that takes over 20 s is ended,
   except `notice`, which has no limit of its own.
5. An answer to a `call` goes back over the link and is delivered to the same channel of the sending project as an answer item.
6. The program: `fgos-message-bus run` and `--version --json`. It holds the lock for life, reads projects, pins and config every 2 s,
   says "ready" once, ends when its parent is gone, and writes a status file that is only a view. The library has `run(args)`, so
   a test can start it as a process of its own.
7. Tests: the decision table with a fake clock; no confirmed machine means no socket is opened; an item goes to usable peers only;
   three processes on loopback with one off, and the other still gets a notice within 2 s; a full outbox; an unknown channel. A
   stand-in `tailscale` on `PATH` supplies the addresses.

## Verify

`cargo test --locked -p fgos-message-bus --features serve` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; no release ships the program.
