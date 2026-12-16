# The `rows` threshold and the advice floor, measured

Date: 2026-12-16, at commit `b8dd007f5a`. Follows
[measure-rows-threshold.md](../../261210-1810-semantic-search-space/reports/measure-rows-threshold.md), which explains
the 72 labelled pairs, their tiers and the score.

## Result

- **Refuse at 0.956.** On the 72 labelled pairs it refuses 8 of the 20 tier 1 duplicates and 0 of the 42 distinct
  pairs. The earlier measure gave the same counts; this run repeats it independently.
- **Advise from 0.91, at most three rows.** Of the 12 tier 1 duplicates that 0.956 lets through, the advice names 9 or
  10, depending on which of the two rows is opened second. About half of new rows get advice, one row on average.

## What was measured

- **Score:** `nearest_rows` of `packages/agent-context-engine/rust`, the function the door calls, with the real model.
- **Corpus:** the 110 labelled rows as first filed, plus the 375 rows open today (26 are in both sets), 459 in all.
- **Rank:** for each labelled pair, where the second row stands among today's open rows when the first is asked, and the
  reverse. The earlier measure did not have this, and it decides whether a limit of three is enough.
- **Noise:** 193 of the 349 open rows that are in no labelled pair, each asked against the other open rows. The run was
  stopped there to save time. Rows were asked in file-name order, and the names start with random ids, so it is a fair
  sample, not a full count.

## Refusal, on the labelled pairs

| Threshold | Tier 1 duplicates refused (of 20) | Tier 2 (of 10) | Distinct refused (of 42) |
|---|---|---|---|
| 0.93 (before) | 12 | 3 | 10 |
| 0.95 | 8 | 1 | 2 |
| **0.956** | **8** | **0** | **0** |
| 0.96 | 7 | 0 | 0 |
| 0.97 | 7 | 0 | 0 |

In the 193 sampled rows, one would be refused at 0.956.

## Advice, between the floor and 0.956

"Found" is the number of duplicates let through that the advice names; two numbers are the two directions of asking.

| Floor | Rows shown | Tier 1 found (of 12) | Tier 2 found (of 10) | New rows that get advice | Rows named per new row |
|---|---|---|---|---|---|
| 0.84 (the rules floor) | 3 | 11 / 9 | 9 / 7 | 99% | 2.98 |
| 0.90 | 3 | 10 / 9 | 8 / 7 | 76% | 2.02 |
| 0.91 | 1 | 8 / 6 | 7 / 5 | 53% | 0.53 |
| **0.91** | **3** | **10 / 9** | **7 / 7** | **53%** | **1.06** |
| 0.91 | 5 | 10 / 10 | 7 / 7 | 53% | 1.30 |
| 0.92 | 3 | 7 / 7 | 5 / 5 | 28% | 0.46 |
| 0.93 | 3 | 4 / 4 | 3 / 3 | 12% | 0.17 |

Reading it:

- Below 0.91 the advice reaches three quarters or more of new rows and finds at most one more tier 1 duplicate.
  Advice that nearly every row gets is advice nobody reads.
- At 0.92 the noise halves, but three more tier 1 duplicates go unnamed.
- Three rows find more than one row does; five add at most one.

Two recorded duplicates stay out of reach at 0.91: p-7bpw76lws4 with p-qejablaj6w (0.890, rank 27 and 41) and
p-or42hivv6m with p-dkkodseo63 (0.876, rank 3 and 174). They share a cause, not wording.

## Limits

- The labelled rows are scored as first filed, but the open rows as they read today, with later notes.
- Two distinct pairs reached 0.963 and 0.964 in the earlier measure's second run, on later text, so 0.956 can still
  refuse a distinct row.
- The floor was chosen on the same pairs it is judged on; there is no second labelled set.

## Reproduce

[advice-floor/](advice-floor/) holds the three steps, run from the repository root with a scratch folder that has empty
`corpus/` and `proj/` folders:

1. `python3 make_corpus.py <scratch>` writes the corpus and `manifest.tsv`.
2. `harness.rs` is the `main.rs` of a scratch cargo package with a path dependency on
   `packages/agent-context-engine/rust`, started with this repository's `Cargo.lock`, and with `ORT_LIB_LOCATION` set to
   the folder `npm run ort:static` reports. Arguments: `<scratch> <model folder>`. It reads the ids to skip from
   `done.txt` (may be empty) and prints `asked, hit, score` lines; save them as `s1.tsv`. One question takes about four
   seconds on an idle machine.
3. `python3 analyze.py <scratch>` prints the tables. It also reads `s2.tsv`, a second part of an interrupted run.
