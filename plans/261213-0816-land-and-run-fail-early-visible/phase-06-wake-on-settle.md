# Phase 6: Wake the owning head on settle; retire the lead's polling rule

Status: ready (owner answered q-trjgk3ikyk A on 2026-12-13: the runner mails the owning head on settle). Capability:
code:implement. Criteria: 4, 5.

## Inputs
- `plan.md` "Decisions taken in planning": Wake from the runner, after the final ticket write.
- `src/session-host/head-request.mjs` `runTicket` as phase 3 left it (merge the trunk first).
- Prior art of the call shape: `mail_refused_question` in `packages/run-supervisor/rust/src/head_request.rs` and
  `MailboxNotifier` in `packages/supervision/rust/src/notify.rs` (read only).
- `docs/platform/agent-mailbox/spec.md` (who can receive: an independently started head; `wake` is the sender's
  permission; a busy recipient reads at its next checkpoint).
- `core/skills/fgos-lead/SKILL.md`: step 3 of the run loop (~:64-69) and the `--wait 50` mentions in the refusal table
  (~:94-99). This phase owns only those lines; the sibling plan `261213-0816-fast-lane-and-unblocking` edits other
  parts of the same file.

## Footprint
- `src/session-host/head-request.mjs`, `test/session-host/head-request.test.mjs`, `core/skills/fgos-lead/SKILL.md`

## Steps
1. `runTicket`: after the final `writeTicket`, run once, through the `exec` port, `[ticket.hostBin, 'mailbox', 'send',
   '--wake', '--to', 'head:<role folder>', '--', '<line>']` with a 10 s timeout, where `<line>` is
   `ticket <id> (<verb>) <state>[: <code>]; read it with fgos request result <id>`. Only the id, verb, state and code
   go into the line, never the host's message or stderr (untrusted-input rule). A non-zero exit, a timeout or a spawn
   error rewrites the ticket once more adding `wake: "refused:<code or exit>"`; state and result never change.
2. Test in `test/session-host/head-request.test.mjs`,
   `a settled ticket wakes its head once through mailbox send and a refused wake never changes the ticket state`
   (fake exec: one call with the exact argv for done and for failed; a failing send leaves `state` and adds `wake`).
3. Skill, step 3: replace the hold-the-turn paragraph with: read with `fgos request result <id> --wait <s>` (at most
   110; one status line every 10 s); after starting a run or land ticket you may end your turn, the runner mails you
   when it settles and you then read the ticket; a watcher wake that finds a ticket still running means read it again.
   Delete "Never end your turn", the 18-wait count and the park rule. Change the `--wait 50` mentions in the refusal
   table to `--wait 110`.
4. `npm run build:skills` is not run here: the land regenerates the skill copies.

## Carried over from the phase 3 review (`reports/lead-261213-2052-wave-1-reviews.md`)
5. When the host prints no JSON line (killed or crashed), a failed run ticket keeps the `unitRunId` its progress file
   held: `runTicket` reads it from `<id>.progress` before it deletes that file. Extend the phase 3 progress test.
6. A run that exits 11 with no outcome line on stdout settles with a code naming the cause (not a bare `exit-11`),
   proven by one case in the same test file.

## Verify
`node scripts/run-tests.mjs test/session-host/head-request.test.mjs` passes;
`rg -n "Never end your turn|18 waits" core/skills/fgos-lead/SKILL.md` prints nothing.

## Rollback
`git revert` the phase commit: no wake mail is sent and the polling rule returns.
