# Phase 5: the `rows` threshold measured on the real backlog

Date: 2026-12-15. Plan `261210-1810-semantic-search-space`, phase 5 (decision SS-D9, criterion 11 `debt-ok`).

## Result

No single score separates backlog rows that are the same work from rows that are related but distinct. The two
classes overlap over almost their whole range, so the rule of step 3 (refuse every true duplicate, let at most one
distinct pair through) has no solution. **0.93 stays, marked provisional.** Criterion 11 is not met by a measured
value; the remainder is named debt (see "What would settle it").

## What was measured

- **The score.** `Session::query(Ask::Note(path), limit)` of crate `fgos-semantic-search`, space `rows`. It is the
  engine's cosine between two notes of the index: symmetric (every pair scored the same in both directions), 1.000
  for two rows with the same text, printed to three decimals. It is not the hybrid score of a text query, which is
  rescored relative to the best hit and to which no threshold applies.
- **What production compares.** `near_duplicate` in `apps/fgos/src/wiring/portfolio.rs` (at `32a532f7a1`) asks by
  note for the new row and refuses `near-duplicate` when the best open row scores `>=` the threshold. So the number
  measured here is the number production compares; the classes overlap in the measure itself, not because of a
  wrong score.
- **The text.** The whole row file (frontmatter and sections), as `RowFile` carries it (`store.rs` at
  `32a532f7a1`: `text` is the bytes of the file, mirrored under `plans/backlog/<file name>`). Profile and pack are
  the texts of `write_row_profile` and `ROW_PACK_TEXT` at that commit, without the `audit:` section.
- **Model.** The real one, `Xenova--multilingual-e5-small@761b726d...` under `~/.local/state/fgos/models/`; nothing
  was downloaded.
- **Corpus.** The 110 rows named in `rows-pairs.json`, open and closed, handed in as one `mirror` corpus. Closed
  rows no longer in the tree were read from git history. Two runs:
  - `first`: each row as first committed (as filed). This is the main run: it holds no later "merged into" or
    "duplicate of" note, and no text copied in from the duplicate at the merge.
  - `last`: each row as it is now, or as it was just before its file was deleted. A sensitivity check.
- **Crate built against.** Commit `c5b776332d` (last commit of `packages/semantic-search/rust`) plus phase 7's
  uncommitted additions in the working tree at the time (new `packs.rs`, edits in `lib.rs`, `session.rs`,
  `space.rs`); none of them touches the query path used here.

## The labelled set (`rows-pairs.json`)

72 pairs over 110 rows. The backlog does not hold 30 recorded duplicates; it holds 15. The tiers are kept apart.

| Class | Tier | Pairs | What puts a pair here |
|---|---|---|---|
| duplicate | `1-recorded` | 15 | A record says so: the row was dropped as a duplicate, merged into the other, or two rows were called near-duplicates by the plan that closed them. |
| duplicate | `1-same-title` | 5 | Two rows with different ids and the same title and body (a row filed twice, or re-issued under a new id). |
| duplicate | `2-same-cause` | 10 | Second tier, weaker: a row or plan says "same cause", "same failure", "same symptom", "superseded by", "folded into" or "landed in the same commit as". Same underlying fault, not always the same text. |
| distinct | `explicit` | 19 | A row or plan names the two together and keeps them apart ("not the same defect", "a different case", "related, not the same", "split out into", one row per platform, "Related:"). |
| distinct | `family` | 23 | Sibling rows written from one template for different targets (four "move X onto the record contract" rows, three "driving measure N has no source" rows, the HARDEN review follow-ups, the confined-head siblings). |

Tier 1 is 20 pairs, true duplicates in all 30 with tier 2, distinct 42. The distinct pairs are the hardest ones on
purpose (found from records and from a title and body word-overlap screen over all 1030 rows of the backlog and
its history), because they are the rows a threshold must let through.

