# Phase 01: Take the finished rename and close its gaps

Capability: `code:implement`. Serves criteria 1 to 9.

## Inputs

- `plan.md` of this directory: "The work that already exists", "Names that stay", Approach, Reality check.
- Commit `7bd5826c96` (branch `deliver-mail-rename`, on fg-server2 only). Read it; never move, change or delete that branch or its worktree.

## Files it may write

The footprint of phase 1 in `plan.md`.

## Steps

1. Ask `fgos supervisor queue` and git whether `deliver-mail-rename` landed or its owner answered. If it landed or is landing, stop and raise
   `coordination-help`. Otherwise cherry-pick `7bd5826c96` onto the plan branch, leaving out `plans/261224-2057-mailbox-item-is-a-mail/**` and its
   `changelog.d` file. If the commit cannot be reached, do the rename as the Approach says.
2. Review the taken commit against "Names that stay" and criterion 9: event types, signing domains, `KIND`, the key `messages` in both the
   serde attribute and the serializer, `fixtures/**` untouched, and the forged tags in `core/tests/frame.rs` and `store/tests/adapters.rs` attack `<mailbox-mail>`.
   Then look for the reverse error, another program's message called a mail, and restore it: `store/src/nudge.rs:108`, `store/src/adapters/mod.rs:238`,
   `store/tests/fixtures_contract.rs`, and in the mailbox spec lines 328, 649, 653 ("Anthropic Mails API"), 719, 726, 729, 778 and 878 of that commit.
3. `kind`: `remote.v1.json`, the comment of `KIND` and the `kind` row of the spec's envelope table say that the signed value is always the literal `message`,
   which the mailbox itself calls mail. `mailbox_routes.rs` asserts `payload["kind"] == "message"` in
   `a_send_to_a_session_on_another_machine_appends_one_signed_event_and_reports_recorded_not_delivered`. Remove the serde rename the commit put on `Kind::Mail`
   (`envelope.rs:12`) and its line in the spec's list of stored names (`:339`): nothing stores `Kind`, and the wire value never goes through it.
4. Wake line and leftovers: `store/tests/nudge.rs` asserts the literal text of `NUDGE_LINE` once; the quoted refusal in `forwarder.rs`; the digest comments in
   `keep.rs`; the help texts of criterion 6.
5. Documents the commit does not touch: the item in `identity/spec.md` (the signing prefix stays), `supervision/spec.md`, `session-host/spec.md` and
   `agent-coordination/vision.md`. In the mailbox spec, put back any dated decision row, dated measurement, quoted text or question 10 that the commit reworded, and
   give the table of names that stay its reasons. Add one dated decision row: the item is called mail (owner, 2026-12-24, `ds-tavwapf4xk` round 15),
   stored names kept.
6. Restore main's description of `mailbox.remote.bodyRef` in `mailbox.schema.yaml` and `mailbox.yaml`, and reword
   the "still takes a message" the commit left in `mailbox.remote.bodyLifetimeSec` in both.
7. `fgos coding authority render`; then the changelog file of this plan, one `- Changed:` entry: help, frames and reports call the item a mail, nothing stored
   changes, and `fgos doctor --fix` refreshes config comments that differ once every machine of the project runs the new release.
8. Write `reports/remaining-message-lines.md` in this plan's directory from the search of criterion 1 (the lead writes it if the seat cannot).

## Verify

`cargo test --locked -p fgos-mailbox-core -p fgos-mailbox -p fgos-session-host -p fgos-supervision`, `cargo test --locked -p fgos --test all mailbox_`,
`node scripts/run-tests.mjs test/config/committed-config-render.test.mjs`, then `fgos coding test run --base <branch point>`. Pass: all green, and the
searches of criteria 1, 2, 5, 6 and 8 answer as written there.

## Rollback

Revert the phase commits; no stored name or value differs.
