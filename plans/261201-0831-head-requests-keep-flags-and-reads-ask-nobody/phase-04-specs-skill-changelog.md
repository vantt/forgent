# Phase 4: Specs, lead skill, changelog

Capability: `code:implement` (doctrine). Wave 2, after phases 1-3.

## Inputs

- The merged behaviour of phases 1-3 and their reports.
- `docs/platform/run-supervisor/spec.md` (head request frames), `docs/platform/session-host/spec.md` (permission
  table, `read` rows), `docs/platform/agent-mailbox/spec.md` (list output).
- `core/skills/fgos-lead/SKILL.md` (what a lead does when it needs an override run).
- `changelog.d/README.md` for the fragment scheme. Documentation write door: find the unit with `fgos doc locate`
  and grow it; no new document.

## Files it may write

`docs/platform/run-supervisor/spec.md`, `docs/platform/session-host/spec.md`, `docs/platform/agent-mailbox/spec.md`,
`core/skills/fgos-lead/SKILL.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`,
`changelog.d/261201-0831-head-request-flags-and-reads.md`.

## Steps

1. State in each spec, in the section that already describes the behaviour: frames carry the listed flags or refuse
   `flag-not-forwarded:<flag>`, `--override`/`--account` are the owner's argv; a read row the caller lacks answers
   `read-not-granted`; `mailbox list` prints roles.
2. In the lead skill, where an override run is mentioned, say the lead puts the exact argv into its one owner
   request per plan (standing order 2026-11-30 11:01); it never sends `--override` through its socket.
3. Run `npm run build:skills` to regenerate the skill surfaces; never edit them by hand.
4. Write the changelog fragment (user-visible: new refusal codes, list column).

## Verify

`npm run build:skills` leaves no diff after the commit; the doc checks of `npm test` pass. Pass condition:
criterion 7 holds.

## Rollback

Revert the phase's merge commit.
