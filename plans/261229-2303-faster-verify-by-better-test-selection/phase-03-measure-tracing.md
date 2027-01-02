# Phase 3: measure tracing before the adapter depends on it

Capability: `code:test`. Settles the open point "how to follow files a Rust test reads" of the discussion.

## Inputs

- Plan facts on `strace`. Discussion section 3 row 27 (264 of 525 test files show no sign of needing a trace).

## Files

`reports/tracing/**` of this plan: the wrapper script, the unit files, the numbers.

## Steps

1. Write a wrapper for Cargo's target `runner`: `strace -f --seccomp-bpf -e trace=%file,%process,getdents64`, one log per
   process named by binary and pid. When it is itself traced (`TracerPid` in `/proc/self/status`) it runs the binary
   plain. When the test process ends it detaches from processes left behind instead of waiting for them.
2. Compile the test binaries in one unit, then run the whole Rust set in parts, each a unit whose `verify` is the part:
   twice plain, twice traced, in turns. Each part stays under 30 minutes.
3. Write `reports/tracing/result.md`: per binary the wall time both ways, new reds, log size; and which binaries a source
   scan marks as starting programs, reading files or opening sockets.
4. List for `verify.tests.rust.untraced` every binary that is red only when traced, or more than 20% and 5 seconds slower.
   These numbers are the rule; no other judgment is needed.

## Verification

`reports/tracing/result.md` names every test binary once, with both times and a decision. Reds present in both ways are
listed as trunk red with their row.

## Rollback

Revert the phase merge, later phases first.
