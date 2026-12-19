---
contract: plan-v1
title: "Component-authority small fixes: approval by a settled decision, the worktree locate proof, and the closed architecture-gate remainder"
status: draft
priority: P1
blockedBy: []
source:
  - p-imqzfvepfo
  - p-43k6sgxn66
  - p-cpqkxefwga
  - p-xpd3c42wr7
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
4. [core] `fgos coding authority check --all --json` on the plan branch answers 0 violations, 0 problems,
   0 unchecked, and no exception with `changesNothing: true`. No path under `packages/run-supervisor/` appears in
   the violations, and `src/state/decision-question.mjs` and `src/runner/work-dispatch.mjs` are absent from
   `packages/component-authority/model/components.yaml`. The output is kept in
   `reports/authority-check-all.json` and cited in the closing report as the evidence that closes p-xpd3c42wr7.
5. [core] The closing report names p-bvyl3pda2x as split out, why (the locked decision above), and its
   `depends-on p-y6kt3hpykj` link.
6. [core] The closing gate `fgos release check --worktree <plan worktree>` answers `noNewRed` against the branch
   point.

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
| 1 | [Approval by a settled discussion decision](phase-01-approval-by-settled-decision.md) | - | domains/coding/rust/src/authority/declare.rs, domains/coding/rust/src/authority/verb.rs, domains/coding/rust/src/host.rs, domains/coding/pack.yaml, domains/coding/skills/fgos-coding-shaping/SKILL.md, domains/coding/skills/fgos-coding-implement/SKILL.md, core/skills/_shared/plan-contract.md, docs/platform/component-authority/spec.md, changelog.d/261219-2306-authority-declare-approved-by-settled-decision.md, .agents/skills/, plugins/fgOS/skills/ | 1 | draft |
| 2 | [Locate and model in a stripped worktree: extend the owning proof](phase-02-worktree-locate-proof.md) | - | domains/coding/rust/tests/authority_verb.rs | 1 | draft |
| 3 | [Integration, architecture-gate evidence and close](phase-03-integration-and-close.md) | 1, 2 | plans/261219-2306-component-authority-small-fixes/reports/ | 2 | draft |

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
Phases 1 and 2 have disjoint footprints and run in parallel in wave 1. Phase 3 integrates on the plan branch,
records the evidence that closes p-xpd3c42wr7, and runs the closing gate. p-bvyl3pda2x is split out of the plan, not
staged.

## Owner questions

None. The settled-decision reference form (`discussion:<ds-id>#<D-ID>`) is decided here: it names its discussion, so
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
