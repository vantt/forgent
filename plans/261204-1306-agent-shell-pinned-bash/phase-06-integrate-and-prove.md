# Phase 6: Integrate, prove live per CLI, record, gate

Parked: branch agent-shell-pinned-bash/p06 (tip 14c7f8c037) is ready but its land needs `fgos git recover` (land-abandoned-writer-mismatch); main is red outside this plan (fgos-config authoring_equivalence, test/runner/loop.test.mjs wgi-8), so the final release check cannot go green; codex/agy live proof awaits the owner; lifts: supervisor (recover + land), q-t63b4m43wy

Capability: `code:test`. Wave 4, after phases 2-5. Criteria 2, 6 (live proofs), all criteria (closing check).

## Inputs

- Every phase report; `plan.md` acceptance criteria.
- `docs/platform/packaging-distribution/spec.md` "Lịch sử quyết định" (where the D1-D4 narrative goes, L5 q6);
  `changelog.d/README.md` (fragment scheme; the pin is user-visible).

## Files it may write

`reports/live-proof.md`, `reports/closing.md`, `docs/platform/packaging-distribution/spec.md`, one `changelog.d/`
fragment, and the scratch subtree `.fgos/runtime/tmp/agent-shell-live-proof/**` (untracked; the lead widens the
footprint for it before the run, because phase 1's worker could not create scratch projects inside a report-only
write scope). The live observations phase 1 left open (interpreter path and version, setting source and trust
posture, a control that shows the probe is sensitive to shell choice; for codex the account shell versus `$SHELL`,
for omp the embedded tool versus `!`) are recorded here; see `reports/agent-shell-traps.md` §6.

## Steps

1. Merge the phase branches into the integration worktree.
2. Live proof per CLI (Claude Code, codex, agy, omp; pi if pinned): in a scratch project under `.fgos/runtime/tmp/`,
   install the hook rows with `npm run fgos:dev -- doctor --fix --only <hook fix id>`, start the CLI with
   `SHELL=/usr/bin/zsh`, have its shell tool run `IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo $n`, and
   record the command, the CLI version and the output (`3`). For a fallback CLI, record the refusal and the fixed form's
   `3`. The CLIs are the systems under test here; remove the scratch projects and stop every process started.
3. Spec: one decision-history entry (D1-D4, the pin files per CLI, the doctor row, the fallback list, the reversal
   trigger from P7) and the settled facts in the owning subsection, through the documentation write door
   (`fgos doc locate`).
4. Changelog fragment: "agent shell tools in fgOS-wired projects run bash; doctor row `agent-shell-pinned`".
5. Closing report: each criterion with its evidence; named debt for criteria 7 and 8 as text for the secretary to
   open backlog rows (criterion 8 under p-ffz65fjo6u).
6. Host step: `fgos release check --worktree <integration worktree>`.

## Verify

`npm test` and `cargo test --workspace` green through the release check; `reports/live-proof.md` shows `3` for each
core CLI.

## Rollback

Revert the integration merge; phase commits revert independently.
