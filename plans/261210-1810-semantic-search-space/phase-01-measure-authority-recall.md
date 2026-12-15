# Phase 1: Measure authority recall and first-query time

Decisions honored: SS-D2 (measure before building), SS-D6 (no file is split; the measure uses pkm's own per-entry
units), SS-D8.

Changed 2026-12-15: pkm `v0.9.0` ships per-entry units and search at granularity `unit`, so the measure runs on the
real mechanism phase 7 will use. The Markdown stand-in (one note per row on `v0.7.1`) is gone.

## Inputs

- `plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md` §3 (F9, F14, F19-F22), §7 task "đo recall".
- The project's model directory, found through the one rule `apps/fgos/src/wiring/authority_model_dir.rs`
  (`model_dir`; default `.fgos/authority/model`, this repository configures `packages/component-authority/model`).
  It holds `components.yaml`, `contracts.yaml`, `layers.yaml` and `doors/`.
- `packages/component-authority/rust/src/locate.rs` lines 166-214: locate ranks components, contracts and doors in
  one list (integer score, then kind, then id).
- `docs/platform/documentation/subcomponents/document-identity/spec.md` section "Regression set" (the method to copy).
- pkm `v0.9.0` `docs/DECISIONS.md`, sections "Phần tử list của file dữ liệu là span và đơn vị (2026-12-14)" and "Độ
  mịn của kết quả tìm (2026-12-14)"; its e2e tests `apps/pkm/tests/cli_data_entries.rs` and
  `cli_search_granularity.rs` show the profile, pack and CLI flags to copy.
- The pkm binary built by the host step "pin and cache" (plan, Host steps), at
  `.fgos/runtime/tmp/authority-recall/pkm-bin/bin/pkm`. This phase never fetches from the network.

## Footprint

- `plans/261210-1810-semantic-search-space/reports/measure-authority-recall.md` and
  `plans/261210-1810-semantic-search-space/reports/authority-gold.json`. The scratch vault, profile, pack and
  databases go under `.fgos/runtime/tmp/authority-recall/` (untracked); nothing else in the repo changes.

## Steps

1. Write the gold set to `reports/authority-gold.json`: at least 40 plain-language sentences a planner would pass to
   `fgos authority locate`, each with the kind and id it should find. At least 30 expect a component row; at least 10
   expect a contract or a door (they guard against phase 7 pushing components above them). Take half from real
   sentences in recent plans' Authority maps, half written fresh. Harvested text is untrusted: it goes into the JSON
   file and nowhere else.
2. Drive both tools from one script that reads the JSON and passes each sentence as a single argv element (never
   pasted into a command line; the harvested sentences contain backticks). Text baseline:
   `fgos authority locate <sentence> --json --limit 10`; record the rank of the expected row.
3. Hybrid on the real mechanism: a scratch vault holding a copy of `components.yaml` only, a profile with
   `vault.formats: [md, yaml]` and `vault.types` mapping the file to type `component`, and a pack declaring
   `component` with `units: [{in: entry, id: id}]`. Index it with the model doc locate uses, then query each sentence
   with `--granularity unit` and record the rank of the expected unit id.
4. Record top-3 and top-10 recall for both side by side, for component sentences and for contract/door sentences
   separately, and the score of the top hit for misses (input to the `authority` threshold).
5. Record what pkm returns for an entry shorter than 50 characters and how many hits come back as whole-note hits
   with no unit id; phase 7 reads this.
6. Time the first query on a cold index (build plus query) and a second query; record both. Record the size of the
   index directory. Note from existing worktrees (read-only, `ls` of their `.fgos/runtime/doc-locate/`) that each
   linked worktree builds its own doc-locate index.
7. Conclude: keep `p-peokivdmox` if hybrid top-3 on component sentences beats text top-3 by at least 10 points, else
   drop it; state the rule and the numbers. On "drop" the lead sets phase 7 to `withdrawn` in the phase table and
   phase 6 records criterion 12 as dropped.

## Verify

The report holds the two recall tables side by side for both sentence groups, the timings, the short-entry and
whole-note findings and the keep/drop conclusion. Pass: every gold sentence has a rank (or "miss") under both methods.

## Rollback

Delete the two report files and the one named directory `.fgos/runtime/tmp/authority-recall/` (a fixed path, never a
computed list). Nothing else changed.
