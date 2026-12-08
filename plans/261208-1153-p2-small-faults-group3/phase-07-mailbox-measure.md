# Phase 7: Mailbox latency, loss and the live suite: measured

Rows: p-whvn2fgyep (measure half) and p-6rkfzc5n6i. Capability: `code:review` (measurement, no source edit).
Criterion 7 (debt-ok). Owning proof: the report; the live suite is the existing owning proof of the four send paths
and the idle wake.

## Inputs
- `docs/platform/agent-mailbox/spec.md` section 9 (the signals `fgos mailbox status` reports) and the V4 live-suite
  paragraph; `fgos mailbox status` (read-only, creates nothing).
- `test/live/mailbox-heads.live.mjs` (header lists the cases, env switches and what it refuses to do);
  `plans/261125-2313-head-communication-agent-to-agent/reports/integration.md` (what the first run did not prove).
- `packages/observe/rust/src/sources/` (read only: it has no mailbox source, so the row's intended Observe evidence does
  not exist; the status counters are used instead and the report says so).

## Footprint
`plans/261208-1153-p2-small-faults-group3/reports/mailbox-measure.md`.

## Steps
1. Before any change, read `fgos mailbox status` on the machine and record recorded-to-offered latency per tier,
   offers per message, queue depth and oldest age, offered-never-answered, nudge outcomes (sent by channel, failed,
   fell back) and heads with mail and no drain. Repeat at three times of day; note how many heads were busy.
2. Loss: for every message recorded in a one-day window, count those with no `offered` and no recorded disposition
   (TTL notice, refusal). Per delivery means (pushed, typed, next tool call, remote recorded).
3. Ask the supervisor for a quiet window (host step: coordination-help) and run
   `FGOS_LIVE_HEADS=1 node --test test/live/mailbox-heads.live.mjs` with idle claude, codex and agy heads of each
   persona (plus `FGOS_LIVE_HEADS_REMOTE_PEER` if a second machine is up); then `npm test` on a machine whose HOME is
   writable. Run only when no head is busy; the suite skips a busy recipient by name and the report lists each skip.
4. Write the report: the numbers, the cases that passed, the cases skipped and why. If a cause is proven (a channel
   that never reaches an idle head, a wake past its bound), write it as a proposed follow-up with its numbers; do not
   build it here (RUL104; owner chooses).

## Verify
The report holds numbers per delivery means and the live suite's per-case result. Pass: each acceptance statement of
rows p-6rkfzc5n6i and p-whvn2fgyep that was run has a figure, and each one not run says why.

## Rollback
Delete the report.
