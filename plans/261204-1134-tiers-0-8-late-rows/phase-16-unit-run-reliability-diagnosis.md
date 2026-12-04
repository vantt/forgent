# Phase 16: Why fewer than half the unit runs succeed (read only)

Capability: `code:review`. Wave 1. Rows: `p-ufhofv22m3` (the reliability row), `p-atqxw6gly4` (deepseek stops on long briefs),
`p-xfydaawll4` (gemini model table). Owner order 2026-12-04 14:2x through the supervisor: unit run reliability is
reviewed inside the stabilization plan, diagnosis first, then the fixes it names (phase 17). This phase changes no code,
no config and no store.

## Evidence it starts from

`fgos metrics runs --since 2026-11-28` (all capabilities), as the supervisor read it on 2026-12-04:

| route | ok | runs | main failures |
|---|---|---|---|
| claude | 416 | 574 | blocked 104, inconclusive 26, exec_failed 20 |
| deepseek | 89 | 364 | exec_failed 229 |
| gemini | 33 | 424 | provider_limited 216, exec_failed 150 |
| glm | 0 | 28 | all |

Most work got done by failing over to claude. On 2026-12-04 gemini was never bound and deepseek ran to its timeout, so
failover never reached claude; five tier-9 units were refused `lane-pool-full` twice (p-atqxw6gly4 Why).

## Route change during the window

Since `ce8a0f00dc` (2026-12-04, q-ndntnkx57f option A) `code:implement` binds claude first until the deepseek
route finishes long briefs. Split every count of steps 1-4 at that commit's time: after it, deepseek and gemini get
few `code:implement` units, so their failures show mostly in the runs before it and in other capabilities.

## Inputs

- `fgos metrics runs --since 2026-11-28 --json` (rerun it; record the exact command and the totals it gives today).
- The unit records and result envelopes of the failed runs (`fgos dispatch show-run <id>`, `fgos dispatch inspect`),
  their `failure_family` / `failure_code`, their bind decision and their transcript size.
- The outcome classifier: `packages/run-result/rust/src/lib.rs` (`provider-blocked`, `verdict-blocked`, inconclusive)
  and `packages/execution/rust/src/outcome/mod.rs`.
- The provider-limit path: `packages/execution/engine/src/unit_run/provider_limit.rs`, the account door's quarantine
  (`packages/execution/engine/src/accounts/state.rs`, `rotation.rs`; phase 13 changes `state.rs`).
- The route walk and bind: `fgos dispatch explain` for `code:implement`, `runner.modelPolicies` and
  `runner.roles` in `.fgos/config.yaml`, `apps/fgos/src/wiring/execution_routes.rs`.
- The lane pool: `packages/run-supervisor/rust/src/lanes.rs`, `controller/launch.rs`, `core/config-standard/workerSlots.yaml`
  (`ceiling` 4, `laneWaitSec` 900).
- Prior rows that fixed the same symptoms, to tell a recurrence from a new cause: p-3jtwwzchjl, p-n7k252st2o,
  p-2gucjbaqev, p-ldgg5up76w, p-vub24ygqlv (all done); open: p-vxklimatrs (tier 8 left it as an owner pick);
  questions q-ndntnkx57f.
- The owner's hand tests of 2026-12-04 in p-xfydaawll4's Notes: `agy` with account tetcu72 runs both
  `gemini-4-hydrogen-high` and `gemini-4-hydrogen --effort high`, and refuses an invalid name, so a stale model name is
  ruled out.

## Files it may write

`plans/261204-1134-tiers-0-8-late-rows/reports/phase-16-run-reliability.md` only. Live probes run from a scratch
directory under `${TMPDIR:-/tmp}/fgos-work/`, never against the project's stores, and at most one real unit per route
(`fgos run` on a one-line brief).

## Steps

1. **(a) Gemini.** Why the route reads `provider_limited` or is never bound while `agy` with tetcu72 works by hand: for
   the failed runs, name the account each bind chose, its quarantine record and age, the probe or refusal text, and
   what the bind did on 2026-12-04. Say whether p-5tgrsqevy3 (phase 13, quarantine not cleared on re-login) is the
   whole cause or a part.
2. **(b) Deepseek and glm.** For deepseek, test p-atqxw6gly4's question: does the output limit count pi thinking events
   again (compare with p-3jtwwzchjl's fix, by commit), or is it the timeout or the brief length. For glm (0 of 28),
   name the refusal or failure text of the runs.
3. **(c) Claude `blocked` 104.** Split the 104 by reason code (`provider-blocked`, `verdict-blocked` and any other):
   which are a real failure (the unit could not do the work), which are a correct refusal (the unit reported a true
   blocker, such as a missing input), and which are a misclassification. Name the classifier line for each.
4. **(d) Failover and the lane pool.** Trace one 2026-12-04 unit from bind to end: how long a slow route held the unit
   before giving it up, what limit decided that (timeout, no-progress, output), and whether the next route was tried.
   Read why a wave was refused `lane-pool-full` (seats held by stalled units, the 900 s wait, the ceiling of 4).
   Resolve the disagreement p-atqxw6gly4 names: the live bind fell to deepseek while `dispatch explain` walks gemini then
   claude.
5. **Fix list.** One row per cause: the cause, its evidence (run ids, file and line), the smallest fix that removes it,
   the files it touches, and the backlog row it closes. Mark each fix **in** (inside phase 17's footprint and needing no
   change to a `protectedConfigPaths` key such as `runner.executors`, `runner.confinement` or `land`) or **out** (needs a
   new trust boundary, a new component, an owner pick, or files outside phase 17's footprint), with the reason.

## Verify

The report answers (a) to (d) each with run ids and file and line, carries the counts of step 3, and ends with the fix
list. A stranger can rerun every count from the commands in the report.

## Exit

- Phase 17 starts from the **in** rows of the fix list.
- An **out** row is never done here: the lead names it in the closing report and asks the secretary for the owner
  question or the new row (`fgos supervisor raise --kind coordination-help` for the planner when it needs a new phase).
