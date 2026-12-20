# Measure: candidate edges and signals for the backlog graph

Date: 2026-12-20, on main at `8ef39dbe6a`. Phase 03 of plan `261220-1731-backlog-meaning-graph`. Method and harness follow
[measure-advice-floor.md](../../261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md).
Every number below is printed by a script in [measure/](measure/); all tables together are in
[measure/tables.txt](measure/tables.txt).

## Result

1. **Implicit blocking dependencies are rare.** In a random sample of 60 open rows with no edge, 1 had a real blocking
   dependency the graph misses: 1.7% (95% interval 0.3% to 8.9%). The whole store declares only 8 `dependsOn` edges on
   487 rows, and 404 rows (83%) have no edge of any kind. **The judging pass of phase 08 is dropped** (bar: 10%).
2. **The open-row space misses "already done / same cause" cases, and a wide space finds them.** 19 of 60 sampled rows
   (32%) have a closed row or a plan that did this or shares its cause among the top three of a wide space (floor 0.91); 6 of them
   (10%) are "already done" outright. At a floor of 0.93 the wide space advises 28% of rows with 0.46 rows named per row
   (the open advice floor: 53% and 1.06), and still finds 10 of the 19. **The wide space of phase 07 is built** (bar: 3
   cases at no more noise than the advice floor); its starting floor is 0.93, to be measured there.
3. **Signals: ship two, not two others.** Ids named in the prose (precision 1.00 for "a real relation", 23 pairs) and a
   tight directed phrase ("Depends on", "Dependencies:", "needs <id>", "after <id>", 7 hits, 7 real relations, 6
   blocking) pass the 0.6 bar. A shared plan footprint (0.06) and siblings of one parent without order (0.40) do not.
   **Phase 05 ships `id-named` and `directed`; `footprint` and `siblings` are not shipped.**
4. **The embedding neighbours are a weak candidate list on their own.** Top 1: 37% real relations; top 3: 26%; top 5:
   17%. Precision rises with the score: 0.42 from 0.91, 0.56 from 0.92, 0.80 from 0.93 (10 pairs, small). Recall of
   declared `dependsOn` edges is low (table 1), but there are only 8 of them. Phase 06 should show related rows from a
   score floor of 0.92, not plain top-3.
5. **pkm `related` could not be measured, and has nothing to walk here.** See "pkm related" below; open point 7 stays
   open.

## What was measured

- **Corpus** (1,584 files, `measure/make_corpus.py`): the 486 open rows as they read on main, the 776 closed rows as
  they read the commit before they left `plans/backlog/`, and 322 `plans/*/plan.md` files. Six rows added to the store
  since the last checkpoint are not on main as files and are left out of the corpus (the facts of all 487 are in
  `measure/rows.json`).
- **Declared edges** (`measure/dump_edges.py`, through `fgos backlog show`): `dependsOn` 8, `parent` 39, `discoveredFrom`
  35, `mergedInto` 2.
- **Score:** `nearest_rows` of `packages/agent-context-engine/rust`, the function the door calls, real model
  (multilingual-e5-small), every open row asked against every other file (`measure/harness.rs`, about 50 minutes on four niced cores of a
  loaded machine). The ranks below count the files scored strictly higher inside the named set.
- **Labelled sample** (`measure/sample.py`, seed 261220): 60 of the 398 open rows with no declared edge at all, none
  pointing at them. For each, I read the row and every candidate pair: its 5 nearest open rows, its 3 nearest closed
  rows, its 3 nearest plans and every pair a deterministic signal names (`measure/review.py`); 88 pairs got a label
  other than N (`measure/labels.tsv`: R related, D duplicate, K or B one waits for the other, Xd the other row or plan
  already did this, Xc the other shares its cause or origin; every unlisted pair is N).

## 1. Recall of declared edges among the embedding neighbours

