---
contract: plan-v1
title: "Value facts at the stage that knows them: intake fills mission and tier, discover fills effort and risk, the sweep verb is retired"
status: running
blockedBy: []
footprint:
  - plans/261222-1138-value-facts-intake-discover/
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/choose.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/backlog_classify.rs
  - apps/fgos/src/wiring/value_classify.rs
  - apps/fgos/src/main.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/backlog_door_schema.rs
  - apps/fgos/tests/choose_verb.rs
  - apps/fgos/tests/value_classify.rs
  - apps/fgos/tests/all.rs
  - packages/choice/rust/src/kinds.rs
  - core/choice/kinds.yaml
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/git/contracts/mutation-census.v1.json
  - test/rust-host/fixtures/store-declaration-vectors.json
  - core/skills/_shared/value-facts.md
  - core/skills/fgos-clarifying/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
  - core/task-specs/fgos-clarifying.md
  - domains/coding/skills/fgos-coding-discovering/SKILL.md
  - domains/coding/skills/fgos-coding-exploring/SKILL.md
  - domains/coding/task-specs/judge-ambiguity.md
  - docs/platform/work-state/spec.md
  - docs/platform/choice/spec.md
  - changelog.d/261222-1138-value-facts-intake-discover.md
  - apps/fgos/tests/backlog_checkpoint.rs
  - packages/work-item/contracts/work-item-refusals.v1.json
  - packages/choice/rust/src/choose.rs
  - packages/choice/rust/tests/kinds.rs
  - test/skills/fgos-clarifying.test.mjs
  - .agents/skills/
  - .claude/skills/
  - plugins/fgOS/skills/
  - core/skills/fgos-cook/references/case-and-doors.md
  - core/skills/fgos-routing/SKILL.md
  - domains/coding/skills/fgos-coding-exploring/references/re-entry-from-planning.md
  - apps/fgos/Cargo.toml
source:
  - p-zsfhrpi7y4
created: 2026-12-22
lead: head:lead-forgent-261222-1138-value-b59b3
host: fg-server-sqs7es
base: f60d51ce78a6d54a638a907845d9366d760c6d27
---

# Value facts at the stage that knows them

Owner decisions of 2026-12-22 (chat with the owner, recorded here so a stranger agent needs no history):

- **D1.** Intake owns its whole job. `fgos-clarifying` enriches the text, fills `mission` and `tier`, and opens the row itself when the intent is clear (`domain` stays the routing answer the secretary reads from the skill; `backlog add` carries no domain field and this plan does not add one); the secretary only calls it and receives the row id. When the intent is unclear it asks the person and opens nothing (the old reason for "verdict only", no item yet, holds only for that case).
- **D2.** Discover always runs. It decides itself how much to research and always ends by writing `effort` and `risk` on the row. It runs one standing footprint question (which files and components the change touches) even when nothing is ambiguous, because its own rule forbids judging without real evidence and a clear request otherwise has none. An `unclear` verdict writes no effort or risk.
- **D3.** Exploring refreshes effort and risk at its end by calling the shared evaluation (the footprint refresh goes through the research helper; exploring still does not research implementation, shape or split).
- **D4.** One shared evaluation, not a new verb: a fragment `core/skills/_shared/value-facts.md` plus the doors that exist (`fgos choose`, `fgos backlog set`, and `fgos backlog add` with a new optional `value` block). Mapping: effort from discover's `size` (light S, standard M, heavy L); risk from discover's `rigor` (low low, standard medium, high and critical high), with `fgos gate risk` on the footprint paths as the mechanical input.
- **D5.** The model stays as a prior (kinds `row-mission`, `row-tier`, `row-effort`, `row-risk`); the skill's own judgment is final and a different pick is recorded with `fgos choose settle`, which measures the model. The options of those kinds move into the kind builder so `fgos choose` can ask them directly.
- **D6.** The sweep verb `fgos backlog classify` is retired in this plan (one door, no temporary period): old rows are backfilled once by a throwaway script (mission and tier only), then the verb, its code, tests, contract text and census rows are deleted.
- **D7.** `backlog add` takes an optional `value` block, recorded with the row in one write (one lock hold, one event batch).
- **D9.** (Replaced by D10.) Workers that run discover and exploring are granted `fgos choose` and `fgos choose settle` (owner answer A, question q-oiodg6j3qv, 2026-12-22); no other grant changes.
- **D10.** The session that dispatches discover writes effort and risk with `fgos backlog set`, from the assessment and evidence the worker returns; exploring writes them in its own session; neither asks the decision model, so D5 holds for mission and tier only, and no grant changes (owner answer C, question q-lq3qxp5gkp, 2026-12-22). Why and what it costs: `reports/decision-d10-dispatcher-writes.md`.
- **D8.** The gate `validateApprove` is untouched: it decides from the plan's real paths after planning; row facts do not feed it. Renaming it to `planApprove`, and the question of how autonomous a fully specified item may be, are separate items.

