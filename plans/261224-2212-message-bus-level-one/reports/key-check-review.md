# Key check review (independent reader)

Read at `74e11ca0c9`. Static reading only: no build, no test run. Phase 10 files (`fgosd` part, install) do not exist yet and were not reviewed.

## Verdict

No High finding. I found no way for an unknown, unconfirmed or withdrawn key, a wrong signature, or a peer naming another machine to get mail recorded or the watcher called. Nothing in the key check blocks landing. F1 and F2 are small and I recommend fixing them before the land; they stay open until dispositioned (criterion 6).

## Findings

### F1. Medium, open: a flooding confirmed peer can stop the pins from being read again
- Where: `packages/message-bus/rust/program/src/lib.rs`, `Process::receive` (`loop { try_recv }`), called from `serve`.
- Attack: a confirmed machine that is faulty or taken over sends frames faster than the main thread parses them (up to 64 KiB each; frames over the rate limit are still parsed and perform an answer). The inbox never empties, `receive` never returns, and `refresh` never runs. Withdrawing its confirmation then does not cut it off; ticks, outboxes and `ParentGone` stall too. Its items are still rate limited, and `mail` re-checks the pin, but `notice` and `status` keep being accepted.
- Fix: take at most N frames per turn (for example `INBOX`, 128) and go on with the loop.

### F2. Low, open: a link mail can pin an unknown machine before the sender check
- Where: `apps/fgos/src/wiring/message_bus/mail.rs`, `take`: `mailbox_ingest::verify` runs before `item.from != mail.machine`. `signing::verify` pins an unknown machine id (`packages/identity/rust/src/signing.rs`, end of `verify`).
- Attack: a confirmed peer sends mail signed by a fresh key under a made-up id, or under the id of a real machine not yet seen here. The mail is refused, but a `seen` pin stays. This creates one file per id (up to 20 a second), and the squatted real machine is later refused `machine-key-changed` until `pins --forget`. It never yields `confirmed`. A writer to the git store can already do this; the link gives a second, faster way.
- Fix: before `verify`, refuse unless `payload["from"]["machine"]` equals `item.from`. Add a test that no pin appears.

### F3. Low (availability), open: one tailnet node can hold every handshake slot
- Where: `packages/message-bus/rust/link/src/connect.rs`, `accept` (16 permits, 2 s each, any source).
- Attack: any tailnet node, including another user's shared or tagged node, keeps sending Initials and never finishes. Eight a second keep all 16 slots busy and inbound peers are refused. Outbound dials still work and git carries everything.
- Fix: before taking a permit, `incoming.ignore()` when `incoming.remote_address().ip()` is not an address of a current peer (the set already has them; `world::peers` has filtered them to the same user). This loses no legitimate caller that dials from its published tailnet address. It also covers a LAN host reaching the tailscale address through another interface, which binding alone may not prevent on Linux (not tested).

### F4. Low, open (accept or fix): refused newer records are verified again on every read
- Where: `packages/identity/rust/src/bridge.rs`, `read_records` (builders' point 7).
- Attack: push access appends many records under a confirmed machine's public key with huge `at` and bad signatures. Each costs `ssh-keygen` runs at every heartbeat, per record. It cannot change the kept record.
- Fix: try at most a few (for example 8) records newer than the kept one per machine. Push access has other ways to hurt, so accepting this is reasonable.

### F5. Note: the bus key is readable by processes of the same user, confined heads included
- Where: `packages/message-bus/rust/program/src/files.rs`, `key` (mode 0600; the bwrap driver starts from `--ro-bind / /`, `packages/execution/engine/src/confinement/driver/bwrap.rs`). I did not check whether a `hidden-root` mask covers the state root.
- Effect if readable: a head can speak to peers as this machine for `notice` and `status`. `mail` still needs the machine signature. Fix only if the machine key is masked: mask `message-bus/key` the same way.

## Builders' points

| # | Judgement |
|---|---|
| 1 | Sound. Strict SPKI prefix, no intermediates, expected machine on dial, duplicate key names neither, TLS 1.3 only, raw keys required both ways, client auth mandatory by the verifier default, signature checked by `rustls` over the shown key. |
| 2 | Sound. Resumption off on both sides, and `admit`/`take` look at the current set again under the registry lock, in the stated order. The missing test for resumption is acceptable for that reason. |
| 3 | Not a hole: `refresh` calls `bus.set_world` before the next `receive`, and `Bus::receive` drops frames of a machine that is no longer a peer. F1 is the case where `refresh` does not get to run. |
| 4 | F3. |
| 5 | Sound. `verify` can at worst create a `seen` pin there. A bad signature reads as `false` and does not poison the read of other records. |
| 6 | The sandbox root is read-only, so a confined head cannot write `bridge-peers` unless a grant binds the state root; I found no such grant but did not enumerate every one. A process that can write there can also write pins. |
| 7 | F4. |
| 8 | Accept: only a confirmed machine can set its own record ahead, and it affects only its own reach. |
| 9 | Sound: `from` is overwritten from the proved key in `Bus::accept`, so a peer writes only its own entry. |
| 10 | Accept: an incoming connection still needs the private key of a confirmed machine's published bus key. |
| 11 | Accept: the addresses come from the local `tailscale`; a missing binary fails closed. |
| 12 | Sound: fails closed. |

## The other questions

- **Machine key:** `message-bus` does not read it. The program uses `machine::read` (the id), `pins::list`, `project::read` and `bridge::usable_peers`, none of which signs or opens `machine-key`; `signing` appears in the program only in tests. I saw no test that holds this line.
- **Claiming another machine:** `from` comes from the key; a `Frame::Answer` counts only for a call sent to that machine; `mail` needs the signer to equal `from`; a record copied from another project or naming another machine is not kept. A peer can put an `answer` body in a `mail` item (`mail.rs`, `receive`), but it completes only receipts of mail sent to itself, which it can do anyway.
- **Old record published again:** the newest signed `at` under the pinned key wins (`covers`).
- **Resources after the handshake:** streams, frames, inbox, per-peer queue, delivery slots and item rate are bounded. F1 is the gap found.
