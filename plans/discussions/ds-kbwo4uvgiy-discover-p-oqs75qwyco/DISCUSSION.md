---
id: ds-kbwo4uvgiy
title: "Discovery: A peers-granted head keeps its pid namespace (agent confinement, priority medium)"
status: paused
source:
  - p-oqs75qwyco
created: 2026-12-24
case: wf-run-1798144861187-543cf324
---

# Discovery: A peers-granted head keeps its pid namespace (agent confinement, priority medium)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal and done-when are settled, and a hand-launched pair on Claude Code 2.1.340 messaged both ways under --unshare-pid. That run shared one writable registry, so it does not show that the head can stop writing other sessions' files and still be seen and reached.

**Open: the missing point**

> The publication design for a peers head's own registration and socket: whether real Claude Code, launched through the fgOS head path with a private sessions and socket directory and a record republished by the run supervisor, still lists peers and receives messages both ways, including with two peers heads whose in-namespace pids can collide. This needs a live experiment with logged-in sessions.

**Evidence**

> packages/execution/engine/src/confinement/driver/bwrap.rs:957-976 - a launch with the peer-sessions grant omits --unshare-pid --as-pid-1
> packages/execution/engine/src/confinement/policy/resolver.rs:348-399 - the grant binds the host cc-socks directory and ~/.claude/sessions read-write
> packages/session-host/contracts/head-permissions.v1.json:123,161 - both supervisor and secretary have peers: true
> plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md:54-72 - 2.1.340 messaged both ways with and without --unshare-pid, with a shared sessions directory and a plain host peer
> plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md:19-49 - static and stand-in analysis of 2.1.337 predicted pid and SO_PEERCRED rejection and in-namespace pid collisions
> plans/261208-1813-confinement-live-after-rc/reports/lead-261209-1520-plan-close.md:31-32 - the item stays open until rerun with the real peers head launch

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A peers-granted head keeps its pid namespace (agent confinement, priority medium)
> 
> 
> # Why
> 
> Today the secretary head drops `--unshare-pid` so Claude Code's SendMessage/ListAgents can verify peers; measured by OPC 2026-11-18: it lists the whole host process table and can `kill(2)` any same-user process (the run supervisor included). Since 2026-11-19 (owner decision, option A) both peer-sessions mounts are read-write so the head's own Claude Code registers and listens beside its peers; the head can therefore also delete or rewrite other sessions' registrations, keys and sockets. Tighter design: keep the pid namespace and answer peer liveness (and, if needed, SendMessage delivery) through a head-request socket verb the supervisor answers outside the sandbox, and publish the head's own registration and socket from the supervisor so the head no longer writes the shared session registry and socket directory. Evidence: `docs/platform/agent-confinement/spec.md` §9.1 grant `peer-sessions`; `plans/261118-0947-session-verb-for-agent-sessions/reports/phase-07b.md`, `reports/phase-07d.md`. Residual (OPC review of the one-session-record change, 2026-11-19): with read-write peer-sessions the head writes its own `<pid>.json`, so the CLI session name and socket Identity records for it are self-declared.
> 
> # Done when
> 
> A peers-granted head runs with `--unshare-pid`, ListAgents shows peers alive and SendMessage arrives both ways; a test proves it cannot signal a host process nor write another session's registration, key or socket.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> 2026-12-09 (supervisor): the two-peer spike of plan `261208-1813-confinement-live-after-rc` found the peer path LIVE on Claude Code 2.1.340: ListAgents and SendMessage work both ways with and without `--unshare-pid` (`plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md`). That was a hand-launched pair, not an fgOS-launched head. The row stays open: close it only after a head started by `fgos session start` runs with `--unshare-pid` and the done-when above (peers alive, mail both ways, no host signal, no write to another session's registration) is proven.

**Open point**

> The publication design for a peers head's own registration and socket: whether real Claude Code, launched through the fgOS head path with a private sessions and socket directory and a record republished by the run supervisor, still lists peers and receives messages both ways, including with two peers heads whose in-namespace pids can collide. This needs a live experiment with logged-in sessions.

Source: p-oqs75qwyco