## Outcome

A new row reaches the backlog with its domain, mission and tier set at intake, gains effort and risk when discover has looked at the code, and refines them after exploring. Facts carry their evidence and level of evidence. No sweep verb exists; old rows have mission and tier from a one-time backfill and unknown effort and risk until discover reaches them. One document says how to judge each fact.

## Acceptance criteria

1. [core] `fgos backlog add --input` with an optional `value` block creates the row and its facts in one write; unknown values and a missing evidence text are refused with the value-fact codes `fgos backlog set` already uses, and create no row. Proof: tests in `apps/fgos/tests/backlog_door.rs`, and the contract and the help manifest both describe the block (`apps/fgos/tests/backlog_door_schema.rs`).
2. [core] `fgos choose --kind row-mission|row-tier|row-effort|row-risk --text <t>` answers from the kind's own options; a kind with no options answers a reason other than `malformed`. Proof: tests in `apps/fgos/tests/choose_verb.rs` and the choice crate.
3. [core] `core/skills/_shared/value-facts.md` is the only place that holds the vocabularies, the size-to-effort and rigor-to-risk mapping and the write rules; the three skills cite it. Proof: the fragment carries the marker line `value-facts-mapping:` and `rg -n "value-facts-mapping" core domains` finds only that file (the regenerated copies under `.agents`, `.claude` and `plugins` excluded).
4. [core] `fgos-coding-discovering` always runs the footprint question, ends a clear verdict with effort and risk and their evidence, which its dispatcher (or the skill itself, in a session that can write) records with `fgos backlog set`, and an unclear verdict records none; its task spec says so (D10). Proof: the skill and task-spec text, the skill-assembly check inside `fgos coding test run --base <branch point>`.
5. [core] `fgos-clarifying` opens the row on a clear verdict with mission and tier through one `fgos backlog add`; `fgos-secretary` steps 1 and 2 call it and no longer carry the verdict. Proof: skill text and the affected tests.
6. [core] The backfill ran once over the open rows lacking mission or tier; its report `reports/backfill.md` gives asked, written, unsure and refused counts per fact and the coverage before and after, with coverage after not lower than before.
7. [core] `fgos backlog classify` is gone: the verb answers an unknown-subcommand refusal, and `rg -n "backlog_classify|value_classify"` finds nothing outside this plan, history and archive; the mutation census and the declaration vectors are regenerated.
8. [core] The work-state and choice specs and their decision history record D1 to D8; a changelog fragment exists.
9. [debt-ok] Tier reaches 80 percent of open rows after the backfill. Its remainder becomes a named debt row.
10. [core][live-proof: secretary] The first real intake after the release carrying this plan is activated opens a row with mission and tier set; the first discover run on a real row writes effort and risk with evidence.

## Non-goals

- Renaming the gate `validateApprove`; making the gate read row facts; deciding how far an item may run unattended (merge consent stays human).
- Fixing `fgos coding authority locate` noise, the `row_texts` id lookup (deleted with the sweep if nothing else calls it), the `fgos choose` reason wording beyond the missing-options case; each has its own backlog row.
- Backfilling effort and risk for old rows: discover fills them when it reaches a row.
- Any new verb.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| optional `value` block of `backlog add`, recorded as one write with the row | work-item | overlaps the `set` value path; survivor: work-item; the block reuses the same fact check and the same facts event, no second validation path |
| options of the `row-*` kinds in the kind builder | choice | moves the option builders out of `apps/fgos/src/wiring/value_classify.rs`; survivor: choice; retired: apps/fgos/src/wiring/value_classify.rs |
| shared fragment `core/skills/_shared/value-facts.md` | work-item | one place for vocabularies, mapping and write rules of the value facts |
| skill duties of intake, discover and exploring for value facts | work-item | the skills already own their stage; they gain a duty, no new stage or event kind |
| removal of the sweep verb `fgos backlog classify` | work-item | survivor: work-item; retired: apps/fgos/src/wiring/backlog_classify.rs |

