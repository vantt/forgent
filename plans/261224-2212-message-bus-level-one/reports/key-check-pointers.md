# Points the builders asked the key-check reviewer to read

## Link (`packages/message-bus/rust/link`)
1. `keys.rs`: the fixed ed25519 public-key prefix check, the expected-machine match, a key listed for two machines naming neither, TLS 1.3 only.
2. Session resumption is disabled on both sides but no test fails if it is enabled. `admit` and `take` in `connect.rs` check the current set again; check that layer and the lock order (registry, then trust set).
3. `set_peers` closes the connection before it returns; frames already queued from that machine are still delivered.
4. 16 unfinished handshakes in total, each up to 2 s, no per-address limit: one hostile tailnet machine could block inbound connections. No test covers this limit or the 4 connections per machine.

## Identity (`packages/identity/rust/src`)
5. `claimed` and `holds`: only records under the confirmed pin's exact key reach `signing::verify`. `verify` also pins unknown machines, so a `pins --forget` in between leaves a `seen` pin, never `confirmed`.
6. `usable_peers` trusts kept files without checking signatures again. Confirm a confined head cannot write `<state root>/identity/bridge-peers`.
7. A refused record newer than the kept one is checked again on every read: push access can cost one `ssh-keygen` per record per read.
8. `publish` takes the previous `at` from this clone's log only; a record dated far ahead by a confirmed machine wins until it publishes a later one.
9. `note_status` and `note_link` accept any valid machine id without checking its pin; they rely on the link.

## Program (`packages/message-bus/rust/program`)
10. `world.rs::peers`: a peer is trusted if one address in its record belongs to an untagged same-user Tailscale peer; an incoming connection is then judged by key alone.
11. `tailscale.rs`: listen addresses are `Self.TailscaleIPs` with no range check; `tailscale` is found on `PATH`, which may be missing from a daemon (macOS).
12. A config or pin read error closes the link; a failed `tailscale status` closes it for up to 30 s.
