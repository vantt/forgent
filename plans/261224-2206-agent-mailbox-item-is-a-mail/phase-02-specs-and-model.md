# Phase 02: Specs, component model and changelog

Capability: `code:implement`. Serves criterion 6.

## Inputs

- `plan.md` of this directory: "Names that stay" and Non-goals.
- `docs/platform/agent-mailbox/spec.md`; the texts phase 1 writes are fixed by its steps 3 and 4 (tag `<mailbox-mail>`, wake line).

## Files it may write

The footprint of phase 2 in `plan.md`.

## Steps

1. `docs/platform/agent-mailbox/spec.md`: the current text says mail for the item, the term row "Message" becomes "Mail", and the frame example,
   the section names and the wake line match phase 1. Leave dated decision rows, dated measurements, file names and quoted text
   as they were written, and other programs' messages too.
2. In the same spec, where the cross-machine payload and the record are described, add the table "Names that stay" with its reasons and one
   sentence: a new name must say mail. Add a dated row to the spec's decision history: the item is called mail (owner, 2026-12-24,
   `ds-tavwapf4xk` round 15), stored names kept.
3. The uses that mean the item in `docs/platform/identity/spec.md` (the signing prefix itself stays), `docs/platform/supervision/spec.md` (the
   digest), `docs/platform/session-host/spec.md`, `docs/platform/agent-coordination/vision.md`, and the hand-written line of
   `docs/platform/README.md`.
4. `packages/component-authority/model/components.yaml`, component `agent-mailbox`: `meaning`, `summary` and the exception reason. Then
   `fgos coding authority render` rewrites the generated views; never edit those by hand.
5. `changelog.d/261224-2206-agent-mailbox-item-is-a-mail.md`: one `- Changed:` entry. It says that the mailbox now calls its item a mail in
   help, frames and reports, that nothing stored changes, and that `fgos doctor --fix` refreshes config comments that differ.

## Verify

`fgos coding authority check`, `fgos coding plan check plans/261224-2206-agent-mailbox-item-is-a-mail`, and
`fgos coding test run --base <branch point>`: green. `git grep -n -i message -- docs/platform/agent-mailbox/spec.md` leaves only the kept
names, dated or quoted text, and other programs' messages; the reviewer reads that list.

## Rollback

Revert the phase commit.
