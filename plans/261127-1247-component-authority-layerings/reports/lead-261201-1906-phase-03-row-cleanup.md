# Phase 3 report: row cleanup, owners, retired rows, merges, summaries

Branch `component-authority-layerings/p03`, worktree
`forgent-worktrees/261127-1247-component-authority-layerings-p03`.

## Rounds

1. `unit-run-1796125037878-3287b73c` (gemini, 11:37-11:55): steps 1-4 and the summaries of step 5; ended
   `blocked` because making `summary` required broke `declare.rs`, `locate.rs`, `apps/fgos/tests/authority.rs`
   and `test/report/decision-index.test.mjs`, which the phase footprint row did not list (all four are inside
   the plan footprint). Its edits stayed uncommitted in the worktree.
2. `unit-run-1796126130378-ee1ac30d` (gemini, 11:55-12:01): fixed that fallout, added refusal tests for a
   missing, empty and whitespace-only summary, ran steps 6-7. Passed; the runner committed `63c9fae605` with
   only the four files this round touched. The ten paths that were dirty before the round were left out
   (same case as phase 2); the supervisor was asked to commit them, event `b3258af7996f9e95`.

## Decisions taken inside the phase

- Documentation family (step 2): `documentation` kept (designed umbrella, live child `document-identity`,
  plan `plans/261127-1003-h2-step2-core-write-door/plan.md`, row p-ixrbglli5o); `document-identity` kept
  (live, owns `packages/documentation/`); `write-door` kept (designed, delivered by the same plan);
  `admission` deleted (no code under `coverage.roots`, no contract or door, no plan or backlog row:
  `docs/platform/documentation/spec.md` §4 step 4 says no plan yet); `doc-checks` deleted (no code, no
  contract or door; p-cd2ejz7wa5 is done and §4 step 3 says no plan yet).
- `src/runner/rigor.mjs` stays at `kernel`, not `domain` as step 1 lists: kernel modules
  (`src/state/work.mjs`, `src/runner/capability-config.mjs`) import it, so `domain` fails the existing
  one-way import test. The reason is written on its exception (`components.yaml`). Phase 6 settles ranks
  against the measure and owns this one.

## Verify

Producer claim, round 2: `cargo test -p fgos-component-authority` 72, `cargo test -p fgos --test authority` 6,
architecture plus decision-index 119, `authority render --check` drift `[]`, model 53 rows, 0 retired, 0 `h-`
ids, 0 without summary, governance table lists every runner spec file.

Independent review (lead's reviewer subagent, own target dir): component-authority 48 unit + 24
`model_checks`, `fgos --test authority` 6, decision-index 23, `render --check` no drift; `locate` resolves
`work-driver`→`runner`, `ui-spec`→`fgos-gateway`, `agent-coordination`→`workflow`,
`host-invocation-routing`→`host-runtime`. Steps 1-6 confirmed as written.

## Review findings and dispositions

| # | Finding | Disposition |
|---|---|---|
| 1 | `agent-mailbox` store exception reason ends in a decision code (rendered text) | accepted; fix unit |
| 2 | `runner` exceptions `recovery.mjs`, `anti-loop.mjs` keep the generic carried-over reason | accepted; fix unit |
| 3 | CTR003 and routing-handoff list `runner` as consumer of its own contract after the `work-driver` merge | accepted; fix unit |
| 4 | CTR013 gained an `observe` consumer the step did not ask for | accepted; fix unit removes it |
| 5 | No phase report naming the documentation-family decisions and the `rigor.mjs` deviation | accepted; this report |
| 6 | `render.rs` `collect_spec_files_under` follows symlinked directories | accepted; fix unit skips symlinks |

## Land

Fix unit `c0dadcc500` (findings 1-4, 6) checked by the lead in its diff. First land refused `main-checkout-dirty-overlap` (this report was untracked in the plan directory); landed as `e1238aeaa7` with every gate green.
