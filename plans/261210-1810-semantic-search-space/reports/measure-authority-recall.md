# Measure: authority locate recall, text against pkm v0.9.0 per-entry units

Phase 1 of plan `261210-1810-semantic-search-space`. Measured 2026-12-15 (Asia/Saigon) on the plan's integration
worktree. Gold set: `authority-gold.json` beside this file.

## Conclusion

**Keep `p-peokivdmox`.** The rule (phase 1 step 7): keep when hybrid top-3 on component sentences beats text top-3 by
at least 10 points.

| 70 component sentences | top-3 | top-10 |
|---|---|---|
| text, `fgos authority locate` as shipped | 26/70 = 37.1% | 35/70 = 50.0% |
| hybrid, pkm `v0.9.0`, granularity `unit` | 44/70 = 62.9% | 52/70 = 74.3% |
| difference | **+25.7 points** | +24.3 points |

| 24 contract and door sentences | top-3 | top-10 |
|---|---|---|
| text, `fgos authority locate` as shipped (the number phase 7 must not go below) | 9/24 = 37.5% | 12/24 = 50.0% |
| hybrid: these rows are not in the indexed corpus, so the number is the text one under a merge that leaves their places alone, and lower under any merge that puts components above them (see "What the merge does") | 9/24 = 37.5% down to 0/24 | 12/24 = 50.0% down to 11/24 = 45.8% |

Three facts qualify the "keep" and phase 7 must read them:

1. **The gain is in the freshly written sentences, not in the harvested ones.** Harvested (35): text 28.6% / 34.3%,
   hybrid 31.4% / 51.4% (top-3 +2.8 points, top-10 +17.1). Fresh (35): text 45.7% / 65.7%, hybrid 94.3% / 97.1%.
   The harvested sentences are the terse "New thing" cells of real Authority maps (a change, not a description of an
   owner); neither method reads them well. The fresh ones were written by the measurer as plain descriptions of what
   an owner does, which is the wording meaning search is good at. The rule is met on the whole set and on the fresh
   half; on the harvested half alone it is not (+2.8).
2. **No score separates a right hit from a wrong one**, so the `authority` threshold cannot do the job the plan gives
   it (see "Threshold input").
3. **How the two lists are merged decides most of the result** (see "What the merge does"): the merge that keeps
   every contract and door row in place delivers +10.0 points on components, not +25.7.

## Method

- **Gold set**: 94 sentences, each with the kind and id it should find. 70 expect a component, 24 a contract or door
  (9 contracts, 15 doors). 47 harvested, 47 fresh.
  - Harvested, by a fixed rule and not by hand: plans `plans/2612{05..15}-*/plan.md`, section "Authority map", rows
    whose "Model row" cell names exactly one existing row; the first sentence per distinct row in plan order
    (35 components, 12 contracts and doors). The expected row is the planner's own assignment.
  - Fresh: 35 component and 12 contract/door sentences written before the first run and not changed after it; two
    are Vietnamese.
  - The harvested text is untrusted and appears in the JSON file only. This report names sentences by gold id.
- **Model**: both tools read the same model, the one on main at `e40cf6d761` (52 components, 177 contracts, 85
  doors). The scratch vault's `components.yaml` is byte-equal to it.
- **Text baseline**: the activated `fgos 0.2.0`, `fgos authority locate <sentence> --json --limit 1000`, run with the
  main checkout as cwd; the rank is the place of the expected kind and id in the one list of all three kinds. A
  second figure counts component rows only (like for like with pkm, which holds components only).
- **Hybrid**: pkm `0.9.0` at `8a4cefd1`, the binary of the host step "pin and cache". A vault holding a copy of
  `components.yaml` only; profile `vault.formats: [md, yaml]`, `vault.types: [{path: "components.yaml", type:
  component}]`, `packs: [authority]`; pack type `component` with `units: [{in: entry, id: id}]`. Model: the one
  `fgos doc locate` uses, `Xenova/multilingual-e5-small@761b726d` in the machine model folder
  `~/.local/state/fgos/models` (`fgos_distribution::store::machine_model_root`), reached through a `models` link in
  the scratch `PKM_HOME`; nothing was downloaded. Query: `pkm VAULT search <sentence> --mode hybrid --granularity
  unit --limit 60`, and the same with `--mode semantic` for the scores. The index held 88 chunks for 52 entries, all
  embedded, no failures.