Rank of the other end of a declared edge among the nearest files for the row that declares it; "found" counts rank at
or below k, out of all edges (an end that is not in the set counts as not found there). Spaces: `open` is the `rows`
space as the door sees it today; `rows` adds the closed rows; `wide` adds the plan files.

| Edge (n) | Set | other end in the set | @1 | @3 | @5 | @10 |
|---|---|---|---|---|---|---|
| dependsOn (8) | open | 4 | 1 | 3 | 3 | 3 |
| | rows | 8 | 1 | 4 | 4 | 6 |
| | wide | 8 | 0 | 1 | 4 | 6 |
| parent (39) | open | 28 | 3 | 8 | 11 | 15 |
| | rows | 37 | 4 | 8 | 11 | 13 |
| | wide | 37 | 1 | 6 | 8 | 10 |
| discoveredFrom (35) | open | 8 | 2 | 5 | 5 | 7 |
| | rows | 29 | 6 | 13 | 14 | 15 |
| | wide | 29 | 4 | 10 | 12 | 13 |
| mergedInto (2) | all | 2 | 2 | 2 | 2 | 2 |

Reading it:

- Half of the `dependsOn` ends (4 of 8) and most `discoveredFrom` ends (27 of 35) are closed rows the open space cannot
  return. With closed rows in the set, 4 of 8 `dependsOn` ends are in the top 3 and 6 of 8 in the top 10.
- `dependsOn` has 8 edges: every figure above is a count of at most 8, not a rate to plan on. The ranks themselves are
  `6, 6, 3, 40, 1, 3, 2, 217` (rows).
- Plan files dilute the ranking (they outscore rows for the same topic), so `rows` is the better set for a candidate
  list; plans are better as an "already done" advice (section 5).
- A small inflation: the asked file holds its own declared edge in the frontmatter, so the other end's id sits in the
  asked text.

## 2. Implicit-dependency rate (60 labelled rows)

| | rows | share |
|---|---|---|
| a real blocking dependency on another open row, undeclared | 1 (`p-ond3qatb7k`: the gateway cluster row `p-i33nf2avje` waits for the bus choice this spike measures) | 1.7% (0.3% to 8.9%) |
| at least one real relation (any kind) among the 5 nearest open rows | 30 | 50% |
| at least one real relation named by a deterministic signal | 19 | 32% |
| either | 36 | 60% |
| a closed row or plan that did this or shares its cause, among the top 3 of the wide set | 19 | 32% |

