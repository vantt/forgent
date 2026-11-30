# F6 reproduction: why a lead is not reachable by mail

## Method

A scratch test in `apps/fgos/tests/mailbox_routes.rs` (not kept) ran `fgos hook mailbox --cli claude --event post-tool-use`
as a Claude head with `FGOS_HEAD_REQUEST_SOCKET` set to a listening unix socket, and counted connections on it.

- Run 1: the mailbox record (`.fgos/runtime/mailbox`) made unwritable (files 0400, dirs 0500), as a confined head
  without `mailbox: true` sees it. Identity directory empty, no snapshot.
- Run 2: same head, same socket, record writable again.

## Observed

| Run | hook exit | connections on the socket | hook-outcome file |
|-----|-----------|---------------------------|-------------------|
| 1, record unwritable | 0, empty stdout | **0** (no `session bind session`) | none (its own directory is read-only too) |
| 2, record writable | 0 | **1** (the bind is sent) | none |

## Cause

`shell::drive` takes the record hold (`Record::hold`, a write-lock open) before it sets `ShellOutcome.bound`. For a head
whose persona has `mailbox: false` (the lead) the hold fails, the call returns `Quiet::Record(..)`, and `bound` stays
`None`. `mailbox_hook` only calls `ensure_registered` (the `session bind session` request, with the mailbox name) when
`bound` is set. So the bind is never sent: Identity keeps the attempt's `worker` cli and no mailbox name, which is
what made `session type` answer `no-cli-profile` and `mailbox send` answer `unknown-name` for the lead of plan
261128-2236.

The name itself lives only in the record binding (`registry::register` allocates it against the record's other
names), so a head that cannot write the record has no name to send. A record binding for the lead can therefore
only be created by a writer outside the cage (the host).

## Fix

- The hook shell reports a confined head (env names the request socket) as bound, with no name, when it cannot take the
  record, so `session bind session` is sent with the cli profile.
- The host registers the head outside the cage through `register`, on the first mail verb that names it (`send` to an
  alias it holds, or its own `inbox` / `inbox --claim`), from the Identity entry's CLI session pid and start time, and
  writes the name it got into the entry's mailbox ids.
- Proofs, in `apps/fgos/tests/mailbox_routes.rs`: a confined hook that cannot take the record still asks its supervisor
  to bind the session; a host-registered confined head is reached by a role send and drained by its inbox claim.

## Final design

- Hook drain: when the record cannot be taken and the env names the request socket, the hook binds first (the host
  registers the mailbox name on that bind), then sends the forwarded `mailbox inbox --claim --json` through the same
  request door and writes the claimed text in the shape the local drain uses (post-tool-use `additionalContext`; a Stop
  block while mail is pending). The shell takes this as an optional `door`, so the store crate stays free of sockets.
- Every CLI: `identity_bind` records the verified agent pid and start time for every CLI, not only Claude, so
  `confined_head_of` registers codex, pi, agy and omp heads too (proof in `tests/head_request.rs`).
- Host registration reads the record first and skips the lock when the head is already bound; otherwise it waits the
  configured `lock_wait_ms`. Its short-name suffix is derived from the Identity CLI session name the way the Claude
  head adapter derives it.
- Mail can be lost through the door in one window (known debt): the host finishes a claim as soon as it has the text,
  so the hook waits for the answer only inside what is left of its own budget (less a margin), with no rotation
  retry, and the claim is taken at the hook's own checkpoint (a step's byte bound, or a Stop bounded the same way,
  with the block cap and its counter), through the same drain rules as the local hook. The host claim is not
  cancelled when the client gives up (lock contention, a late accept), so mail claimed then is not shown until its
  claim expires. The hook names the checkpoint on its forwarded claim; the supervisor strips it before the permission
  table decides the plain claim and hands it to the host child in `FGOS_MAILBOX_CLAIM_AT`, capped at half the reply
  limit (JSON escaping can double the frames). Mail beyond the bound stays unclaimed for the next hook.
- A confined head with nothing pending (read from the record it can see, no role-addressed mail waiting, no Stop
  count to reset) skips the socket round trip.
- Round trip, in `apps/fgos/tests/mailbox_routes.rs`: a lead with no writable record binds through the socket (a real
  `session bind session`), parks a host step with `supervisor raise`, the supervisor mails its role before the lead ran
  any mail verb, and the lead's next hook prints the text once.