- **Driver**: one Node script reads the JSON and passes each sentence as one argv element to both tools (no shell).
  Scripts and raw results: `.fgos/runtime/tmp/authority-recall/scripts/` and `results.json` (untracked).

## Recall

### Component sentences (70)

| method | top-3 | top-10 | not in the list at all |
|---|---|---|---|
| text, all three kinds in one list (as shipped) | 26/70 = 37.1% | 35/70 = 50.0% | 27 |
| text, component rows only | 32/70 = 45.7% | 40/70 = 57.1% | 27 |
| pkm hybrid, unit | 44/70 = 62.9% | 52/70 = 74.3% | 0 |
| pkm semantic only, unit | 38/70 = 54.3% | 54/70 = 77.1% | 0 |

| split | text top-3 / top-10 | hybrid top-3 / top-10 |
|---|---|---|
| harvested (35) | 10/35 = 28.6% / 12/35 = 34.3% | 11/35 = 31.4% / 18/35 = 51.4% |
| fresh (35) | 16/35 = 45.7% / 23/35 = 65.7% | 33/35 = 94.3% / 34/35 = 97.1% |

- Rank 1: text 15 of 70, hybrid 30 of 70. Hybrid top-5: 50 of 70. Worst hybrid rank: 41 of 52.
- Top-3 wins and losses: 22 sentences are in the top 3 only under hybrid, 4 only under text (g04, g18, g31, g32:
  text found them at rank 1, 1, 1 and 3; hybrid at 4, 4, 5 and 7).
- Text finds nothing for 27 component sentences (no word of the sentence is in the row's name, aliases or
  meaning); pkm always returns all 52 rows, so it never "misses", it only ranks low.
- Where text matched the name or an alias (8 sentences), hybrid has 6 in the top 3: exact names are not a
  guaranteed hit by meaning, which is why the merge keeps text's name matches.

### Contract and door sentences (24)

| method | top-3 | top-10 | not in the list at all |
|---|---|---|---|
| text (as shipped) | 9/24 = 37.5% | 12/24 = 50.0% | 6 |
| harvested (12) | 1/12 = 8.3% | 4/12 = 33.3% | 5 |
| fresh (12) | 8/12 = 66.7% | 8/12 = 66.7% | 1 |

Component rows already take places above them today: in the text top 3 of these 24 sentences, the median is 1
component row (0 to 3).

### What the merge does (simulated from the two lists; phase 7 builds the real one)

Phase 7 step 3 fixes that contract and door rows keep their place and that a component found by meaning appears. Two
readings of that were simulated on the measured lists:

| merge | component top-3 / top-10 | contract and door top-3 / top-10 |
|---|---|---|
| text as shipped (baseline) | 37.1% / 50.0% | 37.5% / 50.0% |
| "slots": contract and door rows keep their absolute places; the places text gave to components are refilled, components found by both in pkm order first, then text-only; meaning-only components are appended after the text list | 33/70 = 47.1% / 37/70 = 52.9% | 9/24 = 37.5% / 12/24 = 50.0% (unchanged by construction) |
| "meaning first, 1 row": pkm's first component goes on top, the text list follows | 37/70 = 52.9% / 42/70 = 60.0% | 9/24 = 37.5% / 11/24 = 45.8% |
| "meaning first, 2 rows" | 42/70 = 60.0% / 46/70 = 65.7% | 8/24 = 33.3% / 11/24 = 45.8% |
| "meaning first, 3 rows" | 44/70 = 62.9% / 50/70 = 71.4% | 0/24 = 0.0% / 11/24 = 45.8% |

The full +25.7 points on components needs three component rows above everything, which empties the contract and door
top 3. The merge that cannot hurt contracts and doors ("slots") keeps +10.0 points. One row on top keeps +15.8 and
costs one contract/door sentence at top-10 and none at top-3. Phase 7's Verify ("contract and door top-3 not below
phase 1's text number", 37.5%) excludes "meaning first" with 2 or 3 rows.

## Threshold input

- **pkm returns every unit on every query**: 52 results for each of the 188 queries (`--limit 60`). Without a cut,
  a "component found only by meaning" is every component.
