# Phase 02: Combined check and land

Capability: `code:review`. Runs on the plan branch after phase 1.

## Inputs

- `plan.md` of this directory, `domains/coding/AGENTS.md` (Pre-land verification).

## Files it may write

`plans/261224-2206-agent-mailbox-item-is-a-mail/**`; a generated file only through `verify.regenerate.run`.

## Steps

1. Rebase the plan branch onto main. On a conflict keep main's text and apply the noun again. If `deliver-typed-wake` landed, look for old names
   in the code it added: the build finds identifiers, the searches of criteria 1, 5 and 6 find text.
2. Renew `reports/remaining-message-lines.md` from the search of criterion 1.
3. An independent reviewer reads the diff for three things: no stored or signed name moved, no assertion weakened, and the safety paragraph of
   `frame.v1.txt` still holds every rule.
4. Regenerate, verify, closing gate and land, as the domain doctrine says.
5. Write the closing report in `reports/`: the evidence of each criterion, the named debt, and the branch `deliver-mail-rename` as delivered by this plan.

## Verify

`fgos coding verify --base main` passes in the worktree, and `fgos release check --worktree <path>` answers `noNewRed`.

## Rollback

Revert the land commit; no stored data needs repair.
