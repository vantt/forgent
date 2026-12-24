---
id: ds-mcalrllyrr
title: "Discovery: A confined session is recognised only by an environment marker the worker can remove"
status: open
source:
  - p-fimvrao5qk
created: 2026-12-24
case: wf-run-1798143417764-652dfa4d
---

# Discovery: A confined session is recognised only by an environment marker the worker can remove

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Confined workers are already classed confined from the OS and the Node reads the item note lists as open are gone, but a confined head that keeps the host PID namespace still depends on the FGOS_CONFINED marker, and a 2026-12-03 decision keeps that fallback while 'Done when' asks to delete it.

**Open: the missing point**

> Should this item still give a confined head with the peer-sessions grant an OS confinement fact and delete the marker fallback, as 'Done when' says, or is the 2026-12-03 decision (the OS fact only raises the class, the marker decides everywhere else) the accepted end state, so the item is closed or narrowed? Today such a head that unsets FGOS_CONFINED is classed unconfined. If hardening is wanted, the OS signal for such a head, and what decides on container and non-Linux hosts, is still to be designed.

**Evidence**

> packages/config/rust/src/session.rs:25-32 - class_from returns Confined on an OS fact of Some(true); otherwise FGOS_CONFINED=1 decides
> packages/identity/rust/src/proc_tree.rs:84-106 - confined_by_os is Some(true) only when pid 1 of a non-initial PID namespace is the fgOS gate; a confined head with peer sessions reads None
> packages/execution/engine/src/confinement/driver/bwrap.rs:957-975 - a launch that binds peer sessions keeps the host PID space; --unshare-pid --as-pid-1 applies to the other launches
> packages/identity/rust/tests/confined_from_os.rs:145 - asserts that a bwrap worker under the gate with no marker is confined (read, not run)
> apps/fgos/src/wiring/supervision.rs:7660-7662 - is_confined goes through session_class, so it has the same marker fallback
> apps/fgos/src/main.rs:437 - relaying a confined head call to its request socket depends on is_confined()
> plans/backlog/p-fimvrao5qk-a-confined-session-is-recognised-only-by-an.md:24 - the note lists src/session-host/head-request.mjs:36 and bin/fgos.mjs:3284 as open; neither directory exists in the checkout
> docs/platform/config/spec.md:434 - 2026-12-03 decision: the OS fact only raises the class; a head keeping the host PID namespace is confined by the marker, which is not a security boundary
> plans/backlog/p-fimvrao5qk-a-confined-session-is-recognised-only-by-an.md:18 - 'Done when' requires the OS fact instead of the environment variable and the old path deleted

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A confined session is recognised only by an environment marker the worker can remove
> 
> 
> # Why
> 
> The bwrap driver sets `FGOS_CONFINED=1` and the Config door's `session_class` (`packages/config/rust/src/session.rs`) treats a session as confined only when that variable is `1`, so a confined worker that unsets it is classed unconfined and the config write refusal no longer applies to it. The mount view stays the real boundary (a confined worker does not see `~/.fgos/private`), so this is hardening, not an open hole. Recorded as idea I6 of the Slice C plan (`plans/261023-1649-yaml-config-slice-c-node-door-cutover/plan.md`); owner 2026-10-25 14:1x: record it, do not build it now.
> 
> # Done when
> 
> The confined fact comes from the operating system (a namespace or process-tree fact, owned by `fgos-identity`) rather than from an environment variable; a confined worker that unsets `FGOS_CONFINED` is still classed confined; the owning proof runs a real bwrap worker that unsets the marker; one door replaces the marker read and the old path is deleted (L10)
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> 2026-12-03: Rust and the Node facade decide confinement from the OS fact since plan 261202-1059 phase 7 (cc37ae81bb); still open for src/session-host/head-request.mjs:36 and bin/fgos.mjs:3284, which read FGOS_CONFINED directly.

**Open point**

> Should this item still give a confined head with the peer-sessions grant an OS confinement fact and delete the marker fallback, as 'Done when' says, or is the 2026-12-03 decision (the OS fact only raises the class, the marker decides everywhere else) the accepted end state, so the item is closed or narrowed? Today such a head that unsets FGOS_CONFINED is classed unconfined. If hardening is wanted, the OS signal for such a head, and what decides on container and non-Linux hosts, is still to be designed.

Source: p-fimvrao5qk
