# Live mail check (criterion 4)

Branch taken: **the mailbox route holds.** The fallback (owner question as the only route) is not needed.

- Argv: `fgos mailbox send --to lead:SUPERVISOR "head-rights live mail check, plan 261129-0800; no action needed"`
- Sender: `head:supervisor-forgent`, a confined claude head on fg-server2.
- Time: 2026-11-29 09:10 Asia/Saigon.
- Delivery answer: ok, recorded `3e808faa91b3a0fc` for the holder of `lead:SUPERVISOR` (claude-f6jt@fg-server2),
  path `local-next-tool-call`. Not refused.
- Receipt: `lead:SUPERVISOR` confirmed the message arrived in its session at 09:10 as mail `3e808faa91b3a0fc`.

The supervisor's own record of this check is
[supervisor-live-mail-check.md](supervisor-live-mail-check.md) (landed `b4b160c182`). So
`core/skills/fgos-supervisor/SKILL.md` keeps `fgos mailbox send --to lead:SUPERVISOR` as the route for refused work, with
the owner question as the fallback (branch `head-rights-small-fixes/p02`, `d8fb6c7710`).

The lead's own `mailbox send` to the secretary was refused earlier the same day with `caller-unknown`. That was a lead
head with no bound mailbox session, not the supervisor route this criterion tests.
