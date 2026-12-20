# Phase 03: Measure candidates and signals

Row: p-ma642qgxb6. Capability: `docs:write`. Decisions: D1, D4; discussion open points 3, 4, 7.

## Inputs

- Method and harness to reuse: `plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md`
  and its `reports/advice-floor/` (`make_corpus.py`, `harness.rs` calling `nearest_rows`, `analyze.py`).
- The store through the door only: `fgos backlog show <id>`, `fgos backlog query order`, the row files
  `plans/backlog/*.md`.
- pkm's `related` tool through `semantic-search` if reachable on this machine; if not, say so and measure plain vector
  search only (open point 7 then stays open, named in the report).

## Footprint

`plans/261220-1731-backlog-meaning-graph/reports/measure-candidates.md`,
`plans/261220-1731-backlog-meaning-graph/reports/measure/**` (scripts and small raw output).

## Steps

1. Build the corpus: every row (open and closed) with its text and declared `dependsOn` and `parent` edges.
2. Recall@1/3/5/10 of declared `dependsOn` edges: for each edge, the rank of the other row among the source's nearest
   rows (open rows only, as the `rows` space sees them), and separately among all rows (the wide corpus).
3. Implicit-dependency rate: label a random sample of 60 open rows with no edge (read both rows; record the label and
   one line of why); count how many have a real blocking dependency the graph misses.
4. pkm `related` against plain vector search on the same pairs (open point 7).
5. Each deterministic signal's coverage and precision against declared edges and the labelled sample: id named in
   text, directed phrase, shared footprint path (from plans citing the rows), same parent without order.
6. Cause-level duplicates and "already done" rows: how many labelled cases the open-row space misses and a wide space
   would find (open point 4).
7. Baseline graph-health numbers (the ones phase 09 prints), computed by script from the door's answers.
8. Write `measure-candidates.md`: result first, then tables, then the three decisions the numbers make under D4:
   - **Judging pass (phase 08):** run the one inline judging pass only if the implicit-dependency rate is at least 10%
     of the sample; else drop it and say so.
   - **Wide space (phase 07):** build it only if it finds at least 3 labelled cases the open-row space misses, at a
     noise level no worse than the measured advice floor; else phase 07 records debt.
   - **Signal bar (phase 05):** ship a signal only at precision 0.6 or above on this set.

## Verify

The report exists with the tables of acceptance criterion 5 and the three decisions; each number names the script that
produced it under `reports/measure/`. Pass: a stranger reruns one script and gets the same table.

## Rollback

Delete the report files; nothing else is written.
