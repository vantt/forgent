# Space `authority`: authority locate finds components by meaning

Phase 7 of plan `261210-1810-semantic-search-space` (row `p-peokivdmox`, criterion 12). Built and measured
2026-12-15 (Asia/Saigon) on the plan's integration worktree. Inputs: `measure-authority-recall.md` (phase 1, "keep")
and `authority-gold.json` beside this file.

## Result

`fgos authority locate` now asks search space `authority` for the components a sentence means and puts them into the
places the text rank gave to components. Contract and door rows keep their places exactly.

| 70 component sentences | top-3 | top-10 | rank 1 | not in the list |
|---|---|---|---|---|
| text (phase 1, and rebuilt from this run's answers: the same 94 lists) | 26/70 = 37.1% | 35/70 = 50.0% | 15 | 27 |
| phase 1, simulated merge "slots" (contract and door rows keep their places) | 33/70 = 47.1% | 37/70 = 52.9% | - | - |
| **this phase, measured through `fgos authority locate`** | **35/70 = 50.0%** | **43/70 = 61.4%** | 24 | 15 |
| phase 1, pkm hybrid alone, components only (no contract or door row in the list) | 44/70 = 62.9% | 52/70 = 74.3% | 30 | 0 |

| 24 contract and door sentences | top-3 | top-10 |
|---|---|---|
| text (phase 1) | 9/24 = 37.5% | 12/24 = 50.0% |
| **this phase, measured** | **9/24 = 37.5%** | **12/24 = 50.0%** |

| split of the component sentences | text top-3 / top-10 | this phase top-3 / top-10 |
|---|---|---|
| harvested (35) | 10/35 = 28.6% / 12/35 = 34.3% | 10/35 = 28.6% / 13/35 = 37.1% |
| fresh (35) | 16/35 = 45.7% / 23/35 = 65.7% | 25/35 = 71.4% / 30/35 = 85.7% |

**Which number the pass condition is compared with.** The phase file says "component top-3 at or above phase 1's
hybrid number" (62.9%). That number is a list of components alone; phase 1 showed it needs three component rows above
every contract and door row, which empties the contract and door top 3 (0/24), and the same Verify forbids that
("contract and door top-3 not below phase 1's text number"). The merge the plan requires keeps contract and door rows
in place, which phase 1 simulated at 47.1%. Measured: **50.0%, above 47.1% and below 62.9%**; +12.9 points at top-3
and +11.4 at top-10 over text. Contract and door recall is unchanged by construction: in all 94 answers no contract or
door row moved from its text place (checked row by row). The 62.9% condition is not met and cannot be met under the
other condition; the merge rule was not bent to reach it.

The gain is in the freshly written sentences (+25.7 points top-3); on the harvested ones (terse "New thing" cells) the
top-3 does not move. Phase 1 saw the same split.

Top-3 gained (11): g21, g30, g50, g53, g57, g63, g72, g76, g77, g78, g81. Top-3 lost (2): g04 (1 to 5), g32 (3 to 29).
Top-10 lost (2): g08 (7 to 56), g32. The losses are components the text found by shared words and the search did not
rank inside its cut: the found components take the component places first, and a text-only component for which no
place is left follows the whole list. That is the price of leaving contract and door rows where they are.

## What was built

1. **Crate `fgos-semantic-search`, additions only.** A space may declare `granularity: unit` (optional field, default
   `note`, so the three existing rows are unchanged). `Hit` has a new field `unit: Option<String>`: on a unit space
   it is the id of the list entry; `None` there marks a hit on the whole note (text outside every entry). New consts
   `AUTHORITY`, `Granularity`, and module `packs` (`AUTHORITY_PACK`, `AUTHORITY_PACK_FILE`, `AUTHORITY_PROFILE`,
   `AUTHORITY_CORPUS_FILE`), embedded with `include_str!` from `packages/semantic-search/packs/`. No existing public
   item changed. Test `unit_space.rs`: a fixture YAML list gives one hit per entry with its id, and a comment above
   the list comes back as the one whole-note hit.
2. **Space `authority`** in `spaces.v1.json`: owner `component-authority`, door `fgos authority locate`, worker
   `thread`, `worker_idle` 0, granularity `unit`, threshold 0.93 `provisional`, corpus **`mirror`** (below).
3. **`fgos-component-authority`: `rank_components_by_meaning(model, text, by_meaning)`**, pure, no new dependency.
   One test owns the rule. `MatchedOn` gains `Semantic` (JSON `"semantic"`, score 0) for a row only the search found.
4. **Host `apps/fgos/src/wiring/authority.rs`**: reads `components.yaml` from the directory
   `authority_model_dir::model_dir` resolves, opens the space, waits up to 20 s, asks, drops whole-note hits, cuts at
   the threshold, merges. On any failure of the search it answers by text and says why under `ranking.reason`; the
   answer always carries `ranking.components` (`meaning` or `text`). Test: a cold call that may not wait answers by
   text with a reason, and the next call is ranked by meaning with contract and door rows in their text places.
5. Changelog fragment and both specs (see "Documents").

## Decisions taken in this phase

- **Corpus `mirror`, not `tree`.** The plan says `tree` with an include rule. The default model directory is
  `.fgos/authority/model`; a project may keep `.fgos/` out of git, and phase 2 made a `tree` corpus inside an ignored
  path a named refusal (`[corpus-git-ignored]`) because the engine would index nothing. A mirror of the one file
  works wherever the model lies, never reads a whole directory, and makes the plan's "directory equal to the project
  root is refused" rule unnecessary (`authority.modelDir: .` is a valid setting and needs no refusal). Cost: one
  75 KB copy under the space directory.
- **The index lives under the checkout the call stands in** (`request.tree`), not under the main checkout the model
  directory may resolve to. Two worktrees with different models never share or thrash one index; phase 1 found the
  same per-checkout behaviour for `doc-locate`.
- **Merge rule, differing from phase 1's "slots" simulation in how the component places are filled** (contract and
  door rows keep their places in both). Simulated on phase 1's lists before building:

  | fill of the component places | component top-3 / top-10 |
  |---|---|
  | phase 1 "slots": found by both (search order), then text-only, then meaning-only after the list | 47.1% / 52.9% |
  | found by meaning (search order, cut 0.93) first, then text-only | 48.6% / 60.0% |
  | **built: named components (canonical or alias match) first, then found by meaning, then the rest** | **50.0% / 61.4%** |

  Keeping a component the sentence names in front is also what the existing tests of the door expect (an exact alias
  ranks its successor first), and under phase 1's fill one named component fell from rank 1 to 13 (g31). The measured
  run reproduces the simulated 50.0% / 61.4% exactly.