Evidence for the recorded duplicates: the dropped rows' own closing notes (in git history of `plans/backlog/`),
`plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/cleanup-list.md` (the `merge-into` lines),
`plans/standing-orders.md`, `plans/261205-1653-stabilize-unit-runs-release-and-heads/plan.md`,
`plans/261204-1134-tiers-0-8-late-rows/phase-07-tests-leave-no-temp-dirs.md`,
`plans/261215-1038-land-ignored-collision-bounded/plan.md`,
`plans/reports/planner-261208-1813-confinement-live-after-rc.md`, `docs/platform/packaging-distribution/spec.md`.

## Distributions (run `first`, the main run)

| Class | Pairs | Min | Median | Max |
|---|---|---|---|---|
| duplicate, tier 1 (both) | 20 | 0.876 | 0.9375 | 1.000 |
| duplicate, `1-recorded` | 15 | 0.876 | 0.928 | 0.995 |
| duplicate, `1-same-title` | 5 | 0.978 | 0.992 | 1.000 |
| duplicate, `2-same-cause` | 10 | 0.888 | 0.9215 | 0.950 |
| duplicate, all tiers | 30 | 0.876 | 0.9295 | 1.000 |
| distinct, `explicit` | 19 | 0.890 | 0.922 | 0.948 |
| distinct, `family` | 23 | 0.869 | 0.913 | 0.955 |
| distinct, all | 42 | 0.869 | 0.919 | 0.955 |
| every other pair of the 110 rows (unlabelled) | 5923 | 0.769 | 0.853 | 0.938 |

**Overlap.** Distinct pairs span 0.869 to 0.955; tier 1 duplicates span 0.876 to 1.000. The band 0.876 to 0.955
holds 12 of the 20 tier 1 duplicates and 40 of the 42 distinct pairs. The medians are 0.018 apart. Only the eight
duplicates that are copies or near copies (0.959 and above) sit clear of every distinct pair.

Run `last` (sensitivity): tier 1 0.890 / 0.944 / 1.000, `1-recorded` 0.890 / 0.928 / 0.970, tier 2
0.900 / 0.9315 / 0.950, distinct 0.884 / 0.9195 / 0.964. The same picture; the distinct maximum is higher.

## What each threshold would do (run `first`)

Counts of pairs at or above the value, that is, pairs the door would refuse.

| Threshold | Tier 1 refused (of 20) | `1-recorded` (of 15) | Tier 2 (of 10) | Distinct refused (of 42) | Unlabelled at or above (of 5923) |
|---|---|---|---|---|---|
| 0.84 (the advise floor) | 20 | 15 | 10 | 42 | 4049 |
| 0.876 (catches every tier 1) | 20 | 15 | 10 | 40 | 1082 |
| 0.90 | 18 | 13 | 8 | 38 | 194 |
| 0.92 | 15 | 10 | 5 | 19 | 17 |
| **0.93 (current)** | 12 | 7 | 3 | 10 | 6 |
| 0.94 | 9 | 4 | 2 | 5 | 0 |
| 0.95 | 8 | 3 | 1 | 2 | 0 |
| 0.953 (one distinct pair through) | 8 | 3 | 0 | 1 | 0 |
| 0.956 (no distinct pair) | 8 | 3 | 0 | 0 | 0 |
| 0.96 | 7 | 2 | 0 | 0 | 0 |

Reading it against step 3:

- Refusing every true duplicate needs 0.876 or lower, which refuses 40 of 42 distinct pairs and about 18% of all
  other pairs. Unusable.
- Letting at most one distinct pair be refused needs 0.953 or higher, which catches 8 of 20 tier 1 duplicates:
  the copies only, and 3 of the 15 recorded ones.
- At the current 0.93 the door catches 12 of 20 tier 1 duplicates and would wrongly refuse 10 of the 42 hard
  distinct pairs, plus 6 unlabelled pairs of this corpus (the top one, 0.938, p-dkkodseo63 with
  p-lw2ozhscp5, is two different faults).

In run `last`, 0.953 to 0.96 still refuses two distinct pairs (0.963 and 0.964), and 0.97 refuses none while
catching 6 of 20.

