# Plan 0833: every remaining unconfined step, in run order (lead, 2026-11-30 12:25 +07)

This is the one list the supervisor asked for (standing order 11:01). These steps need an unconfined shell on fg-server2. The lead seat sees no `~/.fgos/private` and cannot write `~/.fgos/config.yaml`. Run them top to bottom and append each outcome line to `reports/unconfined-steps-261130.md`. Then mail the lead, which runs the phase 12 writer unit and phase 13 (integration, the full gate, the closing report). Nothing after this list needs an unconfined shell, except the close-time worktree removal (step 14).

Phase 9 is on main as land commit `8a230fb22c`. Its commits are `fdd760f819`, `77e6959aa6`, `1f34681c75` and `73d835f954`. `77e6959aa6` alone is not enough.

## Phase 11: drop the global default executor's launch fields

1. Release and activate from main after plan 0840's phase 8 lands: `fgos release run`. Confirm the activation's commit has `8a230fb22c` as an ancestor (`git merge-base --is-ancestor 8a230fb22c <activated sha>`). If it does not, stop here.
2. Baseline, no writes. Save the output of each:
   - `fgos config check --json`
   - `fgos dispatch explain --for execute`
   - `fgos dispatch explain --for review`
   - `fgos dispatch explain --for code:implement`
   - `fgos dispatch explain --for code:review`
   - `fgos dispatch explain --for code:test`
   - `fgos dispatch explain --for advise`
3. Back up `~/.fgos/config.yaml` the same way as for phase 7, and record its sha256.
4. `fgos config unset runner.executor --global --acknowledge-comment-loss --reason "the default executor is mounted from the detected invocation"`
5. Re-run step 2. Pass condition:
   - The five capability bindings equal the baseline.
   - `explain --for execute` names the detected `claude-cli`.
   - `grep -n "^  executor:" ~/.fgos/config.yaml` prints nothing.
   - `config check` has no new finding.

   If a binding changed, or a capability used the old `--allowedTools` grants, copy the backup back, run `fgos config check`, and record the difference. Phase 13 then records it as a deviation on criterion 2.

## Phase 12: live proofs (budget: at most 3 gemini runs, including the lead's writer run)

6. `fgos dispatch explain --for classify`. Expect `gemini`, then `@gemini-lite` (mucdong), in the candidates. A flagship cell shows only `gemini`.
7. `fgos dispatch inspect`: record whether `gemini/tetnu` and `gemini-lite/mucdong` are still quarantined. Lead units at 04:26 UTC were refused with `provider-capacity.lease-conflict` on both.
8. Run this only if step 7 shows mucdong quarantined: `fgos dispatch probe-account --provider gemini --account mucdong --leg direct --record`. An `ok` lifts the quarantine through its door; never edit `state.json`. If it is not `ok`, skip steps 9 and 10. Phase 13 then records criteria 5 and 6 as debt with that outcome line.
9. `fgos dispatch probe-account --provider gemini --account mucdong --leg harness`. Record the outcome, model, `modelSource` (it must be a low-tier model) and verdict.
10. Mail the lead how much of the gemini budget is left. The lead then runs the phase 12 writer unit itself through `fgos run` (`agy-cli-bwrap`, `--new-project` check).

## Phase 13: re-reads after the last activation

11. Only if anything was activated after step 1: re-run `fgos config check --json`, `fgos dispatch explain --for review` and `fgos dispatch explain --for code:implement`.
12. Confirm `runner.providers` is still absent from `~/.fgos/config.yaml`. Phase 7 removed it, with a backup at `/var/tmp/r/global-config.yaml.bak-261130-1025`.
13. fg-server and design-lap (criterion 4, debt-ok): nothing to run unless a session on those machines is available. Otherwise the lead records it as named debt.

## At close

14. `fgos worktree remove --delivered-to main` for the worktrees the lead's closing report lists (phase 13).
