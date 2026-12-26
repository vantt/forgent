# Phase 22: Law, specs and decisions

Capability: `code:implement`. Decisions: §6 "Thay quyết định cũ", approved with the discussion and named in Beyond the rule.

## Inputs
- `docs/platform/platform-foundations.md` (L3); `docs/platform/store/spec.md`; `docs/platform/message-bus/spec.md`;
  `docs/platform/{git,holder-lock,supervision,work-state,questions,human-gate,agent-mailbox,scheduler}/spec.md`;
  `docs/platform/governance.md#decision-scope-to-holder-table`; the write door in `core/skills/_shared/write-door.md`.

## Files
`docs/**`, `core/skills/**` and their generated copies, `changelog.d/261226-1756-store-fast-front.md`.

## Steps
1. Mint the decision id with `fgos identity mint d-adr`. Supersede L3 clause 1 and its name and `D-ADR0055`; never edit the old
   text in place.
2. Rewrite the store's spec around the ports, ledger declaration, SQLite, sync, pace, floors and conversion. Move what no longer
   holds to its decision history. Keep it within the document size limit by linking to contracts.
3. Change the message-bus spec: it carries events, including owner answers and approvals, only between confirmed machines; a
   machine that was off is served by any machine that holds the events.
4. Update the other specs where a lock, ledger or timing changed, `docs/reading-map.md`, and the recovery guide for a lost or
   damaged store file.
5. Regenerate `docs/decisions/index.md` with `fgos decision-index`, and the skills with their build.

## Verify
`fgos coding test run --base store-fast-front/plan` and `node --test test/store/old-name.test.mjs`. Pass: no broken link, every changed rule names its new decision.

## Rollback
Revert.
