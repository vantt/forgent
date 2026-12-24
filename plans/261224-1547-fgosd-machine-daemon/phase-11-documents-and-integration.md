# Phase 11: Documents, the whole move end to end, closing gate

All criteria on the combined tree, 5 above all.

## Inputs

- The merged plan branch; the reports of the other phases; `core/skills/_shared/write-door.md`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. One test of the whole move in `packages/distribution/rust/tests/`: two projects with old timers, one release without `fgosd`; activate the
   new release in one, then in the other. Check one OS entry at the end, no 120 s without a pulse started or running, the older project's timer untouched
   until its own turn, and after `uninstall` nothing of `fgosd` left but the kept copy of the entries.
2. Bring the documents to the built state: scheduler spec (who sends the pulse), supervision spec (pulse rows, Windows row, unit
   drift), packaging spec (timer section, release content, decision history: per-project timers replaced, D3), fgosd spec
   (measured budget).
3. Write the changelog fragment for users: one daemon per account, what changes on upgrade, `fgos daemon`, what doctor may ask.
4. Run `verify.regenerate.run`, then `fgos coding verify --base main` on the committed tree.
5. Run `fgos coding authority render --check`, `fgos coding authority check --diff main` and `node scripts/doc-health.mjs`.
6. Confirm the fgosd workflow is green on all three systems at the final commit; record the run id.
7. Run `fgos release check --worktree <path>`: `noNewRed` is the closing answer. Then `fgos land fgosd-machine-daemon/plan`.
8. Closing report: evidence per criterion; the three live proofs as named follow-ups owned by the supervisor, due 24 hours
   after the release is activated (12 needs a reboot of fg-server2, 13 a person at a Windows machine); and
   `p-5hwg6mwj5z` as the open cause of slow pulses. State that `p-kseqejvrjg` stays open.

## Verify

Steps 4 to 7 green, and every merge-provable criterion has its evidence in the closing report.

## Rollback

Before a release: revert the land commit. After one: see Risks and rollback in `plan.md`.