The one-time backfill script is a scratch file under `.fgos/runtime/tmp/` and is never committed, so it has no row.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Facts and measure](phase-01-facts-and-measure.md) | - | plans/261222-1138-value-facts-intake-discover/reports/phase-01-facts.md | 1 | done |
| 2 | [backlog add takes value](phase-02-add-takes-value.md) | - | apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, packages/work-item/contracts/backlog-door.v1.json, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_checkpoint.rs, packages/work-item/contracts/work-item-refusals.v1.json | 1 | done |
| 3 | [Row kinds own their options](phase-03-kinds-own-options.md) | 2 | packages/choice/rust/src/kinds.rs, core/choice/kinds.yaml, apps/fgos/src/wiring/value_classify.rs, apps/fgos/tests/value_classify.rs, apps/fgos/tests/choose_verb.rs, docs/platform/choice/spec.md, packages/choice/rust/src/choose.rs, packages/choice/rust/tests/kinds.rs, packages/host-runtime/contracts/command-manifest.json | 2 | done |
| 4 | [Shared value-facts fragment](phase-04-shared-fragment.md) | 1, 3 | core/skills/_shared/value-facts.md | 3 | done |
| 5 | [Skills own their facts](phase-05-skills.md) | 2, 4 | core/skills/fgos-clarifying/SKILL.md, core/skills/fgos-secretary/SKILL.md, core/task-specs/fgos-clarifying.md, domains/coding/skills/fgos-coding-discovering/SKILL.md, domains/coding/skills/fgos-coding-exploring/SKILL.md, domains/coding/task-specs/judge-ambiguity.md, test/skills/fgos-clarifying.test.mjs, packages/session-host/contracts/head-permissions.v1.json, .agents/skills/, .claude/skills/, plugins/fgOS/skills/, `core/skills/fgos-cook/references/case-and-doors.md`, `core/skills/fgos-routing/SKILL.md`, `domains/coding/skills/fgos-coding-exploring/references/re-entry-from-planning.md` | 4 | done |
| 6 | [One-time backfill](phase-06-backfill.md) | 3 | plans/261222-1138-value-facts-intake-discover/reports/backfill.md | 3 | parked |
| 7 | [Retire the sweep verb](phase-07-retire-sweep.md) | 2, 5, 6 | apps/fgos/src/wiring/backlog_classify.rs, apps/fgos/src/wiring/value_classify.rs, apps/fgos/src/wiring/choose.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/main.rs, apps/fgos/tests/value_classify.rs, apps/fgos/tests/all.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, apps/fgos/tests/choose_verb.rs, packages/work-item/contracts/backlog-door.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/session-host/contracts/head-permissions.v1.json, packages/git/contracts/mutation-census.v1.json, test/rust-host/fixtures/store-declaration-vectors.json, `apps/fgos/Cargo.toml` | 5 | draft |
| 8 | [Integration, specs and closing](phase-08-integration-and-specs.md) | 1, 2, 3, 4, 5, 6, 7 | docs/platform/work-state/spec.md, docs/platform/choice/spec.md, changelog.d/261222-1138-value-facts-intake-discover.md, plans/261222-1138-value-facts-intake-discover/reports/closing.md | 6 | draft |

Phase 7 deletes `value_classify.rs` and its tests, and edits the contract and manifest text of the sweep verb; phases 2 and 3 own those paths earlier, in earlier waves, so no two phases of one wave overlap.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| ask the decision model about one open row for the one-time backfill (run as `npm run fgos:dev -- choose ...` until a release carrying phase 3 is active) | fgos choose --job value-backfill --text <row text> --kind row-mission --kind row-tier | secretary |
| write one backfilled fact with its evidence | fgos backlog set <row id> --mission <value> --tier <value> --evidence <text> --fact-source decide | secretary |
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| grant `choose` and `choose settle` to the workers that run discover and exploring | q-oiodg6j3qv |

Phase 1 confirms the exact persona block to edit.

### Split
One plan with phases in six waves: the facts measure and the add door first, then the kind builder (it shares the help manifest with the add door), then the fragment and the backfill together, then the skills, then the retirement, then integration. Chosen over several plans because phases 2, 5 and 7 share the contract text and the one decision record; the reverse path is `git revert` of the plan branch plus restoring the sweep verb, and nothing outside the repository is changed except the backfilled facts, which are events that a later `fgos backlog set` can correct.

## Owner questions

None open. Decisions D1 to D9 were answered by the owner in chat on 2026-12-22; the grant was q-oiodg6j3qv. D10 (q-lq3qxp5gkp) replaces that grant. The case frames and the validateApprove grant are q-r2q6omyomd.

## Risks and rollback

- Discover's footprint question costs one scoped research call per row; phase 1 measures it on five rows before the skill text relies on it.
- The model's effort answers were weak on title and body alone (6 of 20 rows sure); the plan keeps them only as a prior and records evidence level, so a weak value is visible and replaceable.
- Phase 7 deletes a verb the secretary was granted; if the backfill is not finished it must not start. Rollback is `git revert` of the phase commit.
- The contract and the help manifest are both edited by hand today and have drifted before (a separate row); phases 2 and 7 edit both in one change and the schema test guards them.
- Single revert path: revert the plan branch merge; backfilled facts stay (valid, with evidence) and can be corrected through `fgos backlog set`.
