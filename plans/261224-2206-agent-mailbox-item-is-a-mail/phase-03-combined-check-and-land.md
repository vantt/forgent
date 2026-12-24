# Phase 03: Combined check and land

Capability: `code:review`. Runs on the plan branch after phases 1 and 2 are merged into it.

## Inputs

- `plan.md` of this directory, `domains/coding/AGENTS.md` (Pre-land verification).

## Files it may write

`plans/261224-2206-agent-mailbox-item-is-a-mail/**`; a generated file only through `verify.regenerate.run`.

## Steps

1. Rebase the plan branch onto main. For a conflict in `command-manifest.json` or `supervision.rs`, keep main's text and apply the noun again.
2. Search main's new commits for new uses of the old names, run the searches of criteria 1, 2 and 5 again and renew
   `reports/remaining-message-lines.md`.
3. An independent reviewer reads the diff for three things: no stored or signed name moved, no assertion weakened, and the safety paragraph
   of `frame.v1.txt` still holds every rule.
4. Regenerate, verify, closing gate and land, as the domain doctrine says.
5. Write the closing report in `reports/`, with the evidence of each criterion.

## Verify

`fgos coding verify --base main` passes, and `fgos release check --worktree <path>` answers `noNewRed`.

## Rollback

Revert the land commit; no stored data needs repair.
