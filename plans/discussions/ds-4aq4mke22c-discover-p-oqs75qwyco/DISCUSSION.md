---
id: ds-4aq4mke22c
title: "Discovery: A peers-granted head keeps its pid namespace (agent confinement, priority medium)"
status: open
source:
  - p-oqs75qwyco
created: 2026-12-24
case: wf-run-1798144983534-3d820b6b
---

# Discovery: A peers-granted head keeps its pid namespace (agent confinement, priority medium)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The code change point for --unshare-pid is known, but the design for the done-when is not settled. The 2026-12-07 spike (code reading and stand-in, Claude Code 2.1.337) predicts peer failure under --unshare-pid; the 2026-12-09 live run (2.1.340, hand-launched, one shared writable sessions directory) shows success.

**Open: the missing point**

> Whether, on the current Claude Code, an fgOS-launched peers head under --unshare-pid stays listed alive and exchanges SendMessage both ways while unable to write other sessions' registration, key or socket; this includes how its own registration and socket get published and how two confined heads avoid colliding on the same in-namespace pid names. It needs a live two-head run from an unconfined host shell.

**Evidence**

> packages/execution/engine/src/confinement/driver/bwrap.rs:957-976 - a launch with the peer-sessions resource gets no --unshare-pid --as-pid-1
> packages/execution/engine/src/confinement/policy/resolver.rs:348-399 - the session socket directory and the session registry are bound with the grant's read-write access
> packages/execution/engine/src/transport_round/session_attempt.rs:105-107 - a grant with peers adds peer-sessions read-write
> packages/session-host/contracts/head-permissions.v1.json:119-161 - supervisor and secretary both have peers true, while the item and spec 9.1 name only the secretary
> plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md:7-10 - verdict: ListAgents and SendMessage do not work under --unshare-pid with today's shared registry and sockets
> plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md:46-49 - confined heads would register under tiny in-namespace pids and clobber each other's files
> plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md:64-69 - answering liveness through a supervisor verb also depends on Claude Code, which has no switch for it
> plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md:54-72 - live success under --unshare-pid with a shared sessions directory and a plain host peer; rerun with the real peers head launch before closing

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

> Whether, on the current Claude Code, an fgOS-launched peers head under --unshare-pid stays listed alive and exchanges SendMessage both ways while unable to write other sessions' registration, key or socket; this includes how its own registration and socket get published and how two confined heads avoid colliding on the same in-namespace pid names. It needs a live two-head run from an unconfined host shell.

Source: p-oqs75qwyco
