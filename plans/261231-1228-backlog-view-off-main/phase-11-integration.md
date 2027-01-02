# Integration and the corpus proof

Capability: `code:test`. Criteria 8 and 15 of [plan.md](plan.md), and every other criterion once on the merged tree.

## Inputs

- The plan branch with phases 1 to 10 merged. `verify.regenerate.run` and `verify` in `.fgos/config.yaml`.
- The row files of `plans/backlog/` and `plans/backlog-archive/` as they are on main that day.

## Files it may write

The footprint of phase 11 in `plan.md`: reports and generated files. A defect goes back to the phase that owns the file.

## Steps

1. Merge main into the plan branch and run `verify.regenerate.run`; commit what it changed.
2. Search the whole tree for what must be gone: `rg -n 'backlog checkpoint|backlog_checkpoint|work-item-checkpoint' apps packages core domains .agents plugins docs/platform AGENTS.md`. Only decision history in the specs may remain; list each line in `reports/integration.md`.
3. Corpus proof, in a scratch clone with its own store, never in the project's: `backlog import --text`, compare every row, then `backlog print` into the scratch origin. Record the number of rows, `unmatched` (must be 0), the number of lowered headings, the time and the store's growth.
   Do it twice: with one row broken on purpose before the copy, and one after the first print. Each time that row is named, its file is unchanged and all others are printed. Aim at about a minute; use a compiled binary, not a build inside the loop.
4. Run the wrong-status test and a close from inside a head's window on the merged tree.
5. Rollback rehearsal in the scratch clone, step by step as Risks and rollback says, with a live widen and a row edited after going back, **before** an old checkpoint runs; then forward again, where that edit must be named and not printed over. Confirm with the release of `base` the rows, texts and footprint it shows.
6. Run every command named in the acceptance criteria; write its result beside the criterion in `reports/integration.md`. Independent test targets run side by side as far as the machine's build seats allow.
7. The lead runs the pre-land verify, lands, opens the live-proof row for criteria 14 and 19 (due 24 hours after activation, owner `supervisor`) and writes the closing report before setting the plan `done`.

## Verify

```bash
fgos ticket coding verify --base main --worktree <path>
```

Pass: `passed`, and `reports/integration.md` has a result for every criterion except 14 and 19.

## Rollback

Do not land; the plan branch stays.
