---
contract: plan-v1
title: "One verification and eval engine: declared check contracts, a verify door that runs typed checks, and an eval mode of case x k trials with results on record v2"
description: "Execution gains a fixed set of checker kinds and runs a declared list of checks with four-state verdicts and evidence (item.verify becomes one command check); Workflow runs a frozen suite of cases x k clean trials through fgos run under a quota ceiling; Observe keeps check and trial results as record v2 kinds (the eval journal moves onto them) and answers pass^k, pass@k and tokens per verified success through named definitions; lead and validating treat a deterministic hard-gate case below its declared pass^k as a blocking finding."
status: draft
priority: P2
blockedBy: []
base: fafbb5cecc0a9596efa1874d427da8db050f5831
source:
  - plans/discussions/ds-ydthwymix3-verification-eval-harness/DISCUSSION.md
  - p-wrohrsasnp
  - p-w7xxmhttze
created: 2026-12-01
footprint:
  - plans/261201-2353-verification-eval-engine/**
  - packages/execution/contracts/check-contract.v1.json
  - packages/execution/contracts/eval-suite.v1.json
  - packages/execution/contracts/fixtures/check-contract/**
  - packages/execution/rust/src/check_contract/**
  - packages/execution/rust/src/lib.rs
  - packages/execution/rust/tests/check_contract.rs
  - packages/execution/rust/src/loops/verify.rs
  - packages/execution/rust/tests/core_loops.rs
  - packages/execution/engine/src/checks/**
  - packages/execution/engine/src/lib.rs
  - packages/execution/engine/src/unit_run/verify.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/engine/tests/checks.rs
  - packages/execution/engine/src/confinement/policy/**
  - packages/execution/engine/tests/confinement_policy.rs
  - packages/git/node-addon/src/execution.rs
  - src/runner/goal-check.mjs
  - src/runner/merge.mjs
  - src/runner/loop.mjs
  - src/workflow/case-gate.mjs
  - src/workflow/eval/**
  - test/runner/goal-check.test.mjs
  - test/runner/merge.test.mjs
  - test/runner/loop.test.mjs
  - test/workflow/case-gate.test.mjs
  - test/workflow/eval/**
  - test/e2e/eval-runner.test.mjs
  - packages/observe/**
  - core/eval/**
  - core/config-standard/eval.yaml
  - core/config-schema/eval.schema.yaml
  - packages/component-authority/model/**
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-route-annotations.json
  - packages/host-runtime/rust/src/catalog.rs
  - src/cli/command-registry.mjs
  - test/rust-host/command-routes.test.mjs
  - test/cli/subcommand-flag-drift.test.mjs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - core/skills/fgos-lead/SKILL.md
  - domains/coding/skills/fgos-coding-validating/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - test/live/mailbox-behaviour.live.mjs
  - test/live/mailbox-behaviour/**
  - scripts/lib/mailbox-behaviour-*.mjs
  - docs/platform/runner/contracts/unit-run-result.md
  - docs/platform/observe/spec.md
  - docs/platform/workflow/spec.md
  - docs/how-to/compare-discussion-setups-with-metrics-eval.md
  - changelog.d/261201-2353-check-contract.md
  - changelog.d/261201-2353-verify-door-runs-checks.md
  - changelog.d/261201-2353-eval-records-on-record-v2.md
  - changelog.d/261201-2353-eval-run.md
  - changelog.d/261201-2353-judge-checker.md
  - changelog.d/261201-2353-eval-hard-gate.md
lead: head:lead-forgent-261201-2353-verifi-7b8ef
host: fg-server2-jdp2bv
---

# One verification and eval engine

Parked: parked by owner order: stabilization first, at most two plans; next step in [park-note.md](park-note.md).

Answers the settled discussion `ds-ydthwymix3` (VE-D1..VE-D9; owner answers A on q-sg7zamcu7f, q-q6mbuw7qgb,
q-mwswnxqfrq, relayed in chat and recorded in the discussion §1/§5). The discussion fixed the shape (§6.2, §6.4) and
the eleven acceptance criteria with their marks; this plan fixes the names it left to the planner (VE-D2: verb and
directories), the order, and the file ownership. No `host`: the discussion's `host` names where the planner runs, not
where the plan must run, and nothing names a machine for the plan.

Names chosen here (VE-D2 left them to the planner):

- **Check contract** `packages/execution/contracts/check-contract.v1.json`: a list of checks, each
  `{id, kind, params, required, severity, hardGate}`, plus a failure policy `{repairRounds, onExhausted, onMissingEvidence}`.
  Kinds are fixed: `command | assert | trace | state | judge | human` (VE-D5).
- **Eval suite** `packages/execution/contracts/eval-suite.v1.json`: `{id, kind: capability|regression, subjects[],
  k, passK, cases[]}`, each case `{id, prompt, fixture?, shouldTrigger?, contract, hardGate}`.
- **Three sources, same shape as record v2 kinds** (VE-D2, observe spec §Record contract v2): release payload
  `core/**/checks/*.json`, `domains/**/checks/*.json`, `core/**/eval/suites/<id>/suite.json`,
  `domains/**/eval/suites/<id>/suite.json`; project `.fgos/checks/*.json` and `.fgos/eval/suites/<id>/suite.json`.
  A name defined twice across sources is refused by name, never silently shadowed.
- **Verdict** (VE-D6): `pass | fail | inconclusive | not-applicable`, each with `expected`, `observed`, `evidence`,
  `severity`, `hint`. A required check that is `inconclusive`, or carries an outcome the reader does not know, is
  never a pass (same law as `unit-run-result.md` §5).
- **Verb** `fgos eval <run|freeze|list>`: `run <suite> [--k N] [--affected-by <ref>] [--baseline no-skill]` freezes
  the suite if not frozen and starts one Workflow case whose units are the trials; `freeze` writes the
  preregistration digest only; `list` reads suites from the three sources.
- **Config** `eval.maxTrialLaunches` (default 60) in `core/config-standard/eval.yaml` and
  `core/config-schema/eval.schema.yaml`: the ceiling an eval run's frame may spend; above it `run` refuses before any
  trial starts.
- **Record kinds** `fgos.eval.check` and `fgos.eval.trial`, declared in `core/eval/observe/kinds/`; named definitions
  `pass-k`, `pass-at-k`, `tokens-per-verified-success`, `verifier-confusion` in `core/eval/observe/definitions/`.

## Outcome

1. A function of fgOS, or of a project that uses fgOS, declares what "correct" means as data: a check contract and,
   for eval, a suite of cases. It writes no runner, store or report (VE-D2, VE-D5).
2. Execution's verify door runs a declared list of checks and returns one evidenced verdict per check. The old
   one-command `item.verify` (and `capabilities.<cap>.verify`) runs as a single `command` check through the same
   door; the shell runner in `src/runner/goal-check.mjs` is gone (VE-D4, L10).
3. `fgos eval run` runs a frozen suite as cases x k trials through Workflow and `fgos run`, each trial in a clean
   worktree, with the suite and its graders out of the evaluated agent's reach, under a quota ceiling (VE-D1, VE-D7).
4. Every check and trial result is a record v2 kind; the eval journal `observe.eval.v1` and its writer are gone
   (p-w7xxmhttze). `fgos metrics query --def core/eval/observe/definitions` answers pass^k, pass@k per suite and per
   subject revision, tokens per verified success, and a judge's false pass and false reject (VE-D8, OM-D5).
5. When a skill or rule changes, lead and validating run the suites whose `subjects` match; a deterministic
   hard-gate case below its declared pass^k is a blocking finding that cannot be self-dismissed without the owner;
   a judge score never blocks (VE-D3).

## Council review (2026-12-07)

Reopened by the owner: before the plan runs, a council re-checks that its purpose and design are right. Record, method and limits:
`plans/discussions/ds-ydthwymix3-verification-eval-harness/DISCUSSION.md` section 8 (three seats, two rounds, 3 of 3 "right but needs
amendments"). The plan stays `draft` until the active-gate plan lands; the amendments below were confirmed by the owner on 2026-12-07 (VE-D12; answers in DISCUSSION section 8.7).

**Purpose (owner, VE-D10; council agreed):** one shared verify and eval toolkit, written in Rust, that other components use to declare
their own checks and suites as data with one consistent method, so rules are easy to manage and adjust; its main result is that it
can judge the behaviour of skills, agents and instructions, with `fgos-routing` the first proof.

**Amendments in scope of that purpose** (apply when the plan reopens; where they contradict the text below, they win):

1. **Rust (VE-D11).** Phases 4 and 6 are rewritten in Rust: runner core (freeze and digest, ceiling, `--affected-by` selection,
   scoring) and gate as pure functions with their verbs. The Node paths `src/workflow/eval/` (all files), `test/workflow/eval/` (all files),
   `test/e2e/eval-runner.test.mjs`, `src/workflow/eval/gate.mjs` and the `node --test` lines leave the footprint. Checked: the unit
   door admits a Workflow case only when the options carry `caseRef` (`packages/execution/engine/src/unit_run/start.rs`), so a trial
   can run through it without a case and the runner holds the ceiling itself. A Node adapter is allowed only if a later check shows a
   trial cannot run without a case, and then only as an owner-approved exception with an expiry tied to the Workflow port.
2. **Subjects.** `subjects[]` accepts skill, agent definition (persona, seat, executor) and instruction; `subjectRev` is defined per
   kind; the `no-skill` baseline becomes "subject withheld" per kind.
3. **Reuse proof:** criterion 12 below.
4. **Real skill measured:** criterion 9 below.
5. **Gate integrity:** criterion 13 below. A suite, contract or grader changed together with its subject is a blocking finding for the
   owner; infrastructure-caused `inconclusive` is never blocking (reuse the infrastructure classification the unit door already has; to verify).
6. **Library surface and docs:** criterion 14 below.
7. **Phase 1 closes the two park-note points** (lift `discover.rs` into the shared crate; `architecture-map.md` drift) before phases 2 and 3 open.
8. **Order:** 1, then 2 and 3 in parallel, then 4, then 7, then 6. Phase 5 (judge and calibration) leaves this plan for its own plan after phase 6 (VE-D13); criterion 8 moves with it, phases 6 and 8 no longer depend on it, and the secretary opens its backlog row.

**Owner choices on the ideas (2026-12-07; RUL104: nothing was added to this plan except the phase 5 split):** phase 5 split chosen; the other four are not added now; the judge score will store the model and rubric revision (in the phase 5 plan).

| Idea | Problem and evidence | Benefit |
|---|---|---|
| Split phase 5 (judge) into its own plan | Judge is the costliest and riskiest phase; the gate needs only deterministic cases (VE-D3); the land door is congested (throughput not measured). Changes the settled shape | Smaller plan, suite and gate arrive sooner |
| `eval-uncovered` finding (non-blocking) | A gate that says nothing when a subject has no suite looks like "safe"; hypothesis, no incident yet | Shows which subjects are unmeasured |
| Memoize results by suite digest, `subjectRev`, model revision | System is congested and one change launches up to cases x k x seat runs; saving not measured | Quota and time |
| Recalibrate the judge when model or rubric changes | Judge scores drift; minimum in scope is storing the model and rubric revision with the score | Trustworthy judge numbers |
| Enforcement beyond skill text | A change that does not pass through lead or validating skips the gate; VE-D3 keeps the gate out of `release check`, so this reverses a settled decision | The gate cannot be skipped silently |

## Acceptance criteria

1. [core] Check contract and eval suite schemas load from the release payload and the project's `.fgos/`, refuse a
   malformed contract with a named error (unknown kind, missing `required`, duplicate id across sources), and have a
   golden fixture per kind (`cargo test -p fgos-execution --test check_contract`). Phase 1.
2. [core] The verify door runs a list of checks and returns `pass|fail|inconclusive|not-applicable` with
   expected/observed/evidence per check; `item.verify` and `capabilities.<cap>.verify` run as one `command` check;
   `runGoalCheck`'s own shell runner is deleted and its callers (`src/runner/merge.mjs`, `src/runner/loop.mjs`) and
   the case gate read the door's verdicts (`cargo test -p fgos-execution-engine --test checks --test unit_run`,
   `node --test test/runner/goal-check.test.mjs test/runner/merge.test.mjs test/runner/loop.test.mjs test/workflow/case-gate.test.mjs`). Phase 2.
3. [core] A suite is frozen (digest of suite, cases, contracts and grader files written once) before any trial;
   a run of an unfrozen or changed suite is refused; a fixture agent that reads or writes a case or grader file is
   refused by confinement or write scope and the trial is `fail` with `outOfScope` evidence
   (`node --test test/e2e/eval-runner.test.mjs`). Phase 4.
4. [core] `fgos eval run` runs each case k times through Workflow units bound by `fgos run`, each trial in a fresh
   worktree; a run whose `cases x k x seat launches` exceeds `eval.maxTrialLaunches` is refused before the first
   trial (`node --test test/e2e/eval-runner.test.mjs test/workflow/eval/*.test.mjs`). Phase 4.
5. [core] `fgos.eval.check` and `fgos.eval.trial` are declared kinds written through the record v2 write door;
   `fgos metrics eval record|list` write and read records; `fgos metrics eval migrate` copies old
   `.fgos/observe/evals/` shards once; `packages/observe/rust/src/eval_journal.rs` and
   `packages/observe/contracts/observe.eval.v1.json` are deleted (`cargo test -p fgos-observe`). Phase 3.
6. [core] `fgos metrics query --def core/eval/observe/definitions` returns pass^k and pass@k per suite and per subject
   revision, and tokens per verified success, with the exact numbers of a golden record fixture
   (`cargo test -p fgos-observe --test eval_definitions`). Phase 3.
7. [core] A deterministic hard-gate case below its suite's `passK` yields a blocking finding in the `fgos eval run
   --json` answer; a judge-graded case below it yields a non-blocking finding; `core/skills/fgos-lead/SKILL.md` and
   `domains/coding/skills/fgos-coding-validating/SKILL.md` run `fgos eval run --affected-by <base>` when the change
   touches a suite's subjects and say the blocking finding needs an owner answer to dismiss
   (`node --test test/workflow/eval/gate.test.mjs`; `npm run build:skills` leaves no diff). Phase 6.
8. [core] The `judge` kind grades each rubric dimension in its own read-only seat, answers `unknown` as
   `inconclusive`, and the suite `core/eval/suites/judge-calibration/` (outputs with known right and wrong labels)
   reports false pass and false reject for at least one judge through the `verifier-confusion` definition
   (`cargo test -p fgos-execution-engine --test checks`; host step "judge calibration run"). Phase 5. Moved with phase 5 to its own plan (owner, 2026-12-07); not part of this plan's done.
9. [core] A first regression suite for `fgos-routing` (`core/eval/suites/fgos-routing-regression/`) of a few cases from real
   failures, with at least one `shouldTrigger: false` case and a baseline run that withholds the subject, scored in
   `fgos metrics query` (host step "first suite run"). Phase 7. Growing it to 10-20 cases is [debt-ok].
10. [debt-ok] `test/live/mailbox-behaviour` runs on the shared engine (freeze, ceiling, pin); whatever does not move
    in this plan becomes a backlog row naming the remaining private pieces (L10). Phase 7.
11. [core] `npm test` and `cargo test --workspace` green on the integrated tree; every new behaviour has exactly one
    owning proof, and each retired test names its successor in the phase report (`fgos release check --worktree
    <integration worktree>`). Phase 8.
12. [core] A second component of a different kind than `fgos-routing` declares a suite and its contract as data only, and
    `fgos eval` runs it with no change to engine code; one owning proof (a fixture suite of that component). Council amendment 3.
13. [core] A diff that changes a suite, contract or grader together with its subject yields a blocking finding that only the owner
    can dismiss; an `inconclusive` caused by infrastructure never yields a blocking finding. Council amendment 5. Phase 6.
14. [core] The plan names the Rust entry points other components call (loader, verify door, scoring function, gate function) in its
    Authority map, and the component spec carries a paragraph with an example of declaring a suite for one's own component.
    Council amendment 6.

## Non-goals

- Steering measures 4/5/6 (separate backlog, OM-D6) and money cost (OM-D2; tokens only).
- A gate in `release check`, a change to L5 or to the land door (VE-D3).
- Inspect AI, promptfoo, DeepEval or Harbor as the core; importing their logs; executor routing from eval evidence
  (VE-D9, later road). A project may still call them through a `command` check.
- A `state` adapter for any other project's system: the kind runs a declared adapter command; projects write their
  own (discussion non-goals).
- A rule language beyond the six kinds (VE-D5): the escape hatch is `command` returning verdict JSON.
- Compiling prose rules into checks automatically: an agent drafts, a person reviews, then the contract is frozen
  (§6.4); no tool for it here.

## Authority map

`fgos authority locate` fails on the activated release (`layers.yaml: unknown field layerings`, the release lags the
checkout; discussion V10) and `npm run fgos:dev` cannot build from this read-only session. Rows below were read from
`packages/component-authority/model/*.yaml` at the base commit; the validating reviewer reruns `locate` once a
release reads `layerings`. Two contracts and one door are declared (`fgos authority declare --kind contract|door`,
no owner question needed); no new component or decision kind.

| New thing | Model row | Note |
|---|---|---|
| Check contract schema and loader (three sources) | `execution-core`, `declare: contract check-contract` | new file `packages/execution/contracts/check-contract.v1.json`; distinct from `execution/checks.v1` (doctor vectors) |
| Eval suite schema and freeze digest | `execution-core`, `declare: contract eval-suite` | loaded by the same loader |
| Verify door runs a list of typed checks with four-state verdicts | `execution-core`, `docs.runner/unit-run-result` | survivor: the door "run a verify under custody and classify it" (`packages/execution/engine/src/unit_run/verify.rs`); retired: `src/runner/goal-check.mjs` `runCommand` path |
| `human` check through the question store | `questions` | asks with `fgos questions ask`; unanswered is `inconclusive` |
| Eval runner (suite x k trials, ceiling) and `fgos eval` verb | `workflow`, `declare: door eval-run` | trials are Workflow units bound by `fgos run`; ceiling through the case frame (`src/workflow/case-frame.mjs`), not a second ledger |
| Hiding the frozen suite from the trial agent | `agent-confinement`, `execution-core` | narrows what a worker sees; no grant widened |
| Config key `eval.maxTrialLaunches` | `config` | `core/config-standard` + `core/config-schema` only |
| Record kinds `fgos.eval.check`, `fgos.eval.trial` and eval definitions | `observe`, `observe/observe.record.v2` | overlaps the eval journal: survivor: `observe/observe.record.v2`; retired: `packages/observe/contracts/observe.eval.v1.json`, `packages/observe/rust/src/eval_journal.rs` |
| Blocking-finding rule for hard-gate cases in lead and validating | `workflow`, `coding-domain` | skill text in `core/skills/fgos-lead` and `domains/coding/skills/fgos-coding-validating` |
| Verb routes and grants for `fgos eval` | `host-runtime/command-manifest`, `session-host/head-permissions.v1` | one `lead` row for `eval run` |

## Phases

> Council review 2026-12-07: the footprints of phases 4 and 6 below name Node paths and are superseded by amendment 1; the planner
> re-declares them for Rust crates placed at the tier `layers.yaml` allows. Order and the place of phase 5 follow the amendments above.

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Check contract and eval suite schemas](phase-01-check-contract-and-suite-schemas.md) | - | packages/execution/contracts/check-contract.v1.json, packages/execution/contracts/eval-suite.v1.json, packages/execution/contracts/fixtures/check-contract/**, packages/execution/rust/src/check_contract/**, packages/execution/rust/src/lib.rs, packages/execution/rust/tests/check_contract.rs, packages/component-authority/model/contracts.yaml, changelog.d/261201-2353-check-contract.md | 1 | ready |
| 2 | [Verify door runs typed checks](phase-02-verify-door-runs-checks.md) | 1 | packages/execution/engine/src/checks/**, packages/execution/engine/src/lib.rs, packages/execution/engine/src/unit_run/verify.rs, packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/tests/unit_run.rs, packages/execution/engine/tests/checks.rs, packages/execution/rust/src/loops/verify.rs, packages/execution/rust/tests/core_loops.rs, packages/git/node-addon/src/execution.rs, src/runner/goal-check.mjs, src/runner/merge.mjs, src/runner/loop.mjs, src/workflow/case-gate.mjs, test/runner/goal-check.test.mjs, test/runner/merge.test.mjs, test/runner/loop.test.mjs, test/workflow/case-gate.test.mjs, docs/platform/runner/contracts/unit-run-result.md, changelog.d/261201-2353-verify-door-runs-checks.md | 2 | ready |
| 3 | [Eval results on record v2 and definitions](phase-03-eval-records-and-definitions.md) | 1 | packages/observe/**, core/eval/observe/**, packages/component-authority/model/contracts.yaml, docs/platform/observe/spec.md, docs/how-to/compare-discussion-setups-with-metrics-eval.md, changelog.d/261201-2353-eval-records-on-record-v2.md | 2 | ready |
| 4 | [Eval runner and the fgos eval verb](phase-04-eval-runner.md) | 2, 3 | src/workflow/eval/**, test/workflow/eval/**, test/e2e/eval-runner.test.mjs, core/config-standard/eval.yaml, core/config-schema/eval.schema.yaml, packages/execution/engine/src/confinement/policy/**, packages/execution/engine/tests/confinement_policy.rs, apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-route-annotations.json, packages/host-runtime/rust/src/catalog.rs, src/cli/command-registry.mjs, test/rust-host/command-routes.test.mjs, test/cli/subcommand-flag-drift.test.mjs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/component-authority/model/doors/eval-run.yaml, docs/platform/workflow/spec.md, changelog.d/261201-2353-eval-run.md | 3 | ready |
| 5 | [Judge checker and its calibration suite](phase-05-judge-and-calibration.md) | 4 | packages/execution/engine/src/checks/judge.rs, packages/execution/engine/tests/checks_judge.rs, core/eval/suites/judge-calibration/**, core/eval/checks/judge-calibration.json, changelog.d/261201-2353-judge-checker.md | 4 | withdrawn |
| 6 | [Hard gate in lead and validating](phase-06-hard-gate-wiring.md) | 4, 7 | src/workflow/eval/gate.mjs, test/workflow/eval/gate.test.mjs, core/skills/fgos-lead/SKILL.md, domains/coding/skills/fgos-coding-validating/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, changelog.d/261201-2353-eval-hard-gate.md | 5 | ready |
| 7 | [First skill suite and mailbox-behaviour onto the engine](phase-07-first-suite-and-mailbox.md) | 4 | core/eval/suites/fgos-routing-regression/**, core/eval/checks/fgos-routing.json, test/live/mailbox-behaviour.live.mjs, test/live/mailbox-behaviour/**, scripts/lib/mailbox-behaviour-*.mjs | 4 | ready |
| 8 | [Integrate and gate](phase-08-integrate-and-gate.md) | 1, 2, 3, 4, 6, 7 | plans/261201-2353-verification-eval-engine/reports/** | 6 | ready |

Phase 1 is alone in wave 1 because phases 2 and 3 both read its schema and phase 3 also writes
`packages/component-authority/model/contracts.yaml`. Phases 2 and 3 share no file and run at once. Phase 4 needs the
door (2) and the record kinds (3), and is the single writer of the verb wiring hot files. Phases 5 and 7 run at once
in wave 4 (disjoint: the judge module and its suite vs the routing suite and the mailbox files); phase 7 never edits
`src/workflow/eval/**` so it cannot collide with phase 6, which depends on 5 for the judge-vs-deterministic split.
Phase 6 is the one writer of the skill sources and the generated skill surfaces (rebuilt by `npm run build:skills`).
Capabilities: phases 1-6 `code:implement`, phase 7 `code:implement`, phase 8 `code:test`. Footprint overlap checked
with `fgos resource-check --plan plans/261201-2353-verification-eval-engine`: accept, 8 units, 0 findings; its three
collisions (1x3 `contracts.yaml`, 2x5 `engine/src/checks/**`, 4x6 `src/workflow/eval/**`) are each between a phase
and one that depends on it, so they never run at once. `node scripts/plan-contract-check.mjs` could not read the
authority model on the activated release (the V10 `layerings` lag); it reported no other error, and every row id in
the Authority map was checked by hand against `packages/component-authority/model/*.yaml`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| judge calibration run (phase 5, spends quota within `eval.maxTrialLaunches`) | fgos eval run judge-calibration --k 3 --json | lead |
| first suite run with skill (phase 7, spends quota within the ceiling) | fgos eval run fgos-routing-regression --k 3 --json | lead |
| first suite baseline without skill (phase 7) | fgos eval run fgos-routing-regression --k 3 --baseline no-skill --json | lead |
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

Council review 2026-12-07: a Node adapter that only opens a Workflow case would be a new-code exception to the owner's Rust rule; it
is allowed only if the check in amendment 1 shows it is unavoidable, and then it needs the owner's written approval and an expiry.
The owner answered the council questions in chat on 2026-12-07 (all nine answers A; DISCUSSION section 8.7), so no owner question is open and no thin Node adapter is pre-approved: if a trial turns out to need a case, the plan asks the owner first (VE-D14).

Before the council review: The model spend of the two eval runs is bounded by the ceiling the discussion approved in principle (VE-D7);
the confinement change only hides more from a worker; the declares are a contract and a door, which need no owner
question; no component, decision kind, locked law or irreversible step.

### Split

Parallel phases by file boundary in one release: each phase is reversible by reverting its merge, and nothing touches
state outside its worktree before it lands except the phase 5 and 7 eval runs, whose only outside effect is records
in the event store and spent quota.

## Owner questions

None. The shape was answered A/A/A on q-sg7zamcu7f, q-q6mbuw7qgb and q-mwswnxqfrq (2026-12-01, in chat, relayed by
the shaper; the store still listed them open when this plan was written, which the secretary owns).

## Risks and rollback

- **The gate is a soft control (owner choice, 2026-12-07).** It runs because the lead and validating skill text tells the agent to run it; a
  change that does not pass through those two skills skips it. VE-D3 keeps the gate out of `release check`; reversing that is not part of this plan.
- **A standalone trial may not count against the quota ledger (council, unverified).** If a run with no case is not counted by the
  ceiling ledger VE-D7 requires, the runner must open a case through the admission port instead; verify before phase 4.
- **`subjectRev` for agent and instruction is undesigned (council).** An instruction is rendered from several sources; the revision must
  be defined per kind before criterion 12 can be proved.
- **Query language may not express pass^k (phase 3).** pass^k needs "all k trials of a case passed" grouped by case,
  then a rate over cases. Proof point for validating: phase 3 first writes the definition against the existing
  aggregates; if it cannot, it adds one generic group aggregate (`all`/`any` over a boolean field) to
  `packages/observe/rust/src/query/aggregate.rs`, never an eval-specific branch (OM-D5: Observe does not know eval).
- **Hiding the suite from the trial (phase 4).** The frozen copy lives under `.fgos/runtime/eval/<evalRunId>/` in the
  main root. If the bwrap policy does not already hide it, phase 4 adds that root to the confinement's hidden paths
  and proves it with the e2e read attempt; a read that succeeds fails the criterion, never passes with a note.
- **Verify door callers (phase 2).** `runGoalCheck` is used by merge, land re-verify and the runner loop; a changed
  result shape breaks them silently. Phase 2 runs GitNexus impact on `runGoalCheck`, `run_verify`,
  `verify_command_of` first and moves every caller in the same change (L10); a caller it cannot move stops the phase.
- **Judge cost and drift (phase 5).** A judge seat spends quota on every graded trial; calibration runs once in the
  host step under the ceiling. A judge that fails calibration is marked untrusted in the report, never used for a
  hard gate (VE-D3, VE-D8).
- **`fgos authority declare` on the active release.** It may fail like `locate` (V10). The phase then runs it through
  `npm run fgos:dev -- authority declare` in its worktree; editing the model files by hand is not allowed.
- **Rollback.** Each phase is one branch; revert its merge on main. Reverting phase 3 after its migration leaves
  copied records that the old journal reader ignores; the old shards are not deleted by the migration, so the old
  reader still works after a revert. Reverting phase 2 restores the one-command verify; no stored data depends on it.
