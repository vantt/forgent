---
id: ds-jomfiq7qam
title: "Discovery: Two test leftovers of the F0 close: a help-routes spawn lacks its boundary reason, and the fault-record Rust test needs a session identity"
status: settled
source:
  - p-zxcx57q2fz
created: 2026-12-24
case: wf-run-1798094906279-d9a80e51
---

# Discovery: Two test leftovers of the F0 close: a help-routes spawn lacks its boundary reason, and the fault-record Rust test needs a session identity

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Half of the item is already done in code: a_record_has_the_shared_key_order_and_the_shape_of_the_call injects its own identity (established by reading; cargo test was not run). The remaining work is comment-only: the installed-host spawn and the shell-function spawn in help-routes.test.mjs need a // boundary: reason. The bin/fgos.mjs spawns the item names no longer appear in the file.

## 4. Quyết định đã chốt

**D1**

> Add one // boundary: line above each of the two unmarked CLI spawns (host() and the shell-function loop); do not move them to the shared CLI helper, because both exist to run the installed door itself.

**D2**

> Leave invocation_fault.rs unchanged: the failing test no longer depends on session variables.

## Hand-off

**Outcome (the item as written)**

> Two test leftovers of the F0 close: a help-routes spawn lacks its boundary reason, and the fault-record Rust test needs a session identity
> 
> 
> # Why
> 
> The F0 close report of plan 261114-2051 (reports/phase-261115-0117-f0-p11-docs.md) ended with concerns that no row took: test/rust-host/help-routes.test.mjs spawns bin/fgos.mjs (node() helper near :105-110 and the forwarder-loop case) without a // boundary: reason line, which the test-proof inventory warns about; and fgos-observe's invocation_fault test fails when the CLAUDE* and HERDR* variables are unset, because it needs a resolvable session identity, so it reds in a confined head or a CI job without them.
> 
> # Done when
> 
> Every CLI spawn in help-routes.test.mjs carries a boundary reason or goes through the shared CLI helper; the invocation_fault test passes with no session variables set (it builds its own identity) or names that precondition in its skip.
> 
> # Notes
> 
> Source: F0 close report, 'Known red and flakes' and the suite warning; plan 261114-2051 Program close.

**Verify command**

> (unset ${!CLAUDE@} ${!HERDR@}; cargo test -p fgos-observe --lib invocation_fault) && test "$(grep -c '// boundary:' test/rust-host/help-routes.test.mjs)" -ge 3

**Evidence**

> test/rust-host/help-routes.test.mjs:86 - host() spawns the installed release binary with no // boundary: line
> test/rust-host/help-routes.test.mjs:271 - bash spawn that runs fgos through the shell function, no // boundary: line
> test/rust-host/help-routes.test.mjs:95 - the dev-door spawn already carries a boundary reason
> scripts/test-proof-inventory.mjs:254 - CLI_TARGET_RE matches neither unmarked line, so the inventory warning will not point at them
> packages/observe/rust/src/invocation_fault.rs:473 - the record-shape test resolves identity from an injected lookup and an empty process table (blame: 3edef73212d, 2026-11-15 02:54)
> packages/observe/rust/src/invocation_fault.rs:588 - other tests still call record() with the ambient identity, but the ones read assert nothing about writer
> plans/261114-2051-rust-verb-migration-program/reports/phase-261115-0117-f0-p11-docs.md:56 - the original failure was writer.id not being a string with CLAUDE* and HERDR* unset

Source: p-zxcx57q2fz

discussion: settled
