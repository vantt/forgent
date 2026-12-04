# Phase 4: A head's `fgos questions` answers in under a second

Capability: `code:implement`. Row: `p-j4tqea7c6h` (part 1: the wait).

## Facts (measured 2026-12-04 in a confined head, load 13-25)

`fgos can-i questions` over the same socket and role check: 0.035 s. `fgos questions show <id> --json` forwarded: 5.8 s;
the same host binary run directly in the cage: 4.2 s wall, 3.2 s user CPU. So the socket, the role check and the busy
flag are not the wait: the host child folds the whole questions stream with no checkpoint (`StoreLog::read_stream`,
`apps/fgos/src/wiring/identity_log.rs:146-178`, through `HostLogOpener::open`, `questions.rs:204-210`); `list` without
`--answered` also starts a Node child for the Work section (`questions.rs:586-595`, :731-735). Prior art for the cheap
read: `receipt_fold` (`questions.rs:214+`) already uses `read_checkpointed` with a cache under `state_root/cache/questions`.

## Steps

1. Measure once more with the split (open, fold, Work section, serialise) and write it in the report: the row asks for
   the wait located by measurement.
2. Fold the questions stream through the existing checkpointed read (`read_checkpointed`, the `receipt_fold` cache), one
   path for every `questions` read; no second cache.
3. A test in `apps/fgos/tests/questions_verb.rs` that a read after a checkpoint folds only the events after it (the
   observable proof the read is incremental), and the timing from step 1 repeated after the fix.

## Verify

`cargo test -p fgos --test questions_verb` passes; `time fgos questions` and `time fgos questions show <id>` from a
confined head are under 1 s at a load like the row's (the report records the load and the times).
