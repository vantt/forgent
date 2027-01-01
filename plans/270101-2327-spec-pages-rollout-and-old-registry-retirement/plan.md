---
contract: plan-v1
title: "Every component in the new page form, every old knowledge page placed, and the old registry gone"
status: draft
blockedBy:
  - 270101-2325-documentation-register-and-spec-pages
source:
  - plans/discussions/ds-xvbzxso6sc-three-kinds-of-project-knowledge/DISCUSSION.md
  - p-xfmgdaml2u
created: 2027-01-01
footprint:
  - plans/270101-2327-spec-pages-rollout-and-old-registry-retirement/**
  - docs/**
  - packages/documentation/**
  - packages/component-authority/model/**
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/**
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/rust/tests/**
  - packages/host-runtime/contracts/**
  - packages/host-runtime/rust/src/catalog.rs
  - packages/config/**
  - apps/fgos/src/**
  - apps/fgos/tests/**
  - core/skills/**
  - core/config-standard/**
  - core/config-schema/**
  - domains/coding/skills/**
  - domains/coding/task-specs/**
  - test/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - changelog.d/270101-2327-old-knowledge-registry-retired.md
  - Cargo.lock
specImpact:
  - { page: docs/platform/documentation/spec.md, effect: change }
  - { page: docs/platform/documentation/subcomponents/document-identity/spec.md, effect: change }
  - { page: docs/platform/documentation/subcomponents/doc-checks/spec.md, effect: change }
---

# Spec pages for every component, and the end of the old registry

Mode: high-risk. Flags: deletion of pages, removal of verbs and of a store reader, every component's spec. `standard` would not cover removing a public verb family.

"The discussion" is `plans/discussions/ds-xvbzxso6sc-three-kinds-of-project-knowledge/DISCUSSION.md`. **This plan is deliberately a draft.** KD-D21 wants the owner to see the pilot of
`plans/270101-2325-documentation-register-and-spec-pages/plan.md` ("the first plan") first. The first plan's last phase corrects the sizes and the phases here from what the pilot measured, and asks for approval. Nothing
below is an estimate anyone measured yet.

## Outcome

Every top-level component has its own short page and, where it needs them, topic pages; its history stands in `decisions/`. Every one of the old knowledge pages has a line saying where it went. The hand-kept
registry, its verbs and the 12-field header for Spec pages no longer exist.

## Facts found while planning

- 17 specs are longer than 10,000 words: `supervision` (done by the first plan), `git` 74,470, `agent-mailbox` 48,279, `work-state` 40,337, `runner/subcomponents/h-6979005beaf7` 33,706,
  `packaging-distribution` 31,229, `workflow` 27,771, `run-supervisor` 25,093, `session-host` 17,475, `agent-confinement` 17,408, `holder-lock` 16,223, `document-identity` 14,922, `config` 13,611,
  `identity` 12,294, `component-authority` 11,922, `runner` 10,909, `seat-binding` 10,507 (`wc -w`, 2027-01-01).
- `docs/knowledge` and `docs/explanation` hold 468 pages; the pilot sorts about 25. The registry holds 479, so 11 stand elsewhere or are missing.
- Five top-level components share `component-boundary.md` and three share `runner/spec.md`; each gets its own page (KD-D24). `component-boundary.md` also holds generated views, which stay.
- The registry lives as events in the store. Events already written stay readable by the store; what goes is the verbs, the fold and the checks.
- No text was read for content yet: which page belongs to which component is unknown until phase 1.

## Approach

One component at a time, Area after Area, with the method, ledger and second reader of the pilot (KD-D17, D21). Phase 1 only reads: it gives each old page a component, so that each later phase brings home both its
spec and its old pages in one go and leaves no temporary link, copy or orphan. Phases run one after another because every one corrects links in other components' pages. Inside a phase, components are its slices.
Before a phase starts, the lead checks the catalog for running changes on its components and takes another Area first when one is being edited.

**Rejected.** All specs at once: two writers would correct the same links. Specs first and old pages later: the same pages would be opened twice, and KD-D21 puts both in one pass. Keeping the verbs as readers of the
old registry: a second list of documents beside the catalog.

| Part | Risk | What proves it |
|---|---|---|
| A true statement is lost in moving over 400,000 words | high | the ledger per component and the second reader's sample, as in the pilot |
| A running plan edits a spec while it is split | high | the check before each phase, and the ledger used to place late edits |
| Something still reads the old registry | medium | `rg` for each verb and module in phase 13, and the built host's help |
| An old page a reader needs is deleted | medium | its ledger row names the reader considered; git keeps the page |

## Acceptance criteria

1. [core] Each of the 479 old pages has a line saying where it went, written before any deletion. Proof: the ledgers against the registry's list taken in phase 1.
2. [core] The other 16 long specs are split; no statement about the present is lost without a reason. Proof: one ledger per component and the second reader's results.
3. [core] Every Spec page uses the new frontmatter. Proof: the catalog's findings and `fgos doc check --all`.
4. [core] The old registry and every way to write it are gone: no code, skill or workflow reads or writes it. Proof: the searches of phase 13 and the affected tests.
5. [debt-ok] Each page is inside the size range the pilot chose, or its ledger says why not.

## Non-goals

Rewriting Views for style. New Areas, or moving components between Areas. Removing old events from the store.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Component pages and topic pages | documentation | each page's facts stay with its own component |
| Removal of topics, document slots, attest and handoff | document-identity | survivor: documentation; retired: packages/documentation/rust/src/knowledge/fold.rs |

## Phases

Phase files are written by the last phase of the first plan, once the sizes are known.

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Give every old page a component; read only | - | plans/270101-2327-spec-pages-rollout-and-old-registry-retirement/reports/** | 1 | draft |
| 2 | Nền tảng | 1 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 2 | draft |
| 3 | Mã nguồn | 2 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 3 | draft |
| 4 | Work and Workflow Engine | 3 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 4 | draft |
| 5 | Điều phối, without supervision | 4 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 5 | draft |
| 6 | Liên lạc | 5 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 6 | draft |
| 7 | Chạy agent: runner, execution-core, run-result, agent-coordination | 6 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 7 | draft |
| 8 | Chạy agent: the other six components | 7 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 8 | draft |
| 9 | Quyền hạn | 8 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 9 | draft |
| 10 | Tri thức | 9 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 10 | draft |
| 11 | Cài đặt, Gateway & UI | 10 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 11 | draft |
| 12 | Old pages that belong to no component | 11 | docs/**, core/skills/**, packages/component-authority/model/components.yaml | 12 | draft |
| 13 | Remove the registry, its verbs, grants and checks, and the 12-field header for Spec pages | 12 | packages/**, apps/fgos/**, core/**, domains/coding/**, test/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, Cargo.lock | 13 | draft |
| 14 | Integration, documentation specs and changelog | 13 | docs/platform/documentation/**, changelog.d/270101-2327-old-knowledge-registry-retired.md | 14 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| land after each Area, so other plans meet small moves | fgos land spec-pages-rollout-and-old-registry-retirement/plan | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One land per Area: each leaves the documents whole, and a long-lived branch over all of `docs/` would conflict with every other plan. The registry goes last, in one land.

## Owner questions

None yet. The approval question comes with the pilot report.

## Reality check

Pending: read after the pilot corrects this plan.

## Risks and rollback

Each Area is one land and one revert. Deleted pages are in git, and the ledgers say what stood where. Removing the verbs is one revert; the store's events are untouched, so the registry reads again after it.