## Every pair (run `first`)

Tier `1-recorded`: p-or42hivv6m/p-dkkodseo63 0.876, p-7bpw76lws4/p-qejablaj6w 0.890, p-aqrzttaszj/p-xzc4voe4zh
0.912, p-dtvtgigpcf/p-mle4cta4rt 0.912, p-dcntoale6b/p-gnx7adt4xt 0.916, p-bssnrehp7e/p-7eb9e65b 0.920,
p-v5on3imj3d/p-hrdctochba 0.926, p-uaodratg6d/p-255ethjzzt 0.928, p-lanlilkssr/p-w5meuxhkgy 0.933,
p-fb2xkcrnky/p-dlnzf4fqru 0.937, p-wrmq4pnasu/p-sozeraj6zq 0.938, p-rv6ulfgb2k/p-eldzmhlkl5 0.943,
p-msgissf743/p-olifa4mlty 0.959, p-44ykzsqy3b/p-6rkfzc5n6i 0.974, p-fkx5mdmt42/p-vnqtytfaes 0.995.

Tier `1-same-title`: wf-reopen-watch-measurements/p-ajh6wqjubq 0.978, wf-coding-cutover/p-62wxgseejr 0.989,
wf-physical-rename/p-oyp6kke6dh 0.992, wf-nested-frame-refund/p-dnmw63gtn6 0.994, p-5tprbf4be4/p-cquhwovrin 1.000.

Tier `2-same-cause`: p-23svpbx35t/p-3tokhhkr3t 0.888, p-sflqb47hog/p-764oahrzmy 0.899, p-mtqil2rpyy/p-b5jixi4mov
0.906, p-hp7nru5cwz/p-dcntoale6b 0.914, p-tpqddlbsk6/p-q2dn2cnzlq 0.919, p-ldgg5up76w/p-3jtwwzchjl 0.924,
p-xfydaawll4/p-fgi5l7xhzn 0.928, p-atqxw6gly4/p-3jtwwzchjl 0.931, p-uih4diqreo/p-kjljfqhh3h 0.944,
p-lerdf5mjjp/p-nl4upzcvyh 0.950.

Distinct `explicit`: p-3jtwwzchjl/p-njgws5wsex 0.890, p-mkhfs6wwbx/p-g3btj3bpqc 0.897, p-j3hk6ybfvs/p-uaodratg6d
0.903, p-ob4tkazsbg/p-po4nkcyzfq 0.905, p-q3vwjxfg6o/p-5l2evsjdew 0.912, p-fkx5mdmt42/p-764oahrzmy 0.918,
p-olifa4mlty/p-pbebee63t6 0.919, p-j3hk6ybfvs/p-255ethjzzt 0.920, p-ubm2sm2w6d/p-5hfbb6fdwk 0.922,
p-ubm2sm2w6d/p-egzfva5zkx 0.922, p-fkx5mdmt42/p-x6xff73pgh 0.922, p-5hfbb6fdwk/p-egzfva5zkx 0.923,
p-vqwpkam4be/p-wwegrs5c6e 0.927, p-eyasteoo6w/p-24dxhwq7zr 0.931, p-5dp7ira76a/p-lw2ozhscp5 0.932,
p-5iq6tnsjdl/p-lfsc4czpgh 0.933, p-2a3mlt6ufk/p-po4nkcyzfq 0.936, p-2a3mlt6ufk/p-ob4tkazsbg 0.947,
p-4vd4wcbl5d/p-t4tpvhqh7m 0.948.