- **The merge takes the ids best first (`&[String]`), not `(id, rank)` pairs**: the position is the rank, and a
  separate number could disagree with it.
- **The threshold (0.93, `provisional`) is a cut on the list of a text query**, applied by the host: a median of 2
  components per answer were added by meaning alone (0 to 4), the answer stays about as long as before (median 43
  rows). As phase 1 warned it is not a relevance gate. The search is asked for 60 hits, the number phase 1 chose the
  cut on.
- **"Index ready but empty" is treated as not usable**: when no hit names a component the answer is the text rank
  with the reason.

## How it was measured

- Gold set: `authority-gold.json`, 94 sentences (70 component, 24 contract or door). Each sentence was passed as one
  argv element by a Node script (`spawnSync`, no shell); this report names sentences by gold id only.
- Model: like phase 1, the model of commit `e40cf6d761` (52 components; `components.yaml` byte-equal to phase 1's
  vault). The worktree's own model has one more row (phase 8), so the measure ran in a scratch project,
  `.fgos/runtime/tmp/authority-space/project/` in the worktree (its own `.fgos/config.yaml`, the model exported with
  `git archive`). The index was created under that scratch project; nothing was written into the main checkout.
- Host: working-tree code. The first two calls went through `npm run fgos:dev -- authority locate` (cold: text with
  reason "search was still indexing after 20 s"; second: `meaning`). Every `fgos:dev` call runs `cargo build` first,
  which took 1.5 to 6 minutes with three other agents building; the 94 gold calls therefore ran the host binary that
  `fgos:dev` had just staged (same build, `devHostEnv` environment), not 94 more cargo builds. Deviation from "through
  `npm run fgos:dev`" in the letter, not in the code under test.
- Real embedding model (`Xenova/multilingual-e5-small@761b726d`, machine model folder). All 94 answers were ranked by
  meaning on the first try; no error.
- The text rank was rebuilt from each answer (rows the text matched, in text order) and equals phase 1's list for all
  94 sentences, so the "text" row is the same baseline.
- Time per call: median 5.8 s (5.3 to 11.2 s). This is the unoptimised debug host under load average 11 to 17; phase 1
  measured 0.77 s per warm call with a release build of the engine. A release host was not built (disk). The first
  call in a checkout exceeded the 20 s bound on the debug host and answered by text.
- Scripts and raw results (untracked): `.fgos/runtime/tmp/authority-space/` (`measure.mjs`, `analyze.mjs`, `sim.mjs`,
  `results.json`).

