# Phase 09: Documents, the whole move end to end, closing gate

All criteria on the combined tree, 5 above all.

## Inputs

- The merged plan branch; the reports of phases 1 to 8; `core/skills/_shared/write-door.md`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. One test of the whole move in `packages/distribution/rust/tests/`: two projects with old timers, one release without `fgosd`; activate the
   new release in one, then in the other. Check one OS entry at the end, no gap over 120 s, the older project's timer untouched
   until its own turn, and after `uninstall` nothing of `fgosd` left.
2. Bring the documents to the built state: scheduler spec (who sends the pulse), supervision spec (pulse rows, Windows row, unit
   drift), packaging spec (timer section, release content, decision history: per-project timers replaced, D3), fgosd spec
   (measured budget). Correct the "OS timer" wording in the two dispatch config files, then regenerate.
3. Write the changelog fragment for users: one daemon per account, what changes on upgrade, `fgos daemon`, what doctor may ask.
4. Run `verify.regenerate.run`, then `fgos coding verify --base main` on the committed tree.
5. Run `fgos coding authority render --check`, `fgos coding authority check --diff main` and `node scripts/doc-health.mjs`.
6. Confirm the fgosd workflow is green on all three systems at the final commit; record the run id.
7. Run `fgos release check --worktree <path>`: `noNewRed` is the closing answer. Then `fgos land fgosd-machine-daemon/plan`.
8. Closing report: evidence per criterion; the three live proofs as named follow-ups owned by the supervisor, due 24 hours
   after the release is activated (12 needs a reboot of fg-server2, 13 a person at a Windows machine); the row for pulse
   cost. State that `p-kseqejvrjg` stays open.

## Verify

Steps 4 to 7 green, and every merge-provable criterion has its evidence in the closing report.

## Rollback

Before a release: revert the land commit. After one: see Risks and rollback in `plan.md`.
