# Phase 08: The review reads on the claude seat and review-due is back

Rows: p-cl3rqf4sdb (claude seat refused every fgos read verb), p-pyzphtk4ru (review-due back to start-review).
Capability: `code:implement`. Phase 02 is on main; the owner answered A on q-47nia23qni (2026-12-20).

## Inputs

- `core/config-standard/runner.yaml`: invocation `claude-cli-bwrap` (`--allowedTools
  "Bash(cargo:*),Bash(node:*),Bash(npm test:*)"`), the seat default in `.fgos/config.yaml` (`claude-cli-bwrap`).
- The review brief (`watcher::REVIEW_BRIEF`, resolved by `QueryDefinitions`): the `fgos` verbs it runs.
- `.fgos/config.yaml` `watcher.actions.review-due: none` (protected config).
- Row evidence: unit-run-1796978737233-5fa78b0a and unit-run-1796979277581-17bcf522 (claim "This command requires
  approval").

## Footprint

`core/config-standard/runner.yaml`, `.fgos/config.yaml`, `changelog.d/261220-1401-review-seat-read-verbs.md`.

## Steps

1. Confirm from one recorded blocked run which invocation and args the review bound to; if it was not
   `claude-cli-bwrap`, apply step 2 to the invocation it was.
2. Per the owner's answer: add to that invocation's `--allowedTools` exactly the read verbs the brief runs (for
   example `Bash(fgos events:*)`, `Bash(fgos supervisor queue:*)`, `Bash(fgos supervisor plans:*)`,
   `Bash(fgos workflow records:*)`), no write verb. Run `fgos config check` (or the config validation the repo
   uses) after.
3. Set `watcher.actions.review-due: start-review` in `.fgos/config.yaml` through `fgos watcher tune` (from outside a
   cage, `fgos watcher tune --dir <project root> review-due --arm`-style; inside a cage `--dir` is refused and the
   cage fixes the project, so edit the worktree's `.fgos/config.yaml` and keep the `@fgos:why` line by hand), and
   commit the file.
4. Changelog fragment (`- Fixed:`).

## Land

Answered before phase 09's gate: merge into the plan branch and land with it. Answered after the plan land: run
on branch `orchestration-reacts-faster/p08` from main, verify as below, then `fgos land --branch
orchestration-reacts-faster/p08`. Answered C: the lead sets this phase `withdrawn`.

## Verify

`fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green; `fgos doctor` shows no new red for config. The behaviour proof is the live
review of criterion 12.

## Rollback

Revert the phase commit; on a live release, `fgos watcher tune actions.review-due=none`.