## Documents

- `docs/platform/component-authority/spec.md`: section 3.1 (text rank, search by meaning, the merge rule, the
  fallback), settled fact 16, one entry in the decision history.
- `docs/platform/semantic-search/spec.md`: field `granularity`, the space table corrected against `spaces.v1.json`
  (owner of `doc-locate` is `document-identity`; questions, corpus, thresholds as the file states; `doc-locate` has
  no threshold; the `rules` threshold names its source), the `authority` row and paragraph, the ignored-tree refusal,
  unit hits and the `broken` grace in section 7, two known limits, one decision-history entry.
- Citation check: the checker reads `SS-D<n>` outside a code fence as a discussion-local id cited outside its home.
  The spec now cites "decision n of section 13" and its decision table is numbered 1 to 9, with one sentence saying
  the discussion and plan use the prefix `SS-D`; the fenced header keeps "SS-D1 to SS-D9". The spec has no finding
  left. Three findings remain in `docs/platform/agent-context-engine/spec.md` line 251 (phase 4's file).

## Open points for phase 6

- `apps/fgos/tests/authority.rs` (not in this phase's footprint) runs the real binary; on a machine that holds the
  embedding model each `locate` call in a fresh temporary project now builds an index. The target stays green
  (10 passed) but went to 27 s. If that is too slow, the tests can point the state root at an empty directory
  (`FGOS_STATE_HOME`), which makes locate answer by text at once.
- `fgos search-space status` lists four spaces, not three.
- Section 12 "Measured" of the semantic-search spec: first query of `authority` 5 to 16 s (phase 1, release engine),
  index 2.6 MB + 0.5 MB graph (phase 1); this run's space directory is 3.1 MB in total.

## Per sentence

Rank is 1-based in the one list of all three kinds; `miss` means the expected row is not in the answer.

| gold | source | expected | text rank | rank in this phase | matched on |
|---|---|---|---|---|---|
| g01 | harvested | component `run-supervisor` | miss | miss | - |
| g02 | harvested | component `host-runtime` | miss | miss | - |
| g03 | harvested | component `runner` | miss | 23 | semantic |
| g04 | harvested | component `agent-mailbox` | 1 | 5 | meaning |
| g05 | harvested | component `workflow` | 2 | 2 | canonical |
| g06 | harvested | contract `domain-registry/definition-load` | miss | miss | - |
| g07 | harvested | component `supervision` | miss | 12 | semantic |
| g08 | harvested | component `run-result` | 7 | 56 | meaning |
| g09 | harvested | component `platform-foundations` | miss | miss | - |
| g10 | harvested | component `process` | miss | miss | - |
| g11 | harvested | component `holder-lock` | miss | miss | - |
| g12 | harvested | component `packaging-distribution` | miss | miss | - |
| g13 | harvested | component `agent-confinement` | miss | miss | - |
| g14 | harvested | contract `run-supervisor/head-request.v1` | 10 | 10 | meaning |
| g15 | harvested | component `execution-core` | miss | miss | - |
| g16 | harvested | component `executor-model` | miss | miss | - |
| g17 | harvested | component `git` | miss | miss | - |
| g18 | harvested | component `config` | 1 | 1 | canonical |
| g19 | harvested | door `execution-doctor-judgments` | 7 | 7 | meaning |
| g20 | harvested | component `session-host` | miss | miss | - |
| g21 | harvested | component `host-surface` | miss | 2 | semantic |
| g22 | harvested | door `packaging-doctor-judgments` | miss | miss | - |
| g23 | harvested | component `component-authority` | 22 | 23 | meaning |
| g24 | harvested | component `event-store` | 3 | 2 | meaning |
| g25 | harvested | component `agent-start-context` | miss | 13 | semantic |
| g26 | harvested | contract `work-item/backlog-item.schema.v2` | 26 | 26 | meaning |
| g27 | harvested | contract `resource-referee/resource-referee.v1` | miss | miss | - |
| g28 | harvested | component `resource-referee` | 17 | 20 | meaning |
| g29 | harvested | component `write-door` | 23 | 91 | meaning |
| g30 | harvested | component `questions` | miss | 1 | semantic |
| g31 | harvested | component `identity` | 1 | 1 | canonical |
| g32 | harvested | component `agent-protocol` | 3 | 29 | meaning |
| g33 | harvested | component `session-rotation` | miss | miss | - |
| g34 | harvested | component `observe` | miss | miss | - |
| g35 | harvested | component `seat-binding` | miss | miss | - |
| g36 | harvested | contract `session-host/head-permissions.v1` | miss | miss | - |
| g37 | harvested | contract `run-result/unit-summary.read.v3` | 3 | 3 | meaning |
| g38 | harvested | component `coding-domain` | 1 | 1 | meaning |
| g39 | harvested | component `domain-registry-loader` | 1 | 1 | canonical |
| g40 | harvested | component `convention` | 1 | 1 | canonical |
| g41 | harvested | component `work-item` | 1 | 1 | canonical |
| g42 | harvested | door `doctor-readiness-registry` | 6 | 6 | meaning |
| g43 | harvested | component `documentation` | 8 | 10 | meaning |
| g44 | harvested | component `agent-context-engine` | miss | 10 | semantic |
| g45 | harvested | contract `supervision/plan-vocabulary.v1` | miss | miss | - |
| g46 | harvested | door `verb-manifest-projection` | 51 | 51 | meaning |
| g47 | harvested | door `release-source-payload-selection` | 50 | 50 | meaning |
| g48 | fresh | component `durable-file` | 15 | 13 | meaning |
| g49 | fresh | component `canonical-json` | 7 | 6 | meaning |
| g50 | fresh | component `yaml-document` | 35 | 2 | meaning |
| g51 | fresh | component `write-scope` | 2 | 1 | meaning |
| g52 | fresh | component `graph` | miss | 5 | semantic |
| g53 | fresh | component `secrets` | 4 | 1 | meaning |
| g54 | fresh | component `fgos-gateway` | 1 | 1 | meaning |
| g55 | fresh | component `terminal-control` | 1 | 1 | meaning |
| g56 | fresh | component `session-host` | 2 | 1 | meaning |
| g57 | fresh | component `session-rotation` | 9 | 1 | meaning |
| g58 | fresh | component `agent-mailbox` | 1 | 1 | meaning |
| g59 | fresh | component `agent-protocol` | 2 | 1 | meaning |
| g60 | fresh | component `launch-gate` | miss | 13 | semantic |
| g61 | fresh | component `containment-port` | 3 | 2 | meaning |
| g62 | fresh | component `process` | 1 | 1 | canonical |
| g63 | fresh | component `run-supervisor` | miss | 1 | semantic |
| g64 | fresh | component `seat-binding` | 1 | 3 | meaning |
| g65 | fresh | component `executor-model` | 2 | 3 | meaning |
| g66 | fresh | component `dispatch-transport` | miss | 4 | semantic |
| g67 | fresh | component `agent-confinement` | 16 | 4 | meaning |
| g68 | fresh | component `human-gate` | 3 | 1 | meaning |
| g69 | fresh | component `questions` | 1 | 1 | alias |
| g70 | fresh | component `convention` | 50 | 50 | meaning |
| g71 | fresh | component `config` | 1 | 1 | meaning |
| g72 | fresh | component `identity` | miss | 2 | semantic |
| g73 | fresh | component `event-store` | 2 | 2 | meaning |
| g74 | fresh | component `holder-lock` | miss | miss | - |
| g75 | fresh | component `git` | miss | 10 | semantic |
| g76 | fresh | component `observe` | 10 | 2 | meaning |
| g77 | fresh | component `document-identity` | 5 | 1 | meaning |
| g78 | fresh | component `domain-registry-loader` | 6 | 1 | meaning |
| g79 | fresh | component `group-thinking` | 1 | 1 | meaning |
| g80 | fresh | component `host-surface` | 2 | 2 | meaning |
| g81 | fresh | component `resource-referee` | 4 | 1 | meaning |
| g82 | fresh | component `component-authority` | 41 | 52 | meaning |
| g83 | fresh | door `process-identity` | 2 | 2 | meaning |
| g84 | fresh | door `random-bytes` | 1 | 1 | meaning |
| g85 | fresh | door `managed-timer` | 1 | 1 | meaning |
| g86 | fresh | door `parse-cli-arguments` | 17 | 17 | meaning |
| g87 | fresh | door `resolve-invocation-root` | 1 | 1 | meaning |
| g88 | fresh | door `kernel-lock-primitive` | 13 | 13 | meaning |
| g89 | fresh | door `yaml-parser-loads` | 1 | 1 | meaning |
| g90 | fresh | door `fsync-a-file-or-directory-from-rust` | 1 | 1 | meaning |
| g91 | fresh | door `global-fgos-directory` | 1 | 1 | meaning |
| g92 | fresh | door `civil-date-arithmetic` | miss | miss | - |
| g93 | fresh | contract `CTR001` | 1 | 1 | meaning |
| g94 | fresh | contract `run-supervisor/worker-env-allowlist.v1` | 17 | 17 | meaning |
