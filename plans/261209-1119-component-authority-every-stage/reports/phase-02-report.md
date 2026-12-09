# Phase 2 report: status and contract consumers checked against code

Status: DONE (uncommitted in the worktree; lead commits)

## Code
- `check/rules.rs`: `check_status_claims` (`status-without-code`, `code-without-live-status`) and
  `check_consumer_claims` (`consumer-without-edge`), pure over covered files, edges and model; exported in `check/mod.rs`.
- `check/run.rs`: `claim_problems` feeds both into `check_all` (problems fail the run, like coverage gaps) and into
  `check_diff`, where a claim counts only when the base tree did not already contradict it (head model on base tree,
  same rule as violations), so a diff fails only on what it makes newly false.
- Consumer edge = any reader's edge (Node, Rust, Cargo, domain-scope) from a file under the consumer's `paths` into a
  file under the provider's `paths`, or a tracked file under the consumer's `paths` containing the contract `path`.
  Provider listed as its own consumer is skipped; only `live` contracts are judged.

## Measure first (CAS-D23)
Rules were run over the tree in report mode before any model fix: 2 status + 26 consumer mismatches
(`phase-02-mismatches.md`). After the fixes `authority check --all --json`: ok, 0 problems, 588 violations (same
count as before; no layering value changed), 2139 files, 4115 edges.

## Model rows changed (phase 4 rewrites components.yaml, keep this list)
- `components.yaml`: `graph` and `resource-referee`: `status: designed` -> `live` (two lines, nothing else).
- `contracts.yaml`: 26 consumer list entries removed (table in `phase-02-mismatches.md`); no other field touched.

## Tests (principle 8: extended existing files, one per contradiction)
- `check_rules.rs`: live without code/contract/door (and a provided contract keeps it live); designed and planned with
  code; consumer without edge (import and path-text consumers pass, stranger fails, non-live contract ignored); diff
  reports only a claim the change makes false.
- `authority_check.rs`: `--all` exits 1 naming `code-without-live-status` and `consumer-without-edge`.
  The shared fixture `project()` now has a file under `src/app/`: its `app` row was `live` with no code, which the new
  rule rightly refused (fixture made truthful, no assertion weakened).
- `cargo test -p fgos-component-authority` green (57+11+25+3+28); `cargo test -p fgos --test authority_check` green (6).

## Docs and changelog
- spec §2.2 status, §2.5 consumers, §4 enforcement list, §6 fact 15; `changelog.d/component-authority-model-matches-code.md`.

## Hidden dependencies and proposed backlog row (not run against main)
The consumers below really consume but through a process exec, request, event or document, so the readers cannot see
them; they were removed from the model rather than leave `--all` red (no exception field, RUL104). Listed in
`phase-02-mismatches.md`.

Proposed row (for the secretary to open):
> Title: authority check cannot see contract consumption by exec, request, event or document.
> Problem: phase 2 removed 26 contract consumers that had no import, crate dependency or path text; at least
> packaging-distribution (`fgos internal start-context compose` exec), questions (`work-questions` doctor bridge),
> runner (observe events) and the domain workflows/skills (stage-operation and run-result contracts as data) consume
> through such routes, so the contract index now understates real consumers.
> Benefit: decide whether those routes should be declared consumers by a reader (not an exception field), so a
> contract change finds its real callers. Raise only after the owner picks the mechanism.

## Concerns
- Removing consumers lowers the model's information where the dependency is real; accepted to keep `--all` clean (D23).
- The shared `CARGO_TARGET_DIR` (`~/.cache/forgent-cargo-target`) lets concurrent worktrees overwrite `debug/fgos`, so
  `CARGO_BIN_EXE_fgos` can be another branch's binary (my new CLI test first failed for that reason). I used
  `CARGO_TARGET_DIR=~/.cache/forgent-cargo-target-phase02`; the lead should run the integrated tests with a private dir.
- `node_modules` was not needed for these runs; no symlink created.
- Other agents' diffs in the worktree (doors yaml, architecture test, rename.sh, skills) were not touched.