Method limit: the label looks only at the candidates above, plus a cue-word pass over the prose of the 60 rows ("blocked
by", "depends on", "once/after <plan> lands", "until"; 6 rows had a cue, none named an open blocker). A dependency that
no neighbour, signal or cue shows is missed, so 1.7% is a floor of what a reader finds, and the 8.9% upper end is
still below the bar.

Outside the sample, the tight directed phrase finds two more undeclared blocking pairs among open rows
(`p-lwdpukgwhd` and `p-shtdt7wpfh` each "needs `p-djznnfrbbe`"); both are written in prose, neither as an edge.

## 3. pkm `related` against plain vector search (open point 7)

Not measured. pkm's `related` is a personalised PageRank over a vault's link graph, started from search hits. It is not
reachable from the `fgos-semantic-search` crate (only `Session` queries, in-force and findings are), and the `rows` space
declares one node type and **no edge type** (`.fgos/runtime/search-spaces/rows/backlog.yaml` as the harness wrote it:
`node_types: row` only), so there is no graph to walk: with no edges the walk returns the search hits. The answer for
this corpus is therefore plain vector search, and `related` becomes worth a second look only after typed edges exist and
are declared as an edge type of the `rows` space. Open point 7 stays open; this plan does not open pkm's graph tools.

## 4. Deterministic signals

Pairs `(A, B)`: "row A relates to row B", B any row id (open or closed). The prose is the body of the row file, so the
rendered frontmatter that repeats a declared edge never counts (a first run that read it showed 100% reach of the
declared edges, which was a loop, and is not used).

| Signal | pairs over all 486 open rows | precision, "a real relation" | precision, "blocking" | read on |
|---|---|---|---|---|
| `id-named` (an id in the prose) | 310 | **1.00** (23 of 23) | 0.00 | the 60-row sample |
| `directed` (loose: "waits for", "needs", "after", "requires" ... within 40 characters) | 16 | 0.94 (15 of 16) | 0.38 (6 of 16) | all 16 pairs, read by hand |
| `directed` tight ("Depends on", "Dependencies:", "needs", "after", "blocked by", an id right behind it) | 7 | **1.00** (7 of 7) | 0.86 (6 of 7) | all 7 hits |
| `footprint` (a shared path of plans that cite both rows, paths used by 10 or more plans dropped) | 277 | 0.06 (2 of 34) | 0.00 | the 60-row sample |
| `siblings` (same parent, no order) | 116 | 0.40 (8 of 20) | 0.00 | 20 pairs drawn with seed 261220 |

What each reaches of the declared edges (either direction, prose only): `id-named` 5 of 8 `dependsOn`, 29 of 39 `parent`,
14 of 35 `discoveredFrom`; `directed` 0 of 8 (the loose rule hit one `discoveredFrom`); `footprint` 8 of 39 `parent`, 2
of 35 `discoveredFrom`; `siblings` none by construction.

- The loose `directed` rule fails on "needs-missing", "needs investigation", "needs a small design": the tight rule
  drops them. Of the 6 blocking hits of the tight rule, 4 name a closed row (a historic dependency) and 2 name an open
  row.
- `footprint` is dominated by a few rows that cite many plans: one row alone produced 15 of the 34 sampled pairs, nearly
  all noise.
- `siblings` find a topic, never an order: the parent rows are umbrellas (`p-hfcsr32zyt` alone has 13 children).
- Legacy `deps: tsk-...` lines remain in the notes of 9 rows; they name retired ids and cannot become edges.

## 5. Wide space: cases the open space misses

Ranking inside closed rows and plan files only, at most 3 shown, a floor on the score, as in the advice-floor measure.
Cases are labelled pairs (Xd or Xc) among those shown, read on the 60-row sample; "open rows advised" counts all 486.

| Floor | open rows advised | rows named per row | sample rows advised | pairs shown | pairs a real case | precision | rows with a case (Xd, Xc, any) |
|---|---|---|---|---|---|---|---|
| 0.90 | 89% | 2.46 | 53 | 153 | 23 | 0.15 | 6, 15, 19 |
| 0.91 | 76% | 1.88 | 46 | 115 | 22 | 0.19 | 6, 15, 19 |
| 0.92 | 51% | 1.09 | 30 | 65 | 18 | 0.28 | 5, 13, 16 |
| **0.93** | **28%** | **0.46** | 16 | 28 | 12 | 0.43 | 4, 8, 10 |
| 0.94 | 13% | 0.16 | 10 | 17 | 9 | 0.53 | 4, 5, 7 |
| 0.95 | 6% | 0.06 | 5 | 6 | 5 | 0.83 | 2, 3, 4 |

Reference, the open-row advice floor (measure-advice-floor.md): 0.91, 53% of new rows advised, 1.06 rows named.
Examples of the six "already done": `p-99951b9e` (plans YAML slice A to C delivered exactly this), `p-ixrbglli5o` (plan
`261127-1003-h2-step2-core-write-door`), `p-oqs75qwyco` (plan `261124-1853-confinement-to-rust`), `p-uaodratg6d`,
`p-v7p5np5gsa`, `p-432hghaagj` (a closed row of the same defect). The open space returns none of them, by definition.

Limits: one labeller; the "same cause" label (Xc) is lenient, the "already done" label (Xd) is not (6 rows, 4 of them at
0.93 or above); only the top 3 closed rows and top 3 plans of each sampled row were read.

## 6. Embedding neighbours, by score (open rows, top 5 of the 60 sampled rows)

| Score floor | pairs | real relation (R, D, K, B) | precision | rows with any |
|---|---|---|---|---|
| none | 300 | 52 | 0.17 | 60 |
| 0.90 | 171 | 37 | 0.22 | 46 |
| 0.91 | 73 | 31 | 0.42 | 31 |
| 0.92 | 25 | 14 | 0.56 | 15 |
| 0.93 | 10 | 8 | 0.80 | 7 |
| 0.94 | 3 | 3 | 1.00 | 3 |

## 7. Baseline graph health (the numbers phase 09 prints)

From `measure/health.py`, through the door's answers, store of 2026-12-20:

| Number | Baseline |
|---|---|
| open rows | 487 |
| rows with no edge at all | 404 (83%) |
| ordering edges (`dependsOn` + `parent`) between open rows | 33 (8 `dependsOn`) |
| `ready` rows | 1 |
| `ready` rows with an open neighbour | 0 |
| proposed edges waiting / stale | 0 / 0 (the state does not exist before phase 02) |
| redundant ordering edges | 0 |

Phase 09 must define "open neighbour" as above: a `ready` row with any edge, in either direction, to an open row.

## Decisions the numbers make

- **Judging pass (phase 08): drop it.** Implicit-dependency rate 1.7%, upper end 8.9%, under the 10% bar. The sweep stays
  deterministic: `id-named` and tight `directed` candidates, proposed, plus embedding neighbours from 0.92 written as
  `related` only.
- **Wide space (phase 07): build it.** 19 sampled cases (6 "already done") against a bar of 3, and the noise at floor
  0.93 (28% of rows, 0.46 rows named) is under the open advice floor (53%, 1.06). Phase 07 measures the final floor
  (0.92 to 0.94) and ships it as an advisory in the `backlog add` answer, never a refusal.
- **Signal bar (phase 05): ship `id-named` and tight `directed`; do not ship `footprint` or `siblings`.** Phase 06: the
  related rows of the add answer come from `id-named` pairs plus embedding neighbours from 0.92, at most three.

## Limits

- One labeller, no second label set; the labels (`measure/labels.tsv`) are readable evidence, one line each for the
  non-obvious ones.
- Only 8 declared `dependsOn` edges exist, so recall of declared edges is anecdotal; the sample labels carry the
  numbers.
- The sample is rows with no declared edge. Rows that already have edges are not in it (they are 17% of rows).
- Scores are of the files as they read on 2026-12-20 (open rows with their later notes, closed rows as last filed).

## Reproduce

Run from the repository root with a scratch folder `S` that has an empty `corpus/` folder and an empty `proj/` folder.

1. `python3 measure/dump_edges.py S` (needs the installed `fgos`), then `python3 measure/make_corpus.py S`.
2. `measure/harness.rs` is the `main.rs` of a scratch cargo package with a path dependency on
   `packages/agent-context-engine/rust` (name `bmg-harness`, edition 2021, an empty `[workspace]`), this repository's
   `Cargo.lock`, its `rust-toolchain.toml`, and `ORT_LIB_LOCATION` set to the folder `npm run ort:static` reports. Run
   `bmg-harness S <model folder> > S/scores.tsv`; the first call builds the index of the 1,584 files (several minutes; a call
   made meanwhile answers "still indexing"), then about 5 s per question.
3. `python3 measure/signals.py S`, `python3 measure/sample.py S`, then `python3 measure/recall.py S`,
   `python3 measure/wide.py S`, `python3 measure/precision.py S`, `python3 measure/bands.py S`,
   `python3 measure/health.py S`. `review.py` and `sigpairs.py` print the reading sheets the labels came from.

`rows.json`, `manifest.tsv`, `sample.json`, `signals.json` and `labels.tsv` are kept in `measure/` so the sample and the
labels are fixed; `scores.tsv` (400,000 lines) is not kept, step 2 recreates it.
