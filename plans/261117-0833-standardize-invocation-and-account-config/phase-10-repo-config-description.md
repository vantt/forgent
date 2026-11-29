---
phase: 10
title: "Repo config: drop the stale xai description"
status: ready
capability: code:implement
---

# Phase 10: Repo config description

F12 of the discussion: `.fgos/config.yaml:135`, the `xai` executor description, still names the
`xai-vantt` profile and `providers.xai` in the user-level `config.json`, both removed shapes. It is the
only executor description in the file that does (checked 2026-11-29:
`git show HEAD:.fgos/config.yaml | grep -n description: | grep -iE "omp|vantt|providers|config.json"`).

## Inputs

- `.fgos/config.yaml` (the `runner.executors.xai.description` value and its doc lines)
- `core/config-standard/runner.yaml`, the standard `xai` executor entry, for the current wording of how xai runs
- `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` RUL102 (accounts come from `runner.llmAccounts`) and RUL105 (`credentialStore`)

## Files it may write

`.fgos/config.yaml` only.

## Steps

1. In the phase worktree, record `fgos config check --json` finding count as the baseline.
2. Replace the `xai` description with text that says what the executor is today: xai (Grok) through
   the omp CLI; the account comes from the lease over `runner.llmAccounts`, and the confined
   invocation reads its login through `credentialStore`; keep the still-true facts about
   `PI_CODING_AGENT_DIR`, `PI_CONFIG_DIR` under `/tmp` and omp using glob. Prefer
   `fgos config set runner.executors.xai.description "<text>" --reason "the profile and providers.xai shapes were removed"`
   from the worktree; where the unit sandbox cannot run it, edit the one scalar and keep its doc lines.
   If the standard's description already says the same, unset the key instead so the standard applies.
3. Re-read every executor description in the file against the standard's invocation ids and
   `runner.llmAccounts`; fix any other that names a removed shape (none expected).

## Verify

`rg -n "xai-vantt|providers\.xai|omp-gemini" .fgos/config.yaml` prints nothing; `fgos config check
--json` from the worktree has no more findings than the baseline.

## Rollback

Revert the phase's merge commit on main.
