# Phase 05: Mail over the link

Capability: `code:implement`. Decisions D4, D10. Criteria 1 and 4 (mailbox half); serves `p-tkjj3x7y7f`.

## Inputs

- The mail facts in `plan.md`; main as it is after the mail rename, if that landed first; in `apps/fgos/src/wiring`: `mailbox_ingest.rs` (`verify`, `ingest`), `mailbox_remote.rs` (`send`,
  `sent_summary`), `mailbox_sync.rs` (`take_mail`); `packages/mailbox/contracts/remote.v1.json`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

0. First, in the core: ids of taken mail are kept as long as git may still bring the same mail (age limit plus clock margin), whatever `counters.maxKeys` says. One sending machine may hold 1,024;
   beyond that its link mail is answered `not-ready` and other machines are not affected. A machine that holds 4,096 has its own further git
   mail held, only its own cursors staying before it, as already happens for a body that cannot be judged; other machines are never held. A young
   id is never dropped. The stored format does not change. Measure a hook call on a full record against its 100 ms lock wait.
1. Sender: after `log.append` succeeds, `send` submits one `mail` item: the signed payload, the event's time, and the body when the
   payload holds only its hash. Whatever `submit` answers, `send` answers as today.
2. Receiver, `message_bus/mail.rs`: reuse `verify`, with the age taken from the signed `sentAt`. Also require that the signer is the
   machine the link proved, that this machine is the addressee, and that a separate body matches its hash and length. Mail dated further ahead than the clock margin
   answers `not-ready`.
3. Take it through `Record::ingest` with the cursor the record already has. Cross-machine mail switched off here, a record without a baseline, a busy lock or an unknown
   recipient answers `not-ready` and records nothing, so the git copy is judged as if the link did not exist.
4. Wake exactly as `take_mail` does, after the lock is released. Settlements stay events in git.
5. Answer `received` only when the record holds a message with that origin, new or old. A fresh refusal answers `refused` with its code; an id that was
   judged before and holds no message answers `already-judged`, which the sender shows as no answer yet.
6. The sender's side of the answer: keep `{id, machine, sentAt, receivedAt?}`, written when the item is submitted, in a small machine-local file under the mailbox runtime
   directory, at most 500 and 7 days. `fgos mailbox status` shows "received" for a send that has no settlement yet; a settlement
   always wins. `--json` gains `linkReceipts` over the last 100 submitted: submitted, answered, unanswered after 30 s, median and p99, where an
   unanswered mail counts as over any limit.
7. Tests: 100 by link and then the git ingest; a refused mail whose answer was lost; the switch off; one machine at its limit, by link and by git, while another still delivers both ways; link then git, git then link, both at once: one message; the cursor and the baseline never change; wrong machine,
   unconfirmed key, wrong body hash, stale; a wake only from a confirmed machine; a body kept by reference.

## Verify

`cargo test --locked -p fgos-mailbox -p fgos-mailbox-core`, `cargo test --locked -p fgos --bin fgos mailbox`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; git mail is unchanged.
