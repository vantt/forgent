# Phase 7: mailbox measurement (rows p-whvn2fgyep measure half, p-6rkfzc5n6i)

Measured 2026-12-08 about 09:02 UTC on this machine (project /home/vantt/projects/forgent, read-only). No source edit. Result: **the measurement is mostly empty**; no cause is proven, so no fix is proposed.

## Step 1: `fgos mailbox status` (one snapshot; spec section 9)
| Signal | Value |
|---|---|
| record | ok, 7056 bytes, 9 heads named by `mailbox list` (7 alive, 2 `unknown`) |
| recorded-to-offered latency | n=0 (p50/p95/max null) for every tier |
| offers per message | max 0, repeated 0 |
| queue | pending 0, oldest age null |
| pending with no drain | none |
| offered and never answered | 0 of 0 |
| acknowledgement requests | awaiting 0, acknowledged 0, overdue 0 |
| refusals (lifetime totals) | unknown-name 14, self 1, too-large 1, record-ttl 11, notice-undeliverable 10, remote-misaddressed 2 |
| last hook outcome | `record:lock-busy` (claude post-tool-use, 2026-11-28 10:31 UTC); hook drains skipped on a busy lock: 1 |
| cross-machine | 0 sent in 24 h; 0 offered, 0 refused; body ref on, 0 kept |

Not met: "repeat at three times of day" and "how many heads were busy". Only one snapshot was taken (the data are empty, so repeating would show the same zeros), and the status verb does not report head busyness. Nudge outcomes (sent by channel, failed, fell back) are not among the signals `status` prints; no such counter is in the snapshot either (counters hold only refusal totals and per-party refusal bumps).

## Step 2: loss
Cannot be counted. The record's `messages` and `notices` arrays are empty (0 messages), so no message is recorded in a one-day window, and none can be classified as recorded-without-offer or without disposition. Per delivery means (pushed, typed, next tool call, remote recorded): 0 observations each. What exists is lifetime and bounded, not per message: lifetime accepted-per-recipient counts total 77 (one recipient holds 63), wake-lifetime counts total 9, and the refusal totals above (the 11 `record-ttl` and 10 `notice-undeliverable` entries are the only dispositions on file; they are counts, with no message ids to match against offers). Row p-whvn2fgyep's intended Observe evidence does not exist either: `packages/observe/rust/src/sources/` has no mailbox source (per the phase file), so the status counters are the only source and they hold no history of delivered mail.

Side observation (not a measured cause): `.fgos/runtime/mailbox/sync.log` ends with repeated `mailbox-sync: event-store-io ... Read-only file system` errors (last write 2026-11-28 17:32). It concerns cross-machine sync from a read-only context and is unrelated to the zeros above; recorded only so the owner can decide whether it deserves a row.

## Step 3: live suite: NOT RUN
`FGOS_LIVE_HEADS=1 node --test test/live/mailbox-heads.live.mjs` was deliberately not run. It types into real agent heads of the owner's machine (`herdr pane send-text` / `send-keys enter`) and needs a supervisor-held quiet window with idle claude, codex and agy heads of each persona; no window was requested (nothing raised). Cases not run, so no per-case result and no figure for them:
1. every persona with a live head sends with `--wake`; the answer names its path and the peer reads the mail (all four send paths: local-pushed, local-typed, local-next-tool-call, remote-recorded)
2. idle head of each drained CLI (claude, codex, agy) woken within the bound (default 20 s) with focus unchanged: the idle-wake bound
3. half-typed composer is not typed into (answer local-next-tool-call, composer-not-empty)
4. cross-machine send answers remote-recorded: also needs `FGOS_LIVE_HEADS_REMOTE_PEER` (no second machine named)
Also not run: `npm test` (not cheap or non-interfering enough for this measurement-only pass; this phase's footprint is a report).

## Verdict against the Verify line
Run and given a figure: status signals (all zero or empty, table above). Not run, with reason: three-time-of-day repeat and busy-head count (nothing to differ, no busyness signal), per-message loss and per-means counts (record holds 0 messages), live suite cases 1-4 (real-head typing needs a supervisor quiet window). No channel that never reaches an idle head and no wake past its bound is demonstrated, so no follow-up is proposed.

Follow-up needed for the rows to close: a supervisor-held quiet window to run the live suite; and an owner decision on whether to keep per-message history long enough to count loss (today messages are pruned, so loss cannot be measured after the fact).
