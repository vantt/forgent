# Cage pid namespace spike (phase 4 step 1)

Date: 2026-12-07 (Asia/Saigon). Host: Linux 7.0.0-38, bubblewrap 0.11.1, Claude Code 2.1.337 (the binary the registry on this machine shows).
Evidence labels: LIVE = measured here with real bwrap; REPRO = stand-in program (python) reproducing the primitive Claude Code uses;
CODE = read from the shipped Claude Code 2.1.337 bundle (`strings` on the binary) or from this repo.

## Verdict: branch 3 (does not work as the plan stands)

A peers-granted head under `--unshare-pid` cannot use ListAgents or SendMessage in either direction with the registry and sockets
shared as today. No code was changed. The needed verb is named at the end (a new item under RUL104, not built here).

## Where the peer registry lives (CODE + LIVE listing)

- Registry: `{home}/.claude/sessions/<pid>.json` plus `<pid>.<hash>.key` (mode 0600). Sockets: `$XDG_RUNTIME_DIR/cc-socks/<pid>.sock`
  (here `/run/user/1000/cc-socks/`). Same set the resolver binds (`resolver.rs` `peer_session_resources`, step 5b).
- A live record (`~/.claude/sessions/1710336.json`) carries: `pid`, `procStart`, `pidDomain` (`linux:<machine-id>:pid:[<pid-ns-inode>]`),
  `messagingSocketPath`, `peerProtocol`, `peerFeatures`. Claude Code already knows about pid namespaces: it records the namespace inode.

## How Claude Code uses the pid (CODE, 2.1.337)

1. Liveness of a listed peer (`ie`): `Qg(pid)` = `process.kill(pid,0)` with ESRCH meaning dead; then `Aw(pid, procStart)` compares
   `/proc/<pid>/stat` start time to the record's `procStart`. No pidDomain check on this path.
2. Delivery (`Ae`): after connecting it reads SO_PEERCRED of the connected socket (`Bun.ant.getPeerPid`) and refuses with
   `endpoint-unverifiable` if unreadable, or `wrong-endpoint` if the pid differs from `expectPeerPid`, or a different start token.
   `expectPeerPid` is passed from the record's pid by the notify_when_idle, reply, rename-notice and control senders.
3. Registry sweep and the "find peer by name" path (`mdn`) do treat a record with a different `pidDomain` as foreign (kept, accepted
   unverified). So a foreign-namespace record is not swept, but items 1 and 2 are not relaxed for it as far as the bundle shows.
4. There is an explicit refusal reason `unreachable-namespace` for cross-namespace targets (notify_when_idle path).

## Measurements (REPRO, stand-in python under real `bwrap --ro-bind / / --proc /proc --unshare-pid --bind <shared dir>`)

Host process H (ns `[4026531836]`, pid 3469609) registered `host.json` + `host.sock`; confined process S in a new pid namespace
registered `sbx.json` + `sbx.sock` in the same bound directory. Scripts and output: `/tmp/claude-1000/s/326047085131/scratchpad/exp/`
(`peer.py`, `sbx.out`, `host.out`; scratchpad, not durable).

| Question | Result |
|---|---|
| S: `getpid()` | 2 (bwrap is pid 1); ns `[4026534527]`, differs from host |
| S: `kill(H,0)` | ESRCH; `/proc/3469609` missing; start time unreadable. Claude Code's liveness check calls every host peer dead |
| S connects to H's socket, SO_PEERCRED as S sees it | 0 (Claude Code: peer pid unavailable, send refused) |
| H: pid that S wrote into its record | 2 |
| H: `kill(2,0)` | EPERM (host pid 2 is kthreadd), so it is not ESRCH and "looks alive", and the start time read is host pid 2's (11), not S's: procStart mismatch, dead |
| H connects to S's socket, SO_PEERCRED as H sees it | 3469949 (real host pid), not the registered 2: `wrong-endpoint` on any send that passes `expectPeerPid` |
| Socket path reachable both ways | Yes. connect and data flow both directions across the namespace boundary; sockets are not the problem |

Extra consequence (REPRO + CODE): every confined head would register under a tiny in-namespace pid (2, 3, ...). Two peers heads
(secretary and supervisor) would write the same `<pid>.json`, `.key` and socket name into the shared registry and clobber each other.
This is independent of Claude Code's checks and alone blocks the "bind the head's own `<pid>.json`, `.key`, socket writable one by
one" design: the file names are not knowable before launch and collide.

## Not measured

No real nested Claude Code peer session was launched (it needs a live account and would register in the real registry). So the
Claude Code behaviour above is CODE plus a REPRO of the kernel primitives it calls, not an end-to-end LIVE run.

## Branch 2 binding set: not applicable

For the record, what branch 2 would have needed and why it fails: peer-sessions directories read-only (works, bind flag only);
head's own `<pid>.json`, `<pid>.<hash>.key`, `<pid>.sock` writable (name unknown before launch, collides across heads, pid in the
name and record is the in-namespace pid, so no host session can validate it).

## Branch 3: the needed verb (new item, not built here)

Peer liveness and delivery must be answered outside the sandbox. Smallest shape consistent with `p-oqs75qwyco`'s own tighter design:
a head-request socket verb answered by the run supervisor (which sees host pids) that (a) lists peers with liveness
checked on the host, and (b) publishes the head's registration and socket under the host-namespace pid of the head, so the head
writes nothing in the shared registry. That also requires Claude Code to take its peer list and pid check from something other than
`kill(2)` and SO_PEERCRED inside the cage; the bundle has no switch for that (CODE: no env or flag found), so this is a Claude Code
dependency, not only an fgOS change. Until then the host-pid-space exception stays.

## Owner: verify live on fg-server2 (read-only; use a throwaway home, never the real `~/.claude/sessions`)

1. Confirm the stand-in result on that host: `bwrap --ro-bind / / --proc /proc --unshare-pid sh -c 'echo $$; kill -0 1 2>&1; ls /proc | head'`
   and that a host pid you pass in (`sleep 300 &`, `$!`) gives `kill -0` ESRCH inside.
2. End-to-end with real Claude Code (the only way to turn CODE into LIVE): make a temp home `T=$(mktemp -d)`, two sessions A and B
   each with `CLAUDE_CONFIG_DIR=$T/a` and `$T/b` and a shared `XDG_RUNTIME_DIR=$T/run` (so their `sessions` dirs and `cc-socks` are
   a private pair); start A on the host, start B under `bwrap --ro-bind / / --dev /dev --proc /proc --bind $T $T --bind "$HOME/.claude" "$HOME/.claude" --unshare-pid --setenv ...`
   (same flags the driver emits, minus peers), then from B run ListAgents (expect A absent or dead) and SendMessage to A (expect
   `wrong-endpoint`/`endpoint-unverifiable`/unreachable); repeat with the `--unshare-pid` flag removed (expect both work). Check
   `cat $T/b/sessions/*.json` for the in-namespace `pid` and `pidDomain`.
3. Look for a newer Claude Code that relaxes it: `strings $(readlink -f $(command -v claude)) | grep -c unreachable-namespace` and
   re-read the `ie` liveness function if the version moved past 2.1.337.

Status: DONE
