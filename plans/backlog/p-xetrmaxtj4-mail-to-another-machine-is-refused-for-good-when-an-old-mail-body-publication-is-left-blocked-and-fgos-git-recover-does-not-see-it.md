---
id: p-xetrmaxtj4
title: Mail to another machine is refused for good when an old mail-body publication is left blocked, and fgos git recover does not see it
status: proposed
area: git
workType: bug
created: 2026-12-28
createdBy: supervisor:fgos-4hul@fg-server
---

# Why

On fg-server, 2026-12-28 about 13:35 (+07), release f99980d7, every `fgos mailbox send` to a head on fg-server2 was refused: `host-refused: not recorded: body-not-published: mail body ref update: ... blocking operation remote-2411895-1797705916731314810-3: publication-borrow-unavailable, retryable: false`. The id carries the instant 2026-12-20 01:45 (+07). `fgos git recover` answered `no interrupted Land, ScopedCommit, remote transfer or worktree operation`, and the same send was refused again with the same id. `fgos git status` does not list that operation among its six pendingOperations. The two machines have no other mail route, so a supervisor cannot reach the other machine and has to ask the owner.

# Done when

With a mail-body publication left unfinished by a dead writer, the next send either settles it or `fgos git recover` settles it and names it, and the mail is then recorded. `fgos git status` lists such a blocking operation. The refusal text names the command that clears it.

# Notes

Not proven: why it blocks now. `fgos mailbox status` showed five cross-machine mails received within 2 s, the latest 11 hours earlier, and release f99980d7 was activated at 13:14 the same day, so a change in that release is a candidate. The refusal is built in packages/git/rust/src/publication.rs near lines 309 and 323. Seen while handling help event 83b20c761ef9a2f5.
Seen again 2026-12-29 19:14 to 19:23 (+07) on fg-server, release 5ad2690fe5: the same operation id refused every mail of head:shaper-ds-manamp7ukt to fg-server2, before and after fgos git recover, which again named nothing to recover. fgos git status gave no answer in 60 s. Mail from fg-server2 to fg-server still arrived.
