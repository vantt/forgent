# Phase 6 report: data to clean

Branch `component-authority-layerings/p06`, landed as `984f3f3bea` (checkpoint). The phase is **parked**, not
done: its remaining counts depend on owner questions `q-rvwbfgqkyh` and `q-knmmbjvnve`. Final counts:
`reports/measure-layerings-after.md`.

## What landed

- Coverage: every file under `coverage.roots` has exactly one owner (480 unowned to 0; 15 package roots added).
- `stack` 13 to 0; `sameAs` disagreements 9 to 0 and that model check now blocks
  (`every_component_agrees_on_every_same_as_pair`).
- `orchestration-ring` 48 to 4; the 4 are `src/runner/operation-choice.mjs` (router, acceptance 4) calling the
  launcher, an upward edge no value can express.
- Hexagon re-rank (durable-file to infra; the Domain rows off `domain`); `host-runtime` stack `T0-native`
  (depends only on `yaml-doc`, T1/T2 crates import it) instead of the planner's `T3`.
- Ports on five contracts (git, holder-lock, containment, session-host, terminal-control), all `driven`.
- documentation, document-identity, write-door at `T8-delivery`; packaging-distribution and
  learning-docs-registry ring `surface`.
- Specific reasons on every exception.

## What is held for the owner

- `hexagon` order-downward 225 and port-wiring 478 stay report-only. A file that mixes logic and infra breaks a
  rule at any value, and an exception only changes a value (q-rvwbfgqkyh). 35 `src/`/`bin/` `.mjs` files keep
  their pre-plan values because the still-blocking old one-way import guard reads them; each reason names the
  question. `rigor.mjs` stays `kernel` (acceptance 4 asks `domain`) for the same reason.
- `domain-scope` 1: `src/workflow/propose-classify.mjs` reads `domains/coding/slice-kinds.yaml`; path-derived,
  no exception form (q-rvwbfgqkyh).
- `domain-registry-loader` and `group-thinking` sit at `T6-workflow`, against acceptance 7, because
  `domain-scope.domain` is declared `sameAs` `stack.T7-domain` (q-knmmbjvnve).

## Rounds

1. gemini provider-limit, deepseek stopped by the 10 MiB capture cap (backlog p-vub24ygqlv); no work.
2. `1971584ab5` (`claude`): counts to zero by labelling about 100 files `entry`. Rejected by review (8 of 12
   sampled were pure logic): the rules were switched off, not satisfied.
3. `763c65f43c`: true values, ports, documentation tier, specific reasons. Broke the old one-way guard.
4. `d64315f2a9`, `b8de10a264`: held the 35 `.mjs` values the old guard reads (the lead computed the exact list
   by resolving both models with the test's own rule).
5. `62d87f0ae1`: review fixes below.

The lead ran `node --test test/architecture.test.mjs` itself on each round with a host built from the worktree:
final 107 of 108, the one failure the native addon absent in its sandbox; the land gate passed.

## Review findings and dispositions

| Finding | Disposition |
|---|---|
| ~100 files labelled `entry` hide violations | accepted; true values restored, held values named |
| no ports declared though port contracts exist | accepted; five ports |
| domain rows moved off T7 (acceptance 7) | owner question q-knmmbjvnve |
| operation-choice relabelled launcher; rigor not domain (acceptance 4) | router restored; rigor and the residue to q-rvwbfgqkyh |
| documentation at T1-identity | accepted; T8-delivery |
| host-runtime T3 to T0 | accepted as true; recorded here as the departure from the planner's T3 |
| template reasons; "backlog row to be opened" with no row | accepted; specific reasons |
| report blank counts, stale after the hold | accepted; rewritten from the final data |
| terminal-control port implementer herdr-transport | accepted; terminal-control |
| three ports `driving` with infra adapters | accepted; `driven` |
| 17 held files without a reason line | accepted; held lines added, no value changed (lead diffed effective values: 0) |
| group-thinking hexagon and both domain rows changed in round 1 | rejected: hexagon change is the ordered re-rank; T6 waits on q-knmmbjvnve because the sameAs check blocks |

## Incident during the land

The main checkout's local git config took fixture values from a test run (`core.bare=true`, `core.worktree`,
`user.name`, `core.hooksPath`); every land refused (`worktree-registration-uncertain`). Raised
`d85c838133d0c11d`; the supervisor restored it and opened p-rx55njw5fq.
