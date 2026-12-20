---
contract: plan-v1
title: "Component-authority small fixes: approval by a settled decision, the worktree locate proof, and the closed architecture-gate remainder"
status: done
priority: P1
blockedBy: []
source:
  - p-imqzfvepfo
  - p-43k6sgxn66
  - p-cpqkxefwga
  - p-xpd3c42wr7
  - p-xtgvunuvxy
  - p-iumxmviudu
  - p-f7u5gghxz5
keepOpen:
  - p-iumxmviudu
footprint:
  - plans/261219-2306-component-authority-small-fixes/**
  - domains/coding/rust/src/authority/declare.rs
  - domains/coding/rust/src/authority/verb.rs
  - domains/coding/rust/src/host.rs
  - domains/coding/rust/tests/authority_verb.rs
  - domains/coding/pack.yaml
  - domains/coding/skills/fgos-coding-shaping/SKILL.md
  - domains/coding/skills/fgos-coding-implement/SKILL.md
  - core/skills/_shared/plan-contract.md
  - docs/platform/component-authority/spec.md
  - changelog.d/261219-2306-authority-declare-approved-by-settled-decision.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/system-architecture/history/**
  - docs/knowledge/decisions-index/decision-record.md
  - docs/platform/README.md
  - docs/platform/holder-lock/spec.md
  - docs/platform/host-invocation-routing/README.md
  - docs/platform/host-invocation-routing/verification/source-preservation-audit.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/process/spec.md
  - docs/platform/runner/README.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/ui-spec/README.md
  - packages/component-authority/model/components.yaml
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/workflow/spec.md
created: 2026-12-19
---

# Component-authority small fixes

## Outcome

The backlog row p-imqzfvepfo grouped five component-authority rows that need no design discussion. Reading each row
against the code at 3da80f8a50 changed the picture, and the plan is shaped to what is really left:

- **p-zzljnwthbk** is already `done`, closed by plan `261219-1050-fast-p-zzljnwthbk`. It is not in this plan.
- **p-43k6sgxn66** is real work. `fgos coding authority declare --kind component` takes `--approved-by` only as an
  answered owner question (`domains/coding/rust/src/authority/declare.rs`, `require_answered`). After this plan it
  also takes a decision a settled discussion recorded, written `discussion:<ds-id>#<D-ID>`. It is accepted only when
  the work-item record says the discussion is `settled` and its "Quyết định đã chốt" table (DISCUSSION.md section 4,
  `core/skills/fgos-shaping/SKILL.md`) holds that D-ID. A question id works as before.
- **p-cpqkxefwga** was fixed in code at ee9ee6893e (2026-12-14, row p-yncm5wec4t): `model_dir` reads the main
  checkout's configuration when a linked worktree carries no project config, and joins a model directory outside
  `.fgos/` to the worktree's own tree. Run on 2026-12-19 in linked worktrees
  `261213-0816-fast-lane-and-unblocking-p04` and `261124-1026-harden-next-round`, `locate` answered 19 matches,
  not `inactive`. The owning proof covers only `render`
  (`domains/coding/rust/tests/authority_verb.rs`,
  `a_linked_worktree_without_its_own_project_config_reads_the_model_its_main_checkout_configures`). This plan
  extends that same test to `locate` and `model`, which go through the same `model_dir` door.
- **p-xpd3c42wr7** is already met on main and needs only its evidence recorded. Item (1) is closed by the hexagon
  order change recorded in `docs/platform/component-authority/spec.md` (decision "Thứ tự `hexagon` đổi ...",
  infra may import kernel). Item (2) is closed because the two exception lines that change nothing were deleted and
  are absent from `packages/component-authority/model/components.yaml`. On 2026-12-19
  `fgos coding authority check --all --json` answered 0 violations, 0 problems, 0 unchecked and 19 exceptions, none
  with `changesNothing: true`.
- **p-bvyl3pda2x** is split out, not decided here (row p-imqzfvepfo: "a row that turns out to need a design decision
  is split out and reported"). Its Done when ("the checker judges Cargo dependencies on the files that use them and
  skips a root that holds only module lines") reverses the locked decision "Crate root chỉ khai module lấy giá trị
  chung của các module, hoặc `entry`" (`docs/platform/component-authority/spec.md`, owner answer q-s74xar5r3e A),
  which rejected changing the checker ("Không đổi checker ... phương án B, bị từ chối"). Moving Cargo edges onto the
  files that use them is row p-y6kt3hpykj, which itself waits on a measure and an owner decision. p-bvyl3pda2x is
  linked `--depends-on p-y6kt3hpykj` through the work-item door and stays open.

Two rows were linked as children of p-imqzfvepfo on 2026-12-19, after the first version of this plan:

- **p-xtgvunuvxy** (clean `component-boundary.md` and `architecture-map.md`) is in this plan as its own phase 4. Its
  files are documentation only and are disjoint from phases 1 and 2. Two of its four Done-when items are already met
  on main. Plan `261127-1247-component-authority-layerings` is `done`, and all 54 model components carry a
  `summary`. `architecture-map.md` §3 already renders the layerings from `layers.yaml`. What is left is the reduction.
  About 1070 lines of `component-boundary.md` and about 1000 lines of `architecture-map.md` are verbatim "source
  carriage" of old documents. That carriage moves verbatim to history snapshots, following the pattern the file
  already uses, and the generated blocks stay. Only one inbound link points into the carriage of
  `component-boundary.md`, and a few point into that of `architecture-map.md`; phase 4 repoints them. This is larger
  than a small fix, but it needs no design decision: CAS-D25 (ds-zfqskcns7j §4 row 26) already settled that this
  content overlaps the model. Where a carried passage still states a live fact that its owning spec lacks, the
  phase reports it as named debt and does not rewrite the spec (criterion 9, `[debt-ok]`).
- **p-iumxmviudu** (platform-foundations has no code left) was a model decision, not a mechanical fix. The
  status-without-code check already passes. The owner answered q-ah2p6wkbyp with A on 2026-12-19: retire the row.
  Phase 5 retires it through `declare`. Its helpers already live in the T0 components durable-file,
  canonical-json, yaml-document, write-scope and process. The laws L1-L10 stay in
  `docs/platform/platform-foundations.md`, which the row keeps as its spec, so its names still resolve there.

## Acceptance criteria

1. [core] `declare --kind component --approved-by discussion:<ds-id>#<D-ID>` writes the row when the discussion's
   status fact is `settled` and its section 4 holds the D-ID. It refuses `approval-not-settled` when the discussion
   is not settled, and `approval-not-answered` when the discussion or the D-ID is unknown, and it writes nothing on
   either refusal. An answered `q-` id still approves, and an open or unknown one is still refused. Proof: one test
   in `domains/coding/rust/src/authority/declare.rs` (`cargo test -p fgos-coding authority::declare`), extended from
   the existing approval test, plus a unit test of the adapter's pure reading of the status and the section 4 text in
   `domains/coding/rust/src/host.rs`.
2. [core] The verb's help (`domains/coding/pack.yaml`), the component-authority spec (the declare rules near "A new
   component always requires project owner approval") and the skills that name `--approved-by <q-id>` name both
   forms, and a `changelog.d/` fragment says so. Proof: `rg -n "approved-by" domains/coding/pack.yaml
   docs/platform/component-authority/spec.md domains/coding/skills core/skills/_shared/plan-contract.md` shows the
   decision form.
3. [core] In a linked worktree stripped of its project config, `authority locate` answers matches and not
   `authority: inactive`, and `authority model` answers the model, both read from that checkout. Proof: the
   extended owning test in `domains/coding/rust/tests/authority_verb.rs`
   (`cargo test -p fgos-coding --test authority_verb a_linked_worktree_without_its_own_project_config`).
4. [core] (narrowed by the owner's answer A to q-wlxtbhslmg, 2026-12-20: the one violation questions-to-event-store is
   outside this plan, row p-cp5ucx45gk) `fgos coding authority check --all --json` on the plan branch answers no violation
   under `packages/run-supervisor/`, no problem, 0 unchecked, no new violation, and no exception with `changesNothing: true`. No path under `packages/run-supervisor/` appears in
   the violations, and `src/state/decision-question.mjs` and `src/runner/work-dispatch.mjs` are absent from
   `packages/component-authority/model/components.yaml`. The output is kept in
   `reports/authority-check-all.json` and cited in the closing report as the evidence that closes p-xpd3c42wr7.
5. [core] The closing report names p-bvyl3pda2x as split out, why (the locked decision above), and its
   `depends-on p-y6kt3hpykj` link.
6. [core] The closing gate `fgos release check --worktree <plan worktree>` answers `noNewRed` against the branch
   point.

7. [core] `component-boundary.md` keeps only its own sections (purpose, update rule, generated ownership rows, how
   to change, related files) and one provenance pointer. `architecture-map.md` keeps its own sections and its three
   generated blocks, and repeats no table the generated blocks render. The moved carriage is verbatim in
   `docs/platform/system-architecture/history/`. Proof: `fgos coding authority render --check` is clean, and the
   line counts before and after are in the phase 4 report.
8. [core] Every inbound link into either document resolves after the move. Proof: the anchor-resolution output in
   `reports/phase-04-inbound-links.md`.
9. [debt-ok] Each carried passage that states a live fact its owning spec lacks is listed in
   `reports/phase-04-live-facts.md`. That list goes into the closing report as named debt.

10. [debt-ok] (dropped by the owner's answer A to q-wlxtbhslmg, 2026-12-20: the declare door refuses `retired`; phase 5 withdrawn, row p-iumxmviudu kept open) The model row `platform-foundations` is `retired`, with a reason that names q-ah2p6wkbyp and the five T0
    components. The retirement is written through `fgos coding authority declare --update`. `render --check` is
    clean. The governance decision-scope table still routes `platform-foundations` and its two aliases to
    `docs/platform/platform-foundations.md`. `authority check --all` answers 0 violations and 0 problems. Proof:
    the phase 5 report.

## Non-goals

- p-bvyl3pda2x and p-y6kt3hpykj: the checker's Cargo-edge placement and the crate-root rule stay as the locked
  decision says.
- Accepting a bare `D-ADR####` with no discussion named. A scan of every discussion to find the id is not built;
  the reference names its discussion.
- Any change to how discussions record decisions, or a new decision store or verb. The retired `fgos decision` verb
  is not brought back.
- The other component-authority rows the parent row lists as needing design (p-2lb5zjj7wq, p-prmd22ehtl,
  p-iumxmviudu, p-ldv3buicjb, p-cgsag7jzju, p-c6au2dlxpt, p-xtgvunuvxy).
- Search-space ranking falling back to `text` when the worktree's `.fgos/runtime` is read-only (seen while checking
  p-cpqkxefwga, answered in `ranking.reason`; it is not this row's behaviour).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| approval of a new component by a settled discussion's decision (`Approvals` port gains a decision read; `require_answered` becomes the one approval check for both forms) | `component-authority` | extends the existing declare door and its `Approvals` port in place, no new port or module; at: domains/coding/rust/src/authority/declare.rs |
| the host adapter that reads the discussion's status fact (`backlog show discussion:<id>`) and its section 4 | `component-authority` | extends `HostApprovals` in place; reuses the host's own verbs through the existing `ask` door; at: domains/coding/rust/src/host.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Approval by a settled discussion decision](phase-01-approval-by-settled-decision.md) | - | domains/coding/rust/src/authority/declare.rs, domains/coding/rust/src/authority/verb.rs, domains/coding/rust/src/host.rs, domains/coding/pack.yaml, domains/coding/skills/fgos-coding-shaping/SKILL.md, domains/coding/skills/fgos-coding-implement/SKILL.md, core/skills/_shared/plan-contract.md, docs/platform/component-authority/spec.md, changelog.d/261219-2306-authority-declare-approved-by-settled-decision.md, .agents/skills/, plugins/fgOS/skills/ | 1 | done |
| 2 | [Locate and model in a stripped worktree: extend the owning proof](phase-02-worktree-locate-proof.md) | - | domains/coding/rust/tests/authority_verb.rs | 1 | done |
| 4 | [Reduce component-boundary.md and architecture-map.md to their own content](phase-04-boundary-docs-cleanup.md) | - | docs/platform/component-boundary.md, docs/platform/architecture-map.md, docs/platform/system-architecture/history/, the ten files that link into either document's anchors (plan footprint) | 1 | done |
| 5 | [Retire component platform-foundations](phase-05-retire-platform-foundations.md) | 4 | packages/component-authority/model/components.yaml, the seven render targets (generated blocks only) | 2 | withdrawn |
| 3 | [Integration, architecture-gate evidence and close](phase-03-integration-and-close.md) | 1, 2, 4, 5 | plans/261219-2306-component-authority-small-fixes/reports/ | 3 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| record the architecture-gate evidence on the plan branch | fgos coding authority check --all --json | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land <plan branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Phases 1, 2 and 4 have disjoint footprints and run in parallel in wave 1. Phase 4 is documentation only. It is a
phase of its own, not folded into a code phase, because its files and its proof differ from the rest. Phase 5 runs
in wave 2, after phase 4, because `render` rewrites the generated blocks of the two documents that phase 4 moves.
Phase 3 closes in wave 3. Phase 3 integrates on the plan branch,
records the evidence that closes p-xpd3c42wr7, and runs the closing gate. p-bvyl3pda2x is split out of the plan, not
staged.

## Owner questions

- q-ah2p6wkbyp (answered 2026-12-19, option A): retire component platform-foundations. Phase 5 does it.

Nothing else is asked. The settled-decision reference form (`discussion:<ds-id>#<D-ID>`) is decided here: it names its discussion, so
it is checked against two existing facts (the status fact and section 4) with no scan and no new store, and it covers
both minted `D-ADR####` ids and older discussion-local ids. Per the owner's message of 2026-12-19, the plan stays
`draft` and is not set `ready` by the planner.

## Risks and rollback

- **The discussion file is found by its id.** The adapter finds `<discussions dir>/<ds-id>-*/DISCUSSION.md`, where
  the parent directory is the one `fgos convention path --kind discussion --type <ds-id> --slug x` names (checked
  2026-12-19: `plans/discussions/ds-aj3jnoasai-x/DISCUSSION.md`), not a hard-coded `plans/discussions`. No match,
  or more than one, is refused `approval-not-answered` naming the reference.
- **Section 4 parsing.** On 2026-12-19, 98 of 98 discussions head section 4 "Quyết định đã chốt" (97 numbered
  `## 4.`) with a `| ID | ... |` table. The adapter matches the D-ID as a row's first cell under that heading, up to
  the next `## ` heading. A D-ID not found is refused, never guessed. The unit test covers a hit, a miss, and a D-ID
  mentioned only outside section 4.
- **Two host calls per approval.** This adds latency only to `declare` of a new component, a rare call.
- Rollback: revert the plan branch's land commit. Phase 3 writes only reports.