Distinct `family`: p-nl4upzcvyh/p-uqanurjt42 0.869, p-etfeqaaz3c/p-gzi4phphm5 0.874, p-6aljlkph2p/p-3sy6timboa
0.903, p-hcwmgb6gkg/p-mvmu43qscr 0.903, p-lerdf5mjjp/p-b4bf2p4iv7 0.903, p-hwhkre752r/p-hcwmgb6gkg 0.904,
p-siokth5z3p/p-3xq25pxnbk 0.905, p-vjf66nirrr/p-zvc3iilh5w 0.905, p-3w52u3aw72/p-j34i2oxhkr 0.905,
p-w7xxmhttze/p-3sy6timboa 0.907, p-o4uzgelsb5/p-3sy6timboa 0.908, p-asahmbn2zs/p-2la4xozwby 0.913,
p-mlfz6seyx3/p-3xq25pxnbk 0.913, p-slkn4zybwm/p-opi2umm5iy 0.917, p-br2raf7juf/p-flmo3lbars 0.919,
p-zvc3iilh5w/p-mvmu43qscr 0.919, p-asahmbn2zs/p-radcgp44uv 0.925, p-3ha3yzzsdl/p-hwhkre752r 0.926,
p-5tpnkvzorq/p-fzuhplcgan 0.928, p-radcgp44uv/p-2la4xozwby 0.937, p-6aljlkph2p/p-w7xxmhttze 0.941,
p-o4uzgelsb5/p-w7xxmhttze 0.952, p-o4uzgelsb5/p-6aljlkph2p 0.955.

## Why the classes overlap

- Whole-row cosines of this model sit in a narrow band: the median of 5923 unlabelled pairs is 0.853 and 99% are
  at or below 0.91. A duplicate written by a second person in other words lands at 0.88 to 0.94, the same place as a
  sibling row written from the same template for another target.
- The rows the backlog itself records as duplicates were mostly merged for having one cause, not one text
  (median 0.928). Only refiled copies score clear of everything else.

## Limits of this measure

- 15 recorded duplicates, not 30; tier 2 is weaker evidence and is reported apart. Tier 1 alone already shows the
  overlap, so more pairs would not change the outcome.
- The distinct pairs were chosen to be hard; a random pair of rows is far lower (the unlabelled column).
- Labels come from records and from reading; one reader, no second label.
- The main run scores rows as first filed; the door scores a new row against open rows as they are that day. The
  `last` run bounds that difference.

## What would settle it (for the lead: named debt of criterion 11)

Not done here; each is an idea with its evidence, for the owner to pick.

- Raise the refusal to about 0.956 and keep the band below it as advice. Evidence: 0.956 refused no labelled
  distinct pair in run `first` (two in run `last`, 0.963 and 0.964; 0.97 refused none in both) and still stops
  the refiled copies; 0.93 today would wrongly refuse 10 of 42 hard distinct pairs. Cost: recorded same-cause
  duplicates pass as advice only.
- Score something narrower than the whole file (title and "Done when" only). Not measured.

## Deviations

- The harness and its two indexes are under `.fgos/runtime/tmp/rows-threshold/` in the worktree (git-ignored), not
  outside the repository tree: `/tmp` is over quota on this machine. The index was created under a scratch project
  root there (`project-first`, `project-last`), never under the worktree's own root.
- The harness rebuilds the row text itself (file bytes under `plans/backlog/<file name>`, the profile and pack
  texts of `32a532f7a1`) instead of linking `RowFile`: phase 4 was rewriting `store.rs` at the same time.
- Fewer than 30 recorded duplicates exist; see the tiers.

## Reproduce

In `.fgos/runtime/tmp/rows-threshold/`: `make_pairs.py` (writes `rows-pairs.json`), `make_corpus.py` (writes
`corpus-first/`, `corpus-last/`, `manifest.tsv` from git), `harness/` (a standalone cargo package with a path
dependency on `packages/semantic-search/rust`, feature `index`; argv: scratch project root, corpus directory,
manifest, pairs file, model directory; run with `ORT_LIB_LOCATION` set to the machine's static ONNX Runtime
folder), `scores-first.tsv` and `scores-last.tsv` (its output: `pair`, `all` and `top` lines). The harness only
opens the space and queries; it records no row and calls no write door.

## Hand-over

rows threshold: 0.93 | provisional
source: plans/261210-1810-semantic-search-space/reports/measure-rows-threshold.md