- **Hybrid score** is relative to the best row of the same query (the first row is 1.0 or close): top score when the
  expected row is first, 0.962 to 1.0 (median 1.0); when the expected row is outside the top 3, 0.92 to 1.0 (median
  0.977); on contract/door sentences, where every component is a wrong answer, 0.952 to 1.0 (median 0.984). A
  nonsense query scored 0.969. It says how far a row is from the first row, never whether the first row is right.
- **Semantic score** (cosine of `multilingual-e5-small`) lies in one narrow band for everything: first row when it
  is the expected one, 0.826 to 0.890 (median 0.857); first row when it is a wrong one, 0.805 to 0.895 (median
  0.840); first row on contract/door sentences, 0.816 to 0.874 (median 0.852); score of the expected row, 0.795 to
  0.890 (median 0.838).

  | semantic threshold on the first row | component sentences passing | of those, first row is the expected one | contract/door sentences passing (a wrong component passes) |
  |---|---|---|---|
  | 0.82 | 66/70 | 29/66 | 23/24 |
  | 0.84 | 45/70 | 24/45 | 17/24 |
  | 0.85 | 31/70 | 21/31 | 15/24 |
  | 0.86 | 18/70 | 12/18 | 7/24 |
  | 0.87 | 7/70 | 4/7 | 1/24 |
  | 0.88 | 5/70 | 2/5 | 0/24 |

  No value keeps the right hits and drops the wrong ones.
- **What a hybrid score cut amounts to** is a rank cut:

  | hybrid score cut | rows kept per query (median) | expected component kept (of 70) | kept and in top 3 |
  |---|---|---|---|
  | 0.50 | 52 | 65 | 44 |
  | 0.90 | 5 | 50 | 44 |
  | 0.93 | 3 | 47 | 43 |
  | 0.95 | 2 | 36 | 36 |
  | 0.97 | 1 | 33 | 33 |

- **Suggested input for space `authority`**: `threshold: 0.93`, marked `provisional`, on the hybrid score. It keeps
  a median of 3 component rows per query and 43 of the 44 top-3 hits. It is a list-length cut, not a relevance gate;
  what protects contract and door rows is the merge rule (how many meaning rows may go above them), not this number.

## Short entries and whole-note hits (phase 7 reads this)

- **Real model**: 0 whole-note hits in 188 queries; every one of the 9,776 returned rows carried a unit id and
  `span.kind: entry`. The shortest component entry is 532 characters of YAML (`secrets`), so no real entry is under pkm's
  50-character floor today. The longest entries are split into several chunks (`work-item` 10, `runner` 8,
  `host-surface` 7); pkm still returns one row per entry.
- **Entry under 50 characters** (probe vault, a 33-character entry `tiny` among three long ones): the entry is a
  unit in the graph (`pkm VAULT unit tiny` returns it) but gets no chunk in the search index, so search can never
  return it. Asking for its exact words gives 0 results in `fulltext` mode and, in `hybrid` and `semantic`, the
  other rows ranked as if relevant (first row score 1.0). There is no "not found": a short row is silently
  replaced by wrong rows.
- **Whole-note hits** come from text outside every entry. The probe file's leading comment line (71 characters)
  became its own chunk with an empty span; a hit on it comes back with no `span` at all (no unit id), and it also
  showed up as a filler row in unrelated queries (rank 1 or 2). `components.yaml` has no such text today; a header
  comment of 50 characters or more would create one. Phase 7's "drop whole-note hits" is needed and sufficient:
  dropping rows without `span.unit` removes them.
- **A vault under a git-ignored path is indexed as empty, silently.** pkm's search index honours the `.gitignore`
  of the enclosing repository (`pkm-vault` `SearchRules.respect_gitignore`, default true; `pkm-core`
  `SearchOptions::selection` gives no way to turn it off or to set the rescue patterns). The first scratch vault,
  under `.fgos/runtime/tmp/` (ignored by this repository), built a graph with 52 units and a search index with 0
  notes; every search answered `count: 0` with exit 0 for two minutes, and `index sync` said `text: excluded`.
  `vault.include` in the profile did not help (it is the note scope, not the rescue list). For phase 7:
  `packages/component-authority/model/` is tracked, and `.fgos/authority/model/` (the default `authority.modelDir`)
  is not ignored in this repository, but a project that ignores `.fgos/` would get an empty `authority` space with
  no error. The host should treat "index ready and zero notes" as not usable and say so.
