# Overlap ordering row p-5iq6tnsjdl: disposition

Disposition: **dropped**, citing decision D1 of discussion ds-yf3vnbidi6. The owner confirmed in chat on 2026-12-08 to keep D1
and drop the row. All commands below were run from the worktree at HEAD 3a0c45b5e7 (`git rev-parse HEAD`).

## What the row asked

The row (`plans/backlog/p-5iq6tnsjdl-*.md`, created 2026-11-26) asked that when a running plan's footprint widens onto another
active plan's paths, the system orders the two itself: the widened phase waits, then rebases. Its 2026-11-26 16:12 note added
that append-only files (CHANGELOG.md) and generated files (command-manifest.json) must not block a ready flip or a widen; only
a hot file with logic is ordered or refused. Check: `cat plans/backlog/p-5iq6tnsjdl-*.md`.

## What D1 settled, and when

Settled 2026-11-26 about 23:11 +07: owner chat ("dong y A, dung file nho"), then the owner answered q-gk3bt22wng "A. Warn only,
changelog fragments". D1: overlap between plans is a warning at `ready` and at admission, never a refusal; conflicts are met at
land; changelog entries become fragments under `changelog.d/`; generated skill surfaces join `land.regenerate`; the same-plan
wave rule and footprint write bound stay. Check: `grep -n "^| D1" plans/discussions/ds-yf3vnbidi6-plan-footprint-overlap/DISCUSSION.md`
(section 4); evidence rows 1-9 in section 3 of the same file. Commit `43460a2914` settled the discussion.

D1 answers the row's purpose by removing the wait: with no hold there is nothing to order, and the 16:12 note's concern (generated
and append-only files blocking) is met by fragments and regeneration instead of a file-kind rule.

## What delivered it (each rerunnable on main)

| Claim | Command | Result |
|---|---|---|
| The admission hold is retired | `git grep -n "held-footprint-overlap" HEAD -- . ':!plans'` | one hit, `docs/platform/supervision/spec.md`, in the sentence "The admission hold `held-footprint-overlap` is retired (L10)"; no code hit |
| Delivered by | `git log --oneline -S'held-footprint-overlap'` | `2b6d62f18f feat(supervision): advise on footprint overlaps without holding admission`, `d8a925ec5e docs(supervision): plans that share a path both run; overlap is a warning` |
| Plan check reports overlap as a warning | `grep -n "overlap" scripts/plan-contract-check.mjs`; `grep -n "warning" plans/261127-0143-widen-running-plan-footprint/reports/integration.md` | integration report: "It warns about footprint overlaps with plans 1224 and 1535. These are warnings by design." |
| Plan 261126-2318 integration evidence | `ls plans/261126-2318-plan-footprint-overlap-warns/reports/` | `integration.md` present |
| The widen verb exists | `grep -n "supervisor widen" docs/platform/supervision/spec.md`; `grep -n "'widen'" src/cli/command-registry.mjs` | verb `fgos supervisor widen`, store `.fgos/runtime/pending-widens/` (spec line 124); registry line 1664 |
| Changelog fragments exist | `ls changelog.d`; `git log --oneline -S'changelog.d' -- changelog.d/README.md` | README plus one fragment; introduced by `edb5c0b096 feat(release): assemble changelog fragments at release preparation` |
| `land.regenerate` covers the hot generated files | `git show HEAD:.fgos/config.yaml \| sed -n 365,390p` | `files:` lists `mutation-census.v1.json`, `command-routes.json`, `command-manifest.json`, `.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**` and more (globs delivered per `git log -S'land.regenerate.files'`, see supervision spec line 341) |

## Fresh count (D1's one number, re-measured)

D1 measured 353 merges since 2026-11-17: 38 conflicts, 37 on the mutation census, 3 on hand-written source, all before the
block was enforced.

Re-measure, merges on main's first-parent line since 2026-11-26 00:00, each replayed with `git merge-tree --write-tree --name-only
<parent1> <parent2>`:

```
for m in $(git rev-list --first-parent --merges --since='2026-11-26 00:00' HEAD); do
  git merge-tree --write-tree --name-only "$m^1" "$m^2"; done   # exit 1 = conflict, list files after the tree id
```

- 525 merges replayed, 0 replay errors (exit above 1), 7 with a conflict (1.3 percent).
- Conflicts by file: `packages/git/contracts/mutation-census.v1.json` 7 of 7. No other file conflicts. Zero on hand-written
  source, zero on `CHANGELOG.md`, zero on plan files.
- The 7 merges: 88ff2a7bdc (2026-11-27), 7c04d297ca (11-28), a7562c69be (11-29), c1a8834058 and 94df9e36c2 (12-02),
  78bf137ff4 (12-03), 58d082812c (12-07). (`git log -1 --format='%h %cs' <hash>`).
- The census is generated and is in `land.regenerate.files`, so the land door regenerates it rather than aborting. Reading: the
  replay is of refresh merges of main into branches, where a conflict on the census is resolved by regeneration.

Conclusion: conflicts on hand-written hot files are not frequent after D1 (0 in 525 merges, against 3 in about 70 before the
block). The row is not arguable on this evidence. Caveat carried from D1: replay measures merges that happened, not merges
avoided; with the hold gone nothing now keeps overlapping plans apart, so 0 is a direct measurement under the current regime.

## Way back

If the owner wants the row reopened: reopen p-5iq6tnsjdl with the count above as the baseline, and the trigger to watch is
hand-written-source conflicts rerun with the loop above over a later `--since` date. Phase 9 edits the row; this phase does not.
