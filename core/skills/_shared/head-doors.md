# A head's doors and their refusals

## Your grant

The head permission table is the one source of which verbs a persona has:
`packages/session-host/contracts/head-permissions.v1.json`, compiled into `packages/session-host/rust/src/permissions.rs`.
Read it when a skill and the table disagree. An `allow` row runs, an `ask` row files one owner question carrying the
exact argv, and a `deny` row is refused `argv-not-allowed`. A verb declared a read runs without a row of yours, except
the table's `closedReads` (refused `argv-not-allowed`, detail `read-not-granted:`, nothing asked); a read of
`cageReads`, or one no persona has a row for, runs in your own sandbox. The cage the same table gives you (which paths
your sandbox writes, the mailbox, peers) is `head_cage` in `permissions.rs`; local verbs run in your own sandbox
without the request socket.

## Lock refusals

A `lock-busy` refusal means the request is waiting on its ticket, not broken: read it with
`fgos ticket wait <id>` (a busy `session write`, and a land waiting for the merge slot at its start, wait
up to the 15-minute ceiling `BUSY_CEILING_MS`), or retry the same argv. A `lock-unavailable` refusal means the lock
cannot be taken at all: raise `fgos supervisor raise --kind coordination-help --ref <plan, discussion or head> --reason
"lock-unavailable <lock>: <reason and cause>"`. Neither is ever an owner question.

A `land` ticket mails you when it settles, so you may end your turn on it. A busy `session write` or `questions answer`
ticket sends no mail: keep `fgos ticket wait <id>` running until it settles.
