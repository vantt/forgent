---
contract: plan-v1
title: "A catalog the machine builds of Areas, components, pages, changes and views, the write rules around it, and a first full pass on supervision"
status: draft
base: 7eda40a5e058f5090bbe59871a70425ce81f9132
blockedBy: []
source:
  - plans/discussions/ds-xvbzxso6sc-three-kinds-of-project-knowledge/DISCUSSION.md
  - p-xfmgdaml2u
keepOpen:
  - p-xfmgdaml2u
created: 2027-01-01
footprint:
  - plans/270101-2325-documentation-register-and-spec-pages/**
  - packages/documentation/**
  - packages/convention/contracts/convention.rules.v1.json
  - packages/convention/rust/tests/**
  - packages/component-authority/model/**
  - packages/host-runtime/contracts/**
  - packages/host-runtime/rust/src/**
  - packages/host-runtime/rust/tests/**
  - packages/config/contracts/fixtures/**
  - packages/config/rust/src/ladder.rs
  - packages/config/rust/src/bundle.rs
  - packages/distribution/rust/src/skill_stamp.rs
  - packages/distribution/contracts/skill-stamp.v1.json
  - packages/agent-context-engine/shipped/core-rules.json
  - packages/agent-start-context/rust/src/ace.rs
  - packages/agent-start-context/rust/tests/**
  - packages/agent-start-context/goldens/**
  - apps/fgos/Cargo.toml
  - apps/fgos/src/**
  - apps/fgos/tests/**
  - domains/coding/pack.yaml
  - domains/coding/checks.yaml
  - domains/coding/compiled.json
  - domains/coding/rust/src/**
  - domains/coding/rust/tests/**
  - domains/coding/skills/**
  - domains/coding/task-specs/compound-learn.md
  - domains/coding/workflows/retro.yaml
  - components/documentation/**
  - core/instructions/doc-writer-door.md
  - core/instructions/documentation-door.md
  - core/skills/**
  - core/config-standard/docWriterDoor.yaml
  - core/config-schema/docWriterDoor.schema.yaml
  - scripts/lib/skill-wrappers.mjs
  - scripts/lib/instruction-projections.mjs
  - scripts/build-skill-wrappers.mjs
  - package.json
  - test/setup/**
  - test/skills/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - docs/platform/**
  - docs/reading-map.md
  - docs/decisions/index.md
  - docs/enduser-docs-index.json
  - docs/knowledge/**
  - docs/explanation/**
  - changelog.d/270101-2325-documentation-catalog.md
  - changelog.d/270101-2325-spec-pages-and-write-rules.md
  - Cargo.lock
specImpact:
  - { page: docs/platform/documentation/spec.md, effect: change }
  - { page: docs/platform/documentation/subcomponents/doc-writer-door/spec.md, effect: change }
  - { page: docs/platform/documentation/subcomponents/doc-checks/spec.md, effect: change }
  - { page: docs/platform/documentation/subcomponents/document-identity/spec.md, effect: change }
  - { page: docs/platform/documentation/subcomponents/admission/spec.md, effect: change }
  - { page: docs/platform/convention/spec.md, effect: change }
  - { page: docs/platform/component-authority/spec.md, effect: change }
  - { page: docs/platform/agent-context-engine/spec.md, effect: change }
  - { page: docs/platform/supervision/spec.md, effect: change }
  - { page: docs/platform/packaging-distribution/spec.md, effect: change }
---

# Documentation catalog, Area pages and the write rules around them

Mode: high-risk. Flags: public contract (new verbs, a new key in every plan, a new commit check), existing covered behaviour (the write door, the plan
check, the skill build), cross-component footprint, deletion of pages. `standard` would not honestly cover a commit gate that every writer meets.

"The discussion" is `plans/discussions/ds-xvbzxso6sc-three-kinds-of-project-knowledge/DISCUSSION.md`; KD-D1 to KD-D28 are its decisions (§4), its design is §6.
This is the first of two plans. The second, `plans/270101-2327-spec-pages-rollout-and-old-registry-retirement/plan.md`, stays `draft` and waits for this one.

Words used here. **Area**: one of the 11 names a reader searches under. **Spec page**: an Area, component or topic page; it states what is true now.
**Change**: a whole piece of work; here, a plan with its discussion. **View**: a page written for one goal and one reader. **Catalog**: what the discussion calls
"sổ"; built on each call, never stored.

## Outcome

A person or an agent asks one command and walks from 11 Areas to components, topic pages, the changes that touch them and the views built on them. Nobody
registers anything. A new page with missing facts, or asking a question another page already answers, is refused with the reason. A page, a section or a listed
name cannot vanish from a commit without a written reason. Before a plan closes, a check names every Spec page it promised and did not change. `supervision` is
done completely in the new form, and the owner has its View and a report to judge the second plan by.

## Facts found while planning

- **Nothing registers Spec pages today.** The old registry holds 479 topics for 479 pages, as events. `fgos doc register` is its verb, so the new verb is named
  `catalog`.
- **An `areas` folder is forbidden today**: rule `forbidden-areas` in `packages/convention/contracts/convention.rules.v1.json`, and one sentence in `governance.md`
  and in `documentation-system-design.md`. The discussion says that sentence must change.
- **The model has 67 components, 53 of them top-level.** Several share one spec: three use `runner/spec.md`, five top-level ones use `component-boundary.md`.
  Six folders under `docs/platform/` hold a spec and no component: `agent-coordination`, `claude-plugin`, `coexistence`, `decision-citation-drift`, `distillery`, `ui-spec`.
- **The core must not read the component model**, which belongs to the coding pack (`agent-context-engine/spec.md`, §3). The pack's own file `domains/coding/pack.yaml`
  already tells the host which files are plans (`planModel`), and the host already calls the pack by that data. The component list travels the same way.
- **The closing check needs no project setting.** `domains/coding/checks.yaml` holds the pack's default checks and moments. Today it has an order for `land` only, and
  `ladder` in `domains/coding/rust/src/checks.rs` refuses any other moment the project did not write.
- **A lead can already ask for a moment**: its `coding verify` ticket accepts `base` and `moment` (`domains/coding/pack.yaml`, `permissions`).
- **The commit check looks only at what is added** (`packages/documentation/rust/src/writer_door/changes.rs`). It has the text before and after, so removal is a second reading.
- **A plan may carry a new frontmatter key**: the check judges named keys and does not refuse others (`domains/coding/rust/src/plan/rules.rs`).
- **Skills are assembled from two kinds of source**, `core/skills` and `domains/*/skills` (`skillSourceRoots`, `scripts/lib/skill-wrappers.mjs`; `owned_skill_names`,
  `packages/distribution/rust/src/skill_stamp.rs`). Rule units may already live in `components/<name>/instructions/`, but only `owner: core` rules ship to other projects
  (`writeShippedRules`, `scripts/lib/instruction-projections.mjs`), and the merge keeps that rule (`with_shipped`, `packages/agent-start-context/rust/src/ace.rs`).
- **`supervision/spec.md`**: 26,380 words; section 1.2 alone is 8,019 and the decision history 7,788. A component row may already name a decisions folder (five rows do).
- **Warning threshold, replayed.** 234 page edits to four specs and the documentation folder since 2026-12-10: 3 lost 200 words or more net, 3 removed or reworded a heading.
- **Prior art.** `doc-writer-door/spec.md` 6.3 planned live templates and a documentation skill and never built them; this plan builds them there. The `platform-docs` registry
  profile of `documentation-system-unification.md` 4.3 is the option KD-D14 rejected.
- **Neighbours.** `261226-1826-allocator-ledger-and-board` and `261231-1228-backlog-view-off-main` are running and may write `supervision/spec.md`, `apps/fgos/**` and the
  skills. `261127-1003-h2-step2-core-write-door` is `ready` with an open measurement in the same area.

`impact-analysis: degraded`: `fgos dispatch decide --for impact-analysis` answers that the tool is present, but it is not in this session. References were traced with `rg`.

## Approach

**1. Four page kinds, told by one frontmatter key** (KD-D24, D26). `page: area | component | topic | view`. The key is not `type`, which 180 pages use for something else.

| Kind | Keys | Place in fgOS |
|---|---|---|
| area | `page, id, title, question, owner, components` and, for documents with no component, `documents` | `docs/platform/areas/<id>.md` |
| component | `page, id, question, topics` | `docs/platform/<folder>/spec.md`, unchanged |
| topic | `page, id, question` | `docs/platform/<folder>/topics/<id>.md`, or the child's existing `subcomponents/<child>/spec.md` |
| view | `page, id, goal, audience, template, basedOn, requirements` | the reader roots under `docs/` |

An Area's `components` entry is an id. While the component's page still has the old header, the entry also names the page; the second plan removes that. The catalog finds pages
by the key, not by folder, so a project with another layout, or with no component at all, works: its Areas list `documents`.

**2. The catalog is a pure function** of pages, the component list and the changes, in `packages/documentation/rust/src/catalog/` (KD-D14, D15). The host supplies the last two
through ports: the component list from the pack field `componentList`, the changes from `planModel` files plus the recorded status. It writes nothing and keeps no copy. A source
that cannot be read makes the answer `partial` and is named; nothing is guessed. Findings: orphan page, component in no Area or in two, duplicate question, view that
may be old, view whose source is gone.

**3. Staleness is a digest per section** (KD-D11, D15 rule 4). A View's `basedOn` holds `{section, digest}`. The digest covers the section's text, with white space and link targets
left out, so a moved page or a moved component marks nothing. `fgos doc stamp <view>` writes the digests when the View is written or redone. Nothing else writes them.

**4. A change says which pages it touches** (KD-D4, D5, D12). `plan.md` carries `specImpact`: rows `{page, effect: add|change|remove}`, or `{component, effect: none, why}`.
`fgos doc impact` compares it with the branch: a promised page the branch did not change is named; no declaration at all is named. A page landed earlier carries
`landed: <commit>`, checked against that commit. Code of a component the plan never mentions is a warning only. Older plans, without the key, appear in the catalog through
the pages in their `footprint`.

**5. The check runs at a moment named `close`**, shipped in the pack's `checks.yaml`: `fgos coding verify --moment close`. The lead runs it before the last land (KD-D4). A catalog that
cannot be built prints why and passes, so it never holds other work.

**6. Areas change through one door** (KD-D25): `fgos doc area add|remove|move`, which shows the effect and writes only with `--apply`. `move` adds to the target first, then removes
from the source: if it dies in between, the catalog reports the component in two Areas and the same command finishes it. `add` and `remove` need `--approved-by`; `remove`
refuses an Area that still lists anything.

**7. Nothing vanishes silently** (KD-D28). The ticket gains decision `remove` and a list `gone`: `{place, fate: merged|moved|obsolete, to, change, why}`. A new check of the commit
moment, `gone-with-reason`, covers deleted documents, removed headings of Spec pages and Views, and removed names in their lists. A `to` must exist. A component that moves
between two Area lists in one commit needs no row. Losing 200 words net in one page is a warning. A link left at an old place may now be removed once nothing points at it.

**8. The component owns its doctrine** (KD-D20; discussion §3, rounds 41, 42, 52). The fragment `doc-writer-door.md` and the new skill `fgos-documenting` (with the templates) live in
`packages/documentation/skills/`, a third skill source. The rule unit moves to `components/documentation/instructions/` and ships. The eight moments are written in that
fragment only, in words that name no process. Planning, delivering and retrospective text point at it.

**9. The pilot moves text and does not rewrite it** (KD-D17, D18, D21). Every old section and page gets one ledger row in the same shape as `gone`.

**Rejected.** Widening the old registry (KD-D14). Git commit times for staleness: a spelling fix in a View would clear the mark. Storing the catalog: it can drift, and about 1,000
pages are cheap to read. An Area key on each component page (round 55). A project setting for the component list or the closing check: it would touch protected settings and would not reach
other projects. Blocking on "component code changed, no page named": too many false refusals. Skill sources under `components/`: the regeneration trigger covers
`packages/**` and not that folder.

### Where each top-level component goes

The discussion (rounds 46, 47, 61) placed folders; this table places the model's 53 rows. The owner reviews it in the approval question.

| Area (`id`) | Components | Documents with no component |
|---|---|---|
| Work (`work`) | work-item, project-direction | |
| Workflow Engine (`workflow-engine`) | workflow, domain-components, domain-registry-loader, group-thinking | |
| Điều phối (`coordination`) | supervision, session-host, session-rotation, scheduler, resource-referee, fleet-coordination | |
| Liên lạc (`communication`) | agent-mailbox, message-bus, machine-link | |
| Chạy agent (`agent-execution`) | runner, execution-core, run-result, run-supervisor, seat-binding, agent-protocol, terminal-control, agent-start-context, agent-context-engine | agent-coordination |
| Quyền hạn (`permissions`) | agent-confinement, human-gate, questions, secrets | |
| Mã nguồn (`source-code`) | git, land, write-scope | |
| Tri thức (`knowledge`) | documentation, convention, component-authority, observe | distillery, decision-citation-drift |
| Nền tảng (`foundation`) | store, holder-lock, process, identity, graph, yaml-document, choice, semantic-search, fgosd, canonical-json, durable-file, platform-foundations | |
| Cài đặt (`installation`) | packaging-distribution, config | coexistence |
| Gateway & UI (`gateway-ui`) | host-surface, host-runtime, fgos-gateway, herdr-transport | ui-spec, claude-plugin |

### Risk map

| Part | Risk | What proves it |
|---|---|---|
| The commit check refuses honest work | high | phase 4 replays it over the last 200 commits that touch `docs/` and reads every refusal |
| The pilot loses a true statement | high | the ledger: every old heading has a row, and a second reader compares a sample against the old text (phase 8) |
| The plan check's new rule stops plans already being written | medium | the rule starts at a `created` date after the release; a fixture on each side of it (phase 6) |
| Moving the shared fragment breaks the skill build or the shipped rules | medium | a build from a clean checkout gives the same assembled path; a scratch project receives the rule (phase 5) |
| The catalog is slow with many plans | medium | timed on this repository in phase 3; target 3 s |
| Two running plans edit `supervision/spec.md` during the pilot | medium | phase 8 starts from a fresh merge and re-checks the ledger against the last version on main |
| A caged agent cannot read recorded plan status | medium | phase 3 runs the verb with the store unreadable: the answer is `partial` and uses the rendered status |

## Acceptance criteria

Numbers follow the discussion (§7); the last one is new.

1. [core] `fgos doc catalog` walks 11 Areas, then components, topic pages, running and done changes, and views; nothing is registered by hand. Proof:
   `cargo test -p fgos-documentation`, `cargo test -p fgos --test all doc_catalog`, and the command's output on the plan branch in `reports/`.
2. [core] Changing one section marks only the views based on that section, and building the catalog changes no file. Proof: a test that changes one of two sections and compares
   the tree before and after.
3. [core] A new page that lacks a required key, or whose question equals another page's, is refused with the missing key or the other page named. Proof:
   `cargo test -p fgos-documentation`, `cargo test -p fgos --test all doc_check`.
4. [core] `fgos coding verify --moment close` names each promised page that was not changed, and a plan that declares neither pages nor "none" with a reason; the doctrine tells the lead to
   settle it before closing. Proof: `cargo test -p fgos --test all doc_impact`, `cargo test -p fgos-coding`.
5. [core] New Spec pages and views follow their template, judged by `fgos doc check`; redoing a View keeps the owner's requirements, and dropping one needs a reason. Proof: the template
   tests of phase 5 and the redone View of phase 8.
6. [core] `supervision` is complete: a short component page, topic pages, history in `decisions/`, no dead link, no temporary link, no copy. Proof: `fgos doc check --all`, the catalog's
   findings for `supervision`, and the ledger.
7. [core] A commit in which a page, a section or a listed name disappears without a reason is refused. Proof: `cargo test -p fgos --test all doc_check`.
8. [core] For the pilot's old installation pages: each has a ledger row saying where it went, written before the page is deleted. Proof: the ledger of phase 9 against `git log --diff-filter=D`.
9. [core] For `supervision`: no current statement is lost without a reason, and its pages use the new frontmatter. Proof: the ledger and the second reader's sample in phase 8.
10. [debt-ok] Each `supervision` page is inside the size range the pilot chose, or its ledger says why not.
11. [core][live-proof: supervisor] One real plan goes from approval to close on the activated release, with the catalog, the Spec and the marks on views right and nobody reminding. Inside this
    plan, phase 10 proves the same walk in a scratch project with the built host.
12. [core] The eight moments are described in one place owned by `documentation`, and other texts only point there; a catalog that is broken or slow holds no other work. Proof: the text check
    of phase 6 and a test in which the component list fails and the close check still passes with its notice.
13. [core] Every top-level component is in exactly one Area, and a project without components still gets a catalog by Area. Proof: the catalog's findings on this repository and a fixture project.
14. [core] Moving a component to another Area is one command: the catalog is right at once, no link dies, no View is marked. Proof: `cargo test -p fgos --test all doc_catalog`.
15. [core] The pilot report reaches the owner together with the approval question of the second plan, so the second plan is not forgotten. Proof: the question's id in this plan's closing report.

## Non-goals

The 16 other long specs, the remaining old pages and the end of the old registry (second plan). An agent that approves new components. A full set of templates: one for
each Spec page kind and one View. Rewriting old how-to pages. The search axis of `fgos doc locate` that is called `area` keeps its name and its values, which are component folders.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The catalog, page kinds, section digest and Area door (`fgos doc catalog`, `area`, `stamp`) | documentation | at: packages/documentation/rust/src/catalog/mod.rs |
| The judgement of `specImpact` (`fgos doc impact`) | documentation | at: packages/documentation/rust/src/catalog/impact.rs |
| The checks `page-facts`, `question-is-new` and `gone-with-reason`, and ticket decision `remove` | doc-writer-door | extends the commit moment; no second gate |
| Live templates and the skill `fgos-documenting` | doc-writer-door | section 6.3 already gives them to this row |
| The doctrine of the eight moments | doc-writer-door | survivor: doc-writer-door; retired: core/skills/_shared/doc-writer-door.md |
| The component list for other readers (`authority model --components`) | component-authority | read only |
| `componentList` in the pack file | host-runtime | beside `planModel` |
| Pack default check `spec-impact` and moment `close` | coding-pack | data in `checks.yaml` |
| `specImpact` in the plan contract and its shape check | coding-pack | the key is the plan's; its meaning is documentation's |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Page kinds and the catalog, pure](phase-01-page-kinds-and-catalog.md) | - | packages/documentation/contracts/page-kinds.v1.json, packages/documentation/contracts/spec-impact.v1.json, packages/documentation/contracts/component-list.v1.json, packages/documentation/rust/src/catalog/**, packages/documentation/rust/src/lib.rs, packages/documentation/rust/Cargo.toml, packages/documentation/rust/tests/catalog.rs, packages/documentation/rust/tests/all.rs, Cargo.lock | 1 | draft |
| 2 | [Places for the new pages and the component list](phase-02-places-and-component-list.md) | - | packages/convention/**, packages/host-runtime/contracts/domain-pack.v1.json, packages/host-runtime/rust/src/packs.rs, packages/host-runtime/rust/tests/packs.rs, domains/coding/pack.yaml, domains/coding/rust/src/authority/**, domains/coding/rust/tests/authority_verb.rs, docs/platform/governance.md, docs/platform/convention/spec.md, docs/platform/component-authority/spec.md | 1 | draft |
| 3 | [The host verbs](phase-03-host-verbs.md) | 1, 2 | apps/fgos/src/wiring/doc_catalog.rs, apps/fgos/src/wiring/doc_area.rs, apps/fgos/src/wiring/doc_impact.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, apps/fgos/src/pack_exec.rs, apps/fgos/Cargo.toml, apps/fgos/tests/all.rs, apps/fgos/tests/doc_catalog.rs, apps/fgos/tests/doc_impact.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/rust/src/catalog.rs | 2 | draft |
| 4 | [The write door: facts, questions and reasons](phase-04-write-door-checks.md) | 1, 2 | packages/documentation/rust/src/writer_door/**, packages/documentation/rust/src/doc_checks/**, packages/documentation/rust/tests/writer_door.rs, packages/documentation/rust/tests/doc_checks.rs, packages/documentation/contracts/doc-checks-vectors.v1.json, apps/fgos/src/wiring/doc_check.rs, apps/fgos/src/wiring/doc_ticket.rs, apps/fgos/tests/doc_check.rs, apps/fgos/tests/doc_ticket.rs, core/config-standard/docWriterDoor.yaml, core/config-schema/docWriterDoor.schema.yaml, packages/config/** | 2 | draft |
| 5 | [Doctrine, skill and templates owned by the component](phase-05-doctrine-skill-templates.md) | 1 | packages/documentation/skills/**, components/documentation/**, core/instructions/doc-writer-door.md, core/instructions/documentation-door.md, core/skills/_shared/doc-writer-door.md, scripts/lib/skill-wrappers.mjs, scripts/lib/instruction-projections.mjs, scripts/build-skill-wrappers.mjs, package.json, packages/distribution/rust/src/skill_stamp.rs, packages/distribution/contracts/skill-stamp.v1.json, packages/agent-start-context/**, packages/agent-context-engine/shipped/core-rules.json, test/setup/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, docs/platform/agent-context-engine/spec.md | 2 | draft |
| 6 | [Daily work calls the doctrine, and the closing check](phase-06-daily-work-and-close-check.md) | 3, 4, 5 | domains/coding/checks.yaml, domains/coding/compiled.json, domains/coding/rust/src/checks.rs, domains/coding/rust/src/plan/**, domains/coding/rust/tests/**, domains/coding/skills/**, domains/coding/task-specs/compound-learn.md, domains/coding/workflows/retro.yaml, core/skills/_shared/plan-contract.md, test/skills/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/** | 3 | draft |
| 7 | [The 11 Area pages](phase-07-area-pages.md) | 3, 4 | docs/platform/areas/**, docs/platform/README.md, docs/reading-map.md | 3 | draft |
| 8 | [Pilot: supervision, complete](phase-08-pilot-supervision.md) | 6, 7 | docs/platform/supervision/**, docs/platform/session-host/spec.md, docs/platform/land/spec.md, docs/platform/scheduler/spec.md, docs/platform/work-state/spec.md, docs/platform/workflow/spec.md, docs/platform/questions/spec.md, docs/platform/human-gate/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/message-bus/spec.md, docs/platform/agent-confinement/spec.md, docs/platform/runner/contracts/routing-handoff.md, core/skills/fgos-supervisor/**, core/skills/fgos-secretary/**, packages/component-authority/model/components.yaml, docs/explanation/understand-supervision.md, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, plans/270101-2325-documentation-register-and-spec-pages/reports/where-supervision-went.jsonl | 4 | draft |
| 9 | [Pilot: old installation pages sorted](phase-09-pilot-old-pages.md) | 6, 7 | docs/platform/packaging-distribution/**, docs/knowledge/**, docs/explanation/build-skills-mirror-dev-skills-into-plugin.md, docs/enduser-docs-index.json, plans/270101-2325-documentation-register-and-spec-pages/reports/where-old-pages-went.jsonl | 4 | draft |
| 10 | [Integration, pilot report and the second plan's question](phase-10-integration-and-report.md) | 8, 9 | docs/platform/documentation/**, docs/decisions/index.md, apps/fgos/tests/doc_change_walk.rs, apps/fgos/tests/all.rs, changelog.d/270101-2325-documentation-catalog.md, changelog.d/270101-2325-spec-pages-and-write-rules.md, plans/270101-2325-documentation-register-and-spec-pages/reports/pilot-report.md | 5 | draft |

Every phase is `code:implement` except 7, 8 and 9, which are `docs:write`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the land, once, after phase 10 | fgos land documentation-register-and-spec-pages/plan | lead |
| ask the owner to approve the second plan, with the pilot report | fgos questions ask --input <file> --ref plan:270101-2327-spec-pages-rollout-and-old-registry-retirement | lead |
| the row for the live proof of criterion 11 | fgos backlog add --input <file> | lead |

The moment `close` does not exist in the active release while this plan runs, so phase 10 runs `fgos doc impact` from the working tree instead. The live proof does not hold the plan: its row is
due 24 hours after the release that carries it is activated, waiting on `owner:supervisor`.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Criterion 11 is proven on the activated release after close, and only in a scratch project before it | pending |
| Criterion 7 refuses an agent's commit; a person's own commit is only recorded, as the door already does for its other ticket checks since 2026-12-27 | pending |

### Split

One land of the whole plan: the new rules, the doctrine and the pages that obey them are only coherent together, and the reverse path is one revert. The rollout is a second plan because
KD-D21 wants the pilot seen first.

## Owner questions

The approval question carries the placement table, the two items above and the ids of the 11 Areas. Its id is written here once asked.

## Reality check

Pending: a fresh reader and a red team read the landed draft.

## Risks and rollback

- **The commit check turns out too strict after release.** A project removes `gone-with-reason` from `docWriterDoor.moments.commit`; no release is needed.
- **The close check blocks a lead wrongly.** It is its own moment, so the land check is untouched; the lead names the fault in its report and lands.
- **Pages were moved wrongly.** The ledger maps each old place to its new one. Deleted pages are in git.
- **Everything**: revert the one land commit. No store event, no project setting and no other repository is changed by this plan, so nothing else has to be undone. Old registry entries of the
  pages deleted in phase 9 stay and point at missing files until the second plan ends that registry.