- **The first call on a cold index can be refused.** In 4 of 6 cold starts the first `search` call, made while the
  worker was creating the index, exited 1 with `pkm_not_ready`, state `broken` ("database is locked", once "the
  file is not a pkm search index"); the same call 2 s later succeeded. Phase 7's bounded wait must retry on that
  answer and not report a broken index.

## Timings and size

Machine: i7-13700F, 24 threads, load average 13 to 17 during the measure (other agents' cargo builds), CPU embedding.

| measure | value |
|---|---|
| cold, nothing on disk, to the first non-empty answer (graph index build + search index build + query), 3 runs | 5.0 s, 13.7 s, 15.5 s |
| of which graph index build (`pkm VAULT index build`) | 1.1 s and 11.2 s in the two runs timed (pkm's own figure for an earlier run: 7.3 s total, parse 0.25 s) |
| second query, index warm, new process | 0.74 s, 0.80 s, 1.26 s |
| warm query over the gold set (188 calls, each a new process that loads the model) | median 0.77 s, min 0.70 s, max 2.8 s |
| text baseline, `fgos authority locate` | 0.05 s per call |
| search index directory (`search.db` and its files, 88 chunks) | 2,605,499 bytes (2.6 MB) |
| graph index directory (`graph.db`) | 471,040 bytes (0.5 MB) |

The cold time moves with machine load, not with the corpus (one 75 KB file). The 0.77 s per warm call is mostly
process start and model load; a host that keeps the search open inside one command pays it once per `fgos` call
all the same, so `authority locate` goes from about 0.05 s to about 0.8 s, and to 5 to 15 s on the first call in a
checkout.

**Each checkout builds its own doc-locate index.** Of this machine's 26 linked worktrees plus the main checkout,
`.fgos/runtime/doc-locate/` exists in two: the main checkout (419 MB) and
`forgent-worktrees/261124-1026-harden-side` (386 MB), each with its own `graph.db`, `profile.yaml`, `search/` and
`worker.log`. Nothing is shared between checkouts; only the model folder is machine-wide.

## Deviations from the phase file

- The scratch vault is not under `.fgos/runtime/tmp/authority-recall/` but in the session's temporary directory
  (`/tmp/claude-1000/s/168942091124/scratchpad/authority-recall-vault`, and `authority-recall-probe` beside it),
  because a vault under a git-ignored path is indexed as empty (above). The profile, pack, pkm data folders, graph
  databases, scripts and results are under `.fgos/runtime/tmp/authority-recall/` as planned. Rollback therefore
  names those two extra directories.
- The gold set has 94 sentences instead of the minimum 40, because the harvest rule (first sentence per distinct
  row) was applied whole rather than sampled by hand.
- The text baseline was run with `--limit 1000` instead of `--limit 10`, to record ranks beyond 10; top-3 and top-10
  are read from the rank and are the same as with `--limit 10`.
- A first run was discarded: phase 8 committed new model rows to the worktree while it ran, so the text tool and
  the vault read different models. The reported run pins both to the model on main.

## Per sentence

Rank is 1-based; `miss` means the expected row is not in the list. "text rank (of total)" is the place among all
three kinds, with the list length in brackets.

| gold | source | expected | text rank (of total) | text matched on | text rank, components only | pkm hybrid rank | pkm semantic rank | slots merge | hybrid top unit (score) | semantic top (score) | semantic score of expected |
|---|---|---|---|---|---|---|---|---|---|---|---|
| g01 | harvested | component `run-supervisor` | miss (28) | - | miss | 13 | 33 | 40 | `work-item` (0.984) | `work-item` (0.85) | 0.803 |
| g02 | harvested | component `host-runtime` | miss (10) | - | miss | 26 | 21 | 35 | `learning-docs-registry` (0.977) | `learning-docs-registry` (0.84) | 0.818 |
| g03 | harvested | component `runner` | miss (22) | - | miss | 5 | 3 | 25 | `observe` (0.969) | `host-surface` (0.825) | 0.825 |
| g04 | harvested | component `agent-mailbox` | 1 (18) | meaning | 1 | 4 | 10 | 2 | `session-host` (1) | `session-host` (0.839) | 0.811 |
| g05 | harvested | component `workflow` | 2 (36) | canonical | 2 | 1 | 1 | 1 | `workflow` (1) | `workflow` (0.876) | 0.876 |
| g06 | harvested | contract `domain-registry/definition-load` | miss (35) | - | n/a | n/a | n/a | miss | `workflow` (0.969) | `workflow` (0.874) | n/a |
| g07 | harvested | component `supervision` | miss (11) | - | miss | 3 | 2 | 14 | `packaging-distribution` (0.969) | `workflow` (0.826) | 0.821 |
| g08 | harvested | component `run-result` | 7 (53) | meaning | 3 | 12 | 1 | 7 | `learning-docs-registry` (0.954) | `run-result` (0.827) | 0.827 |
| g09 | harvested | component `platform-foundations` | miss (7) | - | miss | 35 | 34 | 40 | `packaging-distribution` (0.955) | `work-item` (0.834) | 0.801 |
| g10 | harvested | component `process` | miss (7) | - | miss | 14 | 18 | 21 | `learning-docs-registry` (0.977) | `learning-docs-registry` (0.84) | 0.82 |
| g11 | harvested | component `holder-lock` | miss (37) | - | miss | 27 | 18 | 61 | `work-item` (0.961) | `process` (0.824) | 0.803 |
| g12 | harvested | component `packaging-distribution` | miss (22) | - | miss | 4 | 7 | 26 | `host-surface` (0.977) | `config` (0.831) | 0.827 |
| g13 | harvested | component `agent-confinement` | miss (57) | - | miss | 13 | 15 | 69 | `seat-binding` (0.984) | `seat-binding` (0.863) | 0.836 |
| g14 | harvested | contract `run-supervisor/head-request.v1` | 10 (26) | meaning | n/a | n/a | n/a | 10 | `session-host` (0.969) | `supervision` (0.827) | n/a |
| g15 | harvested | component `execution-core` | miss (14) | - | miss | 23 | 10 | 37 | `runner` (0.992) | `runner` (0.821) | 0.801 |
| g16 | harvested | component `executor-model` | miss (54) | - | miss | 12 | 17 | 63 | `seat-binding` (0.992) | `seat-binding` (0.84) | 0.821 |
| g17 | harvested | component `git` | miss (104) | - | miss | 28 | 25 | 127 | `host-surface` (1) | `host-surface` (0.83) | 0.803 |
| g18 | harvested | component `config` | 1 (50) | canonical | 1 | 4 | 3 | 2 | `dispatch-transport` (0.992) | `runner` (0.844) | 0.84 |
| g19 | harvested | door `execution-doctor-judgments` | 7 (13) | meaning | n/a | n/a | n/a | 7 | `packaging-distribution` (0.984) | `seat-binding` (0.837) | n/a |
| g20 | harvested | component `session-host` | miss (32) | - | miss | 32 | 22 | 62 | `runner` (0.969) | `runner` (0.812) | 0.795 |
| g21 | harvested | component `host-surface` | miss (17) | - | miss | 2 | 5 | 19 | `work-item` (0.976) | `identity` (0.828) | 0.822 |
| g22 | harvested | door `packaging-doctor-judgments` | miss (52) | - | n/a | n/a | n/a | miss | `packaging-distribution` (1) | `packaging-distribution` (0.829) | n/a |
| g23 | harvested | component `component-authority` | 22 (87) | meaning | 11 | 9 | 13 | 6 | `agent-context-engine` (1) | `agent-context-engine` (0.884) | 0.854 |
| g24 | harvested | component `event-store` | 3 (31) | meaning | 3 | 2 | 2 | 2 | `component-authority` (0.993) | `component-authority` (0.809) | 0.8 |
| g25 | harvested | component `agent-start-context` | miss (12) | - | miss | 3 | 8 | 14 | `work-item` (0.984) | `work-item` (0.862) | 0.839 |
| g26 | harvested | contract `work-item/backlog-item.schema.v2` | 26 (65) | meaning | n/a | n/a | n/a | 26 | `work-item` (0.992) | `session-host` (0.855) | n/a |
| g27 | harvested | contract `resource-referee/resource-referee.v1` | miss (3) | - | n/a | n/a | n/a | miss | `supervision` (0.992) | `supervision` (0.851) | n/a |
| g28 | harvested | component `resource-referee` | 17 (70) | meaning | 9 | 38 | 36 | 20 | `supervision` (1) | `supervision` (0.883) | 0.832 |
| g29 | harvested | component `write-door` | 23 (87) | meaning | 16 | 20 | 34 | 14 | `work-item` (0.959) | `host-surface` (0.841) | 0.808 |
| g30 | harvested | component `questions` | miss (10) | - | miss | 1 | 3 | 11 | `questions` (0.984) | `runner` (0.832) | 0.829 |
| g31 | harvested | component `identity` | 1 (54) | canonical | 1 | 5 | 5 | 13 | `work-item` (0.972) | `work-item` (0.821) | 0.809 |
| g32 | harvested | component `agent-protocol` | 3 (27) | meaning | 1 | 7 | 27 | 3 | `work-item` (0.961) | `host-surface` (0.821) | 0.796 |
| g33 | harvested | component `session-rotation` | miss (12) | - | miss | 41 | 28 | 51 | `session-host` (0.946) | `human-gate` (0.831) | 0.806 |
| g34 | harvested | component `observe` | miss (18) | - | miss | 12 | 6 | 27 | `runner` (0.92) | `questions` (0.805) | 0.796 |
| g35 | harvested | component `seat-binding` | miss (150) | - | miss | 13 | 9 | 160 | `documentation` (0.991) | `learning-docs-registry` (0.86) | 0.847 |
| g36 | harvested | contract `session-host/head-permissions.v1` | miss (60) | - | n/a | n/a | n/a | miss | `questions` (0.993) | `questions` (0.832) | n/a |
| g37 | harvested | contract `run-result/unit-summary.read.v3` | 3 (55) | meaning | n/a | n/a | n/a | 3 | `execution-core` (0.984) | `runner` (0.869) | n/a |
| g38 | harvested | component `coding-domain` | 1 (221) | meaning | 1 | 1 | 1 | 1 | `coding-domain` (1) | `coding-domain` (0.862) | 0.862 |
| g39 | harvested | component `domain-registry-loader` | 1 (48) | canonical | 1 | 1 | 1 | 1 | `domain-registry-loader` (1) | `domain-registry-loader` (0.863) | 0.863 |
| g40 | harvested | component `convention` | 1 (33) | canonical | 1 | 1 | 1 | 1 | `convention` (1) | `convention` (0.889) | 0.889 |
| g41 | harvested | component `work-item` | 1 (56) | canonical | 1 | 2 | 1 | 1 | `host-surface` (0.992) | `work-item` (0.89) | 0.89 |
| g42 | harvested | door `doctor-readiness-registry` | 6 (39) | meaning | n/a | n/a | n/a | 6 | `document-identity` (0.992) | `document-identity` (0.867) | n/a |
| g43 | harvested | component `documentation` | 8 (66) | meaning | 4 | 17 | 9 | 12 | `document-identity` (1) | `document-identity` (0.895) | 0.856 |
| g44 | harvested | component `agent-context-engine` | miss (30) | - | miss | 3 | 6 | 33 | `packaging-distribution` (0.941) | `host-surface` (0.859) | 0.849 |
| g45 | harvested | contract `supervision/plan-vocabulary.v1` | miss (14) | - | n/a | n/a | n/a | miss | `supervision` (0.984) | `supervision` (0.858) | n/a |
| g46 | harvested | door `verb-manifest-projection` | 51 (51) | meaning | n/a | n/a | n/a | 51 | `run-supervisor` (0.984) | `supervision` (0.856) | n/a |
| g47 | harvested | door `release-source-payload-selection` | 50 (65) | meaning | n/a | n/a | n/a | 50 | `questions` (0.984) | `host-surface` (0.848) | n/a |
| g48 | fresh | component `durable-file` | 15 (188) | meaning | 3 | 1 | 2 | 13 | `durable-file` (0.992) | `work-item` (0.847) | 0.843 |
| g49 | fresh | component `canonical-json` | 7 (162) | meaning | 2 | 1 | 1 | 6 | `canonical-json` (1) | `canonical-json` (0.847) | 0.847 |
| g50 | fresh | component `yaml-document` | 35 (201) | meaning | 11 | 1 | 1 | 2 | `yaml-document` (1) | `yaml-document` (0.852) | 0.852 |
| g51 | fresh | component `write-scope` | 2 (178) | meaning | 2 | 1 | 1 | 1 | `write-scope` (1) | `write-scope` (0.862) | 0.862 |
| g52 | fresh | component `graph` | miss (4) | - | miss | 1 | 1 | 5 | `graph` (1) | `graph` (0.857) | 0.857 |
| g53 | fresh | component `secrets` | 4 (24) | meaning | 4 | 1 | 1 | 1 | `secrets` (1) | `secrets` (0.859) | 0.859 |
| g54 | fresh | component `fgos-gateway` | 1 (4) | meaning | 1 | 1 | 1 | 1 | `fgos-gateway` (1) | `fgos-gateway` (0.853) | 0.853 |
| g55 | fresh | component `terminal-control` | 1 (8) | meaning | 1 | 1 | 1 | 1 | `terminal-control` (1) | `terminal-control` (0.834) | 0.834 |
| g56 | fresh | component `session-host` | 2 (64) | meaning | 2 | 1 | 1 | 1 | `session-host` (1) | `session-host` (0.852) | 0.852 |
| g57 | fresh | component `session-rotation` | 9 (47) | meaning | 8 | 1 | 1 | 1 | `session-rotation` (0.992) | `session-rotation` (0.836) | 0.836 |
| g58 | fresh | component `agent-mailbox` | 1 (85) | meaning | 1 | 1 | 1 | 1 | `agent-mailbox` (1) | `agent-mailbox` (0.84) | 0.84 |
| g59 | fresh | component `agent-protocol` | 2 (51) | meaning | 2 | 1 | 1 | 1 | `agent-protocol` (1) | `agent-protocol` (0.863) | 0.863 |
| g60 | fresh | component `launch-gate` | miss (11) | - | miss | 2 | 8 | 13 | `work-item` (0.97) | `agent-confinement` (0.818) | 0.808 |
| g61 | fresh | component `containment-port` | 3 (33) | meaning | 3 | 2 | 4 | 2 | `run-supervisor` (0.992) | `run-supervisor` (0.841) | 0.833 |
| g62 | fresh | component `process` | 1 (66) | canonical | 1 | 1 | 1 | 1 | `process` (1) | `process` (0.856) | 0.856 |
| g63 | fresh | component `run-supervisor` | miss (18) | - | miss | 1 | 1 | 19 | `run-supervisor` (1) | `run-supervisor` (0.838) | 0.838 |
| g64 | fresh | component `seat-binding` | 1 (30) | meaning | 1 | 2 | 3 | 3 | `executor-model` (0.992) | `executor-model` (0.848) | 0.839 |
| g65 | fresh | component `executor-model` | 2 (57) | meaning | 2 | 3 | 6 | 3 | `agent-protocol` (0.965) | `agent-protocol` (0.847) | 0.838 |
| g66 | fresh | component `dispatch-transport` | miss (22) | - | miss | 2 | 8 | 23 | `agent-confinement` (0.961) | `supervision` (0.848) | 0.837 |
| g67 | fresh | component `agent-confinement` | 16 (86) | meaning | 7 | 1 | 2 | 1 | `agent-confinement` (0.977) | `write-door` (0.852) | 0.852 |
| g68 | fresh | component `human-gate` | 3 (20) | meaning | 3 | 1 | 1 | 1 | `human-gate` (1) | `human-gate` (0.826) | 0.826 |
| g69 | fresh | component `questions` | 1 (14) | alias | 1 | 1 | 1 | 1 | `questions` (1) | `questions` (0.862) | 0.862 |
| g70 | fresh | component `convention` | 50 (216) | meaning | 7 | 3 | 14 | 46 | `agent-context-engine` (0.942) | `executor-model` (0.832) | 0.823 |
| g71 | fresh | component `config` | 1 (45) | meaning | 1 | 1 | 6 | 1 | `config` (0.962) | `workflow` (0.836) | 0.823 |
| g72 | fresh | component `identity` | miss (27) | - | miss | 1 | 1 | 28 | `identity` (1) | `identity` (0.852) | 0.852 |
| g73 | fresh | component `event-store` | 2 (54) | meaning | 2 | 1 | 1 | 1 | `event-store` (1) | `event-store` (0.861) | 0.861 |
| g74 | fresh | component `holder-lock` | miss (15) | - | miss | 11 | 23 | 24 | `supervision` (0.962) | `supervision` (0.846) | 0.815 |
| g75 | fresh | component `git` | miss (8) | - | miss | 5 | 9 | 12 | `host-surface` (1) | `host-surface` (0.855) | 0.828 |
| g76 | fresh | component `observe` | 10 (62) | meaning | 10 | 2 | 1 | 2 | `agent-start-context` (0.984) | `observe` (0.844) | 0.844 |
| g77 | fresh | component `document-identity` | 5 (58) | meaning | 3 | 1 | 1 | 1 | `document-identity` (1) | `document-identity` (0.867) | 0.867 |
| g78 | fresh | component `domain-registry-loader` | 6 (40) | meaning | 6 | 1 | 1 | 1 | `domain-registry-loader` (1) | `domain-registry-loader` (0.866) | 0.866 |
| g79 | fresh | component `group-thinking` | 1 (87) | meaning | 1 | 1 | 2 | 1 | `group-thinking` (0.991) | `supervision` (0.825) | 0.823 |
| g80 | fresh | component `host-surface` | 2 (36) | meaning | 1 | 1 | 1 | 2 | `host-surface` (1) | `host-surface` (0.876) | 0.876 |
| g81 | fresh | component `resource-referee` | 4 (26) | meaning | 3 | 1 | 1 | 1 | `resource-referee` (1) | `resource-referee` (0.85) | 0.85 |
| g82 | fresh | component `component-authority` | 41 (194) | meaning | 1 | 2 | 1 | 41 | `packaging-distribution` (0.967) | `component-authority` (0.859) | 0.859 |
| g83 | fresh | door `process-identity` | 2 (91) | meaning | n/a | n/a | n/a | 2 | `agent-start-context` (0.969) | `agent-start-context` (0.856) | n/a |
| g84 | fresh | door `random-bytes` | 1 (7) | meaning | n/a | n/a | n/a | 1 | `supervision` (0.976) | `runner` (0.85) | n/a |
| g85 | fresh | door `managed-timer` | 1 (7) | meaning | n/a | n/a | n/a | 1 | `work-item` (0.954) | `process` (0.816) | n/a |
| g86 | fresh | door `parse-cli-arguments` | 17 (65) | meaning | n/a | n/a | n/a | 17 | `host-surface` (0.952) | `execution-core` (0.852) | n/a |
| g87 | fresh | door `resolve-invocation-root` | 1 (88) | meaning | n/a | n/a | n/a | 1 | `identity` (0.969) | `supervision` (0.863) | n/a |
| g88 | fresh | door `kernel-lock-primitive` | 13 (173) | meaning | n/a | n/a | n/a | 13 | `work-item` (0.984) | `holder-lock` (0.835) | n/a |
| g89 | fresh | door `yaml-parser-loads` | 1 (164) | meaning | n/a | n/a | n/a | 1 | `yaml-document` (1) | `yaml-document` (0.861) | n/a |
| g90 | fresh | door `fsync-a-file-or-directory-from-rust` | 1 (162) | meaning | n/a | n/a | n/a | 1 | `durable-file` (1) | `durable-file` (0.865) | n/a |
| g91 | fresh | door `global-fgos-directory` | 1 (191) | meaning | n/a | n/a | n/a | 1 | `document-identity` (0.984) | `work-item` (0.869) | n/a |
| g92 | fresh | door `civil-date-arithmetic` | miss (2) | - | n/a | n/a | n/a | miss | `agent-start-context` (0.956) | `agent-context-engine` (0.834) | n/a |
| g93 | fresh | contract `CTR001` | 1 (177) | meaning | n/a | n/a | n/a | 1 | `host-surface` (1) | `host-surface` (0.85) | n/a |
| g94 | fresh | contract `run-supervisor/worker-env-allowlist.v1` | 17 (42) | meaning | n/a | n/a | n/a | 17 | `runner` (0.961) | `work-item` (0.848) | n/a |
