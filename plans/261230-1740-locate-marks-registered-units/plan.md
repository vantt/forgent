---
contract: plan-v1
title: "Locate says which pages the knowledge registry holds, and the retrospective writer hands in a slip only for those"
status: running
blockedBy: []
footprint:
  - plans/261230-1740-locate-marks-registered-units/**
  - packages/documentation/rust/src/port.rs
  - packages/documentation/rust/src/locate.rs
  - packages/documentation/rust/src/scan.rs
  - packages/documentation/rust/src/space.rs
  - packages/documentation/rust/src/knowledge/resolve.rs
  - packages/documentation/rust/tests/locate.rs
  - packages/documentation/rust/tests/knowledge.rs
  - apps/fgos/src/wiring/doc_locate.rs
  - apps/fgos/src/wiring/knowledge.rs
  - apps/fgos/src/routing.rs
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/tests/doc_locate.rs
  - apps/fgos/tests/knowledge_verbs.rs
  - core/skills/_shared/doc-writer-door.md
  - domains/coding/skills/fgos-coding-knowledge/SKILL.md
  - domains/coding/task-specs/compound-learn.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/documentation/subcomponents/document-identity/spec.md
  - docs/platform/documentation/subcomponents/doc-writer-door/spec.md
  - docs/platform/documentation/operations/how-a-document-is-written.md
  - changelog.d/261230-1740-locate-marks-registered-units.md
source:
  - plans/discussions/ds-tdrfqhgen4-attest-only-registered-units/DISCUSSION.md
  - p-nqu7y7rr3j
created: 2026-12-30
lead: head:lead-forgent-261230-1740-locate-marks
host: fg-server-sqs7es
---

# Locate marks registered units

Mode: standard. Two flags: public contract (the JSON answer of `fgos doc locate` gains a field) and existing covered behavior (`fgos knowledge attest`
is refactored without a change of answer). `small` would not honestly cover a rule shared by two verbs plus three procedure texts. It is still one phase:
code and text say the same thing, and one writer holds both.

"The discussion" is `plans/discussions/ds-tdrfqhgen4-attest-only-registered-units/DISCUSSION.md`. Its decisions are P1 to P3 (§4), its design is §6.
Its prose still says P1 to P3 wait for the owner, but its recorded status is `settled`, which the door gives a head only after the owner's `Approve`
(`check_approval`, `apps/fgos/src/wiring/backlog_host.rs`). The approval question of this plan restates all three.

## Outcome

Whoever runs `fgos doc locate` sees, for every place it returns, whether the knowledge registry holds that page. The retrospective writer hands in a
record slip only for a page the registry holds, and names any other carrier in one fixed report line. No slip is handed in only to be refused because its
page is not registered.

## Facts found while planning

- **The rule exists once already.** `attest` accepts a path when `resolve_doc_path` finds exactly one live doc whose `current_path` is that path
  (`attest` in `apps/fgos/src/wiring/knowledge.rs`). An alias, an ambiguous path and an unknown path are refused when `docRegistry.enforce` is on.
- **One component owns both sides.** `document-identity` owns the locate port, the locate wiring and "knowledge registry and resolution"
  (`packages/component-authority/model/components.yaml`), so no import crosses a component.
- **A caged agent can read the registry.** `fgos knowledge status` folds the same registry. It answered from this planner's sandbox, whose root filesystem
  is mounted read-only, and `fgos can-i` says a declared read runs in the caller's own session, not on the host. `Registry::open` opens the store for
  reading and creates nothing (`CloneLedger::open`, `packages/store/rust/open/src/clone_ledger.rs`). Not tried: a worker's sandbox, whose grants differ.
- **Cost.** On fg-server on 2026-12-30 `fgos knowledge status` took 1.8 s at load about 6 and 4.1 to 5.4 s at load 7 to 15; `fgos doc locate` took 2.7 to
  2.9 s at load about 6 and once 9.6 s at load about 15. Status also runs the lints and checks files at `HEAD`, so the registry read alone costs less; how much
  less is not measured.
- **No store admission.** `doc locate` is declared `storeless`: it takes no store admission so that it runs from a linked worktree without `.fgos/`. It stays so.
  `Registry::open` opens the store for reading and itself refuses one of the older form; here such a refusal becomes `unknown`.
- **Linked worktrees.** The writer locates from a linked worktree and `attest` runs in the main checkout, so the mark is judged from the main checkout's
  root, which `linked_checkout` already names.
- **`answer_locate` has a second caller.** `fgos doc check` calls it under a time limit (`doc_check.rs`) and needs no mark.
- **Readers of the answer.** `fgos doc ticket` picks fields by name (`packages/documentation/rust/src/writer_door/answer.rs`) and ignores a new one. `rg`
  found no other reader. Earlier added fields left the `doc.locate.outcome` contract at 1.0.0, and this one does too.
- **Step 6 of the shared fragment asks for "a non-engine decision".** That was evidence for a cleanup gate removed in `ff458fddbb`. The report line
  replaces it.
- **Prior art.** D3 of `plans/261127-1003-h2-step2-core-write-door/plan.md` already said a carrier outside the registry is named and not attested. Nothing
  told the writer which pages those are, and no earlier lookup of one page was found.
- **Neighbour.** `261127-1003-h2-step2-core-write-door` is `ready` in the same area. Overlap does not hold admission; whoever lands second merges.

`impact-analysis: degraded`: GitNexus is present on the machine, but its tool is not in this session. Callers were traced with `rg`.

## Approach

**Chosen.**

- **One rule, two callers (P2).** `registered_unit(view, path) -> Option<&Doc>` in `knowledge/resolve.rs` holds the acceptance rule. `attest` calls it for
  its accept arm and keeps its refusal texts; locate calls it for the mark. On one registry the two cannot disagree.
- **The mark.** `Candidate` and `MentionAt` gain `registration`: `registered`, `unregistered` or `unknown`. An alias or an ambiguous path is
  `unregistered`, because `attest` refuses it. It is a word, not a nullable boolean, so "not known" cannot be read as "no".
- **Where it is attached.** `mark_registration` in the crate's `locate.rs` takes the answer and either the registry view or the reason it could not be read.
  The host calls it for the `doc locate` verb, not in `answer_locate`, so `fgos doc check` pays nothing. Rank and selection do not change.
- **Speed.** The host reads the registry once per call, on a scoped thread beside the search. A failed read or a panic gives `unknown` everywhere with the
  reason in `action`; it never fails the call.
- **The procedure (P3).** The same three cases in the skill, the fragment and the task-spec:

  | mark of the page that carries the claim | writer | lead |
  |---|---|---|
  | `registered` | one evidence line and one slip | attests after the land, as today |
  | `unregistered` | edits the section only if the claim changes what it states; no evidence line, no slip; one report line | keeps the line in the report of the run |
  | `unknown` | evidence line and slip, with `"registration": "unknown"` in `slip.json` | before the land, runs the same locate call from the main checkout and reads the mark; on `unregistered`, drops the slip and the evidence line and writes the report line; still `unknown`, keeps the slip and attests after the land, where a refusal for registration becomes the report line and not a send-back |

  The report line, one per claim: `outside the registry: plan:<dir> | <path>#<heading> | <reason>`. The reason starts with `already stated:` or
  `section changed:`. An unregistered page is never a reason to choose a registered page that carries the claim less well.

**Rejected.** Registering these pages (P1: a spec is a composite document, not a unit of one claim; widening the registry belongs to ds-xvbzxso6sc).
Letting `attest` accept them (the knowledge-registry contract §8 keeps that gate strict). Text only (the writer still has no sure way to tell). A lookup
verb (a second call for what locate can say; also a non-goal of the discussion). Guessing from the folder (20 user documents are not registered).

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| The mark and `attest` disagree | medium | one shared function; phase 1 step 5 runs both verbs over one registry |
| Locate gets slower for everyone | medium | phase 1 measures ten calls before and after; criterion 5 |
| A worker's sandbox cannot read the registry, so every mark is `unknown` | medium | the lead's check keeps the outcome; the live proof shows which case is real |
| `attest` changes an answer while it is refactored | low | the recorded verb vectors stay untouched and green |
| One of the texts keeps the old demand | low | the greps of phase 1 and the review |

## Acceptance criteria

1. [core] Each candidate and each mention section of `fgos doc locate --json` carries `registration` with one of the three words, and the text form shows it
   for candidates. Tests cover a current path, a page outside the registry, an alias, and a registry that cannot be read
   (`cargo test -p fgos-documentation`, `cargo test -p fgos --test all doc_locate`, `cargo test -p fgos --test all knowledge_verbs`).
2. [core] On one registry with `docRegistry.enforce` on, `fgos knowledge attest` does not refuse a page marked `registered` for a registration reason, and
   does refuse a page marked `unregistered`. One test in `apps/fgos/tests/knowledge_verbs.rs` runs both verbs over the same paths.
3. [core] The skill, the fragment and the task-spec state the same three cases and the same report line, and none demands a slip for every claim. Check: the
   text checks in phase 1, Verification, plus the reviewer's side-by-side reading.
4. [core][live-proof: lead] On the activated release, a rerun of `coding/retro` on one `done` plan gives, for each claim, an accepted attest or a report
   line naming the page outside the registry; no slip is refused.
5. [debt-ok] The median wall time of ten `fgos doc locate` calls grows by at most 0.5 s against the branch point, measured on one machine in one sitting.
   The numbers are in this plan's `reports/`.

## Non-goals

No page is registered and the scope of the registry does not change (ds-xvbzxso6sc). No new verb. No change to the rank of locate or to the strictness of
`attest`. The ten evidence lines already on main stay. The 20 unregistered user documents named by the doc-checks spec stay as they are.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `registered_unit`, the one rule for "attest accepts this path" | document-identity | survivor: document-identity; retired: the accept arm written inside `attest` |
| `registration` on candidates and mentions, and `mark_registration` | document-identity | extends the locate port and its use case |
| The registry read of the `doc locate` verb | document-identity | reuses `Registry::open` and its fold |
| The three cases and the report line | doc-writer-door | the write procedure; the skill and the task-spec state their part of it |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The mark, the shared rule and the procedure](phase-01-mark-and-procedure.md) | - | packages/documentation/rust/src/port.rs, packages/documentation/rust/src/locate.rs, packages/documentation/rust/src/scan.rs, packages/documentation/rust/src/space.rs, packages/documentation/rust/src/knowledge/resolve.rs, packages/documentation/rust/tests/locate.rs, packages/documentation/rust/tests/knowledge.rs, apps/fgos/src/wiring/doc_locate.rs, apps/fgos/src/wiring/knowledge.rs, apps/fgos/src/routing.rs, packages/host-runtime/contracts/command-manifest.json, apps/fgos/tests/doc_locate.rs, apps/fgos/tests/knowledge_verbs.rs, core/skills/_shared/doc-writer-door.md, domains/coding/skills/fgos-coding-knowledge/SKILL.md, domains/coding/task-specs/compound-learn.md, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, docs/platform/documentation/subcomponents/document-identity/spec.md, docs/platform/documentation/subcomponents/doc-writer-door/spec.md, docs/platform/documentation/operations/how-a-document-is-written.md, changelog.d/261230-1740-locate-marks-registered-units.md, plans/261230-1740-locate-marks-registered-units/reports/** | 1 | running |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land locate-marks-registered-units/plan | lead |

The live proof (criterion 4) does not hold this plan: at close the lead opens its backlog row, due 24 hours after the release that carries the change is
activated, waiting on `owner:lead`.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Criterion 2 holds only where `docRegistry.enforce` is on, as in this repository; the discussion states it without that condition. With enforcement off `attest` answers `attested: false` for an unregistered page instead of refusing it | q-r2l7sl5mvu |

### Split

One phase and one land: the mark is useless without the text and the text is wrong without the mark, and one revert undoes both.

## Owner questions

- `q-r2l7sl5mvu` (stage `approve-end-state`): "Duyệt kế hoạch: lệnh tìm tài liệu báo trang nào có trong sổ tri thức, trang ngoài sổ thì khỏi nộp phiếu?" The owner answered `Approve` on 2026-12-30; it also covers the item under Beyond the rule.

## Reality check

Reader: a fresh agent that did not write the plan, 2026-12-30, on the draft landed as `fad6ad9836`. It did not read the corrected text.
Worst case: under load the registry read costs nearly as much as `fgos knowledge status` (4.1 to 5.4 s), and locate gets 1 to 2 s slower although the read runs beside
the search; that breaks criterion 5, which is `debt-ok`. All ten claims of the last measurement sat on unregistered pages, so the live proof may pass with report lines only and
never exercise an accepted attest.
Not checked: whether a worker's sandbox can read the registry; the cost of the registry read alone; no build or test was run.

| finding | disposition |
|---|---|
| The lead's text still sends back a writer with "no slip at all" and records a friction for it | accepted: phase step 6 names lead steps 1 and 3 and every other place of the skill |
| The measurement runs a wrapper that builds and writes `.fgos/`, which a head may not | accepted: both built binaries are run directly, in alternation |
| Criterion 2 is narrower than the discussion | accepted: listed in Beyond the rule and put to the owner |
| The commands skip the host's unit tests, and no test of the text form is asked for | accepted: cases and command added |
| The public help lists what a candidate carries and would omit the mark | accepted: the command manifest joins the footprint |
| Two texts would contradict the change (the fragment's limits, a comment in `routing.rs`) | accepted: both in phase steps 4 and 6; the missing store admission is explained in Facts |
| Nothing says what to do when the lead's own call answers `unknown` | accepted: the table of cases names the ending |
| `doc locate --exact` without a draft is refused | accepted: `--draft` added |
| The text checks miss a wrapped demand in the task-spec and one in the skill | accepted: the check joins lines and covers both |
| The linked-worktree test does not prove which root was used | accepted: it asserts `unregistered`; the root is judged by reading, since both checkouts share one store |
| The resolver test restates the function | accepted: expected cases are listed by name |

## Risks and rollback

- **Failure modes.** The registry cannot be read: marks say `unknown`, locate answers as before, the lead checks. The read is slow: it runs beside the
  search, and criterion 5 shows the cost.
- **Rollback.** Revert the land commit. Nothing is written outside the repository and no stored format changes. No program reads `slip.json`.
