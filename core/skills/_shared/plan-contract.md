# Shared fragment: plan-contract

The contract every plan satisfies, whichever planning skill wrote it (`ak-plan`,
`fgos-coding-planning`, or another). No planning skill is changed; the contract wraps
it and a check enforces it.

**Before running any planning skill, read this contract; the output must satisfy it;
run the check.**

The check is the coding pack's verb, shipped with fgOS in every project:

```bash
fgos coding plan check plans/<dir>             # one plan; warns on a legacy plan, fails only a legacy/missing status or marked-plan error
fgos coding plan check plans/<dir> --as ready  # the same plan judged as ready (the status fact lives in the record)
fgos coding plan check --all                   # every plan; warns on legacy plans, fails only a legacy/missing status or marked-plan error
```

Plans are project data: plain files in the repository, generic and self-describing, with
no UI-specific or project-specific keys (D-ADR0079 (the portfolio is the project's truth; Work is a replaceable surface)). An engine runs from them with no UI;
any UI layer reads them through its own adapter.

## 1. Location

- Plan directory: `plans/<dir>/`, with `<dir>` from `fgos convention path --kind plan`
  (Rule: convention-paths, in AGENTS.md; set in .fgos/instructions/effective/rules.json)
- `plans/<dir>/plan.md`: the plan. `plans/<dir>/phase-NN-<name>.md`: one file per phase.
  `plans/<dir>/reports/`: reports, measures, research.
- Boundary: `core/agents/planner.yaml` (description and decision boundary). Within it, the planner
  writes only inside its plan dir; source, tests, docs and other plans are read, never edited.

## 2. Frontmatter of plan.md

| Key | Type | Meaning |
|---|---|---|
| `contract` | `plan-v1` | marks the plan as under this contract; both modes warn on plans without it (legacy) and fail only a legacy or missing status |
| `title` | string | one line |
| `lane` | `fast` (optional) | omitted on normal plans; `fast` marks a one-phase fast-lane plan rendered by `fgos supervisor fast-lane`, never hand-written |
| `status` | `draft` \| `ready` \| `running` \| `done` \| `withdrawn` | one vocabulary, below |
| `priority` | `P0` (optional) | omitted on normal plans; a plan that still has a `P1`..`P3` line passes and the line is ignored (P1-P3 are retired); order comes from the value order, never from this line |
| `blockedBy` | list of plan dir names | each must exist under `plans/`; `[]` when none |
| `footprint` | list of repo-relative paths or globs | everything the plan may write: code, tests, docs, changelog.d/<fragment>, the plan dir. Required at every status for a plan whose `created` is on or after 2026-12-01; for an older plan, required when `ready` or `running` |
| `base` | 40-char commit sha | not a line the author writes: a fact of the plan's claim, the commit the plan was written against, set with `fgos backlog claim plan:<dir> --holder <role> --claim-base <sha>`, or with `--advance` added when the plan is already claimed on this machine (a plain `claim` then refuses `held-claimed:<role>`). Required when `ready` or `running`. An older plan's `base` line is still read while the record holds no claim for the plan; with a claim, the claim's `base` is read instead, and a claim with none drops the line |
| `host` | Identity machine id (2-63 of `a-z0-9-`) | not a line the author writes: the pin of the plan, a fact set with `fgos backlog set plan:<dir> --host <short name or machine id>` (`--no-host` clears it). An older plan's `host` line is still read while the record holds no pin, and a pin in the record beats it; one written without a `lead` pins such a plan only while it is neither claimed nor running, and `--no-host` does not remove it. A plan made from a pinned row inherits the pin. A pinned plan is claimed and admitted only by that machine (another holds it `held-other-machine:<host>`), and nothing takes it over; with no `host` any machine may claim it. A soft preference (`--prefer-host`) is a record fact the allocator takes while that machine has room, and is never a frontmatter key. The check warns, never errors, when Identity does not know the machine of a `host` line |
| `lead` | Identity role string, e.g. `lead:S6A` or `head:lead-<handle>-<plan>` | the role of the lead that runs the plan, a fact of the plan's claim (`fgos backlog claim plan:<dir> --holder <role>`). Nothing prints it here: the check and the supervisor read it from the record, and the supervisor holds a running plan with no holder and never restarts it |
| `source` | list of strings | the DISCUSSION.md path and/or backlog ids the plan answers. A plan holds a backlog row only by listing its id here: the keeper and the fast lane judge "a plan holds this row" by `source` alone. The check fails a `draft`, `ready` or `running` plan created on or after 2026-12-20 whose `footprint` names a row file (`plans/backlog/<id>-*`) with an id not listed here (an older plan warns) |
| `keepOpen` | list of backlog ids | optional: the source rows the plan keeps open at close; setting the plan `done` leaves them untouched while it closes every other cited row. It is read, with `source`, at origin's trunk tip, so it must be on main before the plan is set `done`; a closed row cannot be reopened. A `done` plan created on or after 2026-12-09 lists here every source row its closing report names under `## Named debt` (section 3); the check fails it otherwise |
| `created` | `YYYY-MM-DD` | |

Status meanings: `draft` being written or blocked on an owner answer; `ready` passed the
check and may be picked up; `running` a leader holds it; `done` delivered; `withdrawn`
dropped (kept for history).

A phase row (never the plan's `status`) may also be `parked`: the phase waits on another party. The reason and the
lifter are facts of the record (`fgos backlog set ... --status parked --reason --lifts`, both required); the phase
file carries no line for them and nothing is landed for a park. `lifts` names only what the keeper can check: owner
question ids, plan directories and backlog rows (`p-`, `tsk-`), joined by `,` or `and`; remarks go in parentheses or
after the first sentence. The door refuses a persona or a sentence (`lifts-not-checkable`); a wait with no such
condition asks the owner (`fgos questions ask`) and names that question. A running plan whose phases not
`done`/`withdrawn` are all `parked` is reported
parked by `fgos supervisor plans` (reason and lifter per phase) and is not restarted; lifting is
`fgos backlog set plan:<dir>#phase-<id> --status ready`, which the lead (or, with no live lead, the supervisor) writes
when the lifter is satisfied.

The `status` of the plan, of each phase row and of a discussion, and the plan's `lead` and `host`, are facts of
the work-item record: written with `fgos backlog set|claim` and read with `fgos backlog show|query`. `base` is a fact
of the claim alone, written by `fgos backlog claim --claim-base <sha>` and by `--advance --claim-base` when the claim
passes to a successor, never by a status write and never by hand. A widen of the
footprint is a fact of the plan too (`fgos supervisor widen`). Nothing prints any of these into this file: `lead`,
`host`, `base` and a running status are read from the record. The check reads the status and the claim's `base` there,
not the `host` pin: it judges only a `host` line an older plan still carries. The author writes only its final status
line, in its last delivery.

Legacy values map when a plan is migrated (add `contract: plan-v1` and rewrite the status):
`pending`, `proposed` -> `draft` (or `ready` once it passes the check); `todo`, `approved` -> `ready`;
`in-progress` -> `running`; `completed`, `complete`, `landed`, `done` -> `done`; `cancelled`, `archived` ->
`withdrawn`; any other text (`partial`, `deferred`, a sentence) is decided by the owner. Both `--plan` and `--all` warn on a legacy plan (counting it by its mapped value in `--all`) and fail only a legacy or missing status.

## 3. Body of plan.md

Headings (any level) for each, in this order:

1. **Outcome**: what is true when the plan is done, in plain words.
2. **Acceptance criteria**: checks a stranger can run; each names its command or file.
3. **Non-goals**: what is deliberately left out.
4. **Authority map**: a table `New thing | Model row | Note`, between Non-goals and Phases. Each new
   decision, function, module, verb or contract maps to a row id that `fgos coding authority locate "<sentence>"`
   returns, or to `declare: <kind> <id>` when no row owns it (`kind` is `component`,
   `door` or `contract`). A row that overlaps something that already exists says
   `survivor: <id>; retired: <path>`. A row whose Note carries `at: <path>` places new code: the check sends it to
   `fgos coding authority check --plan` and a placement outside the model, a ring/stack contradiction or a broken rule
   fails the plan. For a `declare: component <id>` row the Note also carries the layering values
   (`stack=…, hexagon=…, orchestration-ring=…, domain-scope=…`); an optional `uses: <path>, <path>` names the files
   the new code is expected to depend on. Rows without `at:` are checked as before. Applies only where the project has a component authority model
   (`packages/component-authority/model/` in the fgOS repository, `.fgos/authority/model/` elsewhere);
   where it has none, `fgos coding authority locate` answers `authority: inactive`, and the plan records
   `authority: inactive` in place of the table and goes on.
5. **Phases**: the phase table (section 4).
6. **Unattended run**: the section below. The rule itself lives in the unit `ready-plan-runs-unattended` (Rule: in AGENTS.md;
   set in .fgos/instructions/effective/rules.json) and the unit `coding-footprint-tracing`
   (`domains/coding/instructions/coding-footprint-tracing.md`); this contract fixes only the shape.
7. **Owner questions**: only what the owner alone can answer per `owner-communication.md#when-to-ask`. Ask each with `fgos questions ask`
   (five-part form of [owner-communication.md](owner-communication.md)) (every question with options carries `parts.default`: what the asker does, and when, if no answer comes) and list the `q-` ids here,
   each with its headline. Decide whatever the evidence settles (Rule: product-priority-order, in AGENTS.md; set in .fgos/instructions/effective/rules.json, priority 2).
8. **Reality check**: the section below.
9. **Risks and rollback**: failure modes and the single revert path.

A closing report (`reports/*closing*.md` in the plan directory) lists debt the plan leaves under a `## Named debt`
heading, one list item per debt, each naming the source row by its backlog id. Every source row so named belongs in
`keepOpen` before the plan is `done`; a plan with no closing report or no such heading is not checked.

### Unattended run section

```markdown
## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base <target> --worktree <path> | lead |

### Cleanup
Standing rule.            <- or the cleanup that differs

### Beyond the rule
None.                     <- or a table | item | question |, one answered q- id per row

### Split
One sentence: which split was chosen and why.
```

Host steps is `None.` or a table whose every row has an argv starting with `fgos ` and a non-empty executor
(a persona name). Every top-level item under Acceptance criteria starts with `[core]` or `[debt-ok]` after its
number or bullet; a core criterion provable only on the activated release is written `[core][live-proof: <owner>]`
(what it means: `core/instructions/ready-plan-runs-unattended.md`, Done means others can rely on it). Required for a plan going `ready` that was created on or after 2026-11-28; earlier plans are
not failed.

### Reality check section

```markdown
## Reality check

Reader: <who read it, and that they did not write the plan>
Worst case: <the worst result of the plan's rules on real data, or why there is no formula or threshold>
Not checked: <what the reader could not check, or None.>

| finding | disposition |
|---|---|
| <finding> | accepted: <change made> / rejected: <evidence> / deferred: <where it is recorded> |
```

`None.`, as a paragraph of its own, replaces the table when nothing was found. All three lines have text, and each
disposition starts with `accepted:`, `rejected:` or `deferred:` and says more. Required for a plan going `ready` that
was created on or after 2026-12-23; a `lane: fast` plan is not asked for it, and earlier plans are not failed. How the
reading is done is the plan path of the domain's validating skill (coding: `fgos-coding-validating`, The reality check
of a plan).

A `lane: fast` plan carries the same sections as a normal plan (except Reality check) but enforces stricter smallness rules at any status: at most `fastLane.maxPhases` (1) phase row, at most `fastLane.maxFiles` (6) concrete code paths in `footprint` (excluding `plans/<own dir>/` and `verify.regenerate.files`; entries are judged in canonical form), each code path must name a concrete file (an existing directory, a trailing slash, or a missing path whose last segment has no dot is refused), no glob code path, no code path matching a `fastLane.guarded` glob or `plans/` outside its own directory, no `declare:` row in the Authority map, and `Beyond the rule` must be `None.` (not a table). Like every plan it runs the one pre-land verify of its domain doctrine, then closes at its branch land (`fgos land <branch>`). All fast-lane limits and guarded globs live as data in `packages/supervision/contracts/plan-vocabulary.v1.json`.

## 4. Organize for parallel work

Phases are the unit of parallel work. Write the plan so as many phases as possible can run
at once.

The phase table has these columns (order free); `wave` is optional, all or none per table:

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | name linking to the phase file | ids or `-` | owned paths, comma separated | 1 | draft |

- **Footprint**: each phase lists the files it owns (create, modify, delete). Phases in the
  same wave must have disjoint footprints (equal paths or a path inside another's count as
  overlap; a glob counts as its fixed prefix).
- **Footprint check** (an overlap check between phases, not a check of what a phase creates; that is the
  Authority map): before fixing the phase table, run `fgos resource-check --units <file.json>` on the
  draft (before the phase files exist) and `fgos resource-check --plan <plan dir>` after; fix the
  colliding pairs, cycles and layers it reports before you set a wave. Before setting `ready`, also run
  `fgos resource-check --portfolio --plan plans/<dir>`: it judges this plan against every other plan
  (a `blockedBy` cycle, a `blockedBy` naming no plan, an empty or invalid footprint are blocking; an overlap
  with another active plan is advice). The plan check calls the same verbs, so what it reports is what
  you see. Never judge overlap by hand: the referee is the only judge.
- **Waves**: a phase's wave is later than the wave of everything it depends on. Every phase
  whose dependencies are met starts at once; layers stay serial (a lower layer is merged into
  the plan branch before the one above it starts). The wave is derivable, so a table may leave
  every wave cell empty or drop the column: `fgos resource-check --plan <plan dir>` then prints the
  computed waves (dependencies first, a footprint overlap pushes a phase to the next wave), and a
  lead runs the phases by those. A table that writes some waves and leaves others empty is refused
  (`layer-missing`).
- **Plan branch**: a plan integrates on one plan branch, `<plan slug>/plan`; each phase has its own worktree
  and branch, and a phase never lands on the target by itself. How the lead runs the worktrees, merges, refreshes and
  lands is the skill the delivery workflow of the plan's domain names.
- **Hot files**: one writer per hot file per wave. A shared file (registry, manifest, index)
  goes to one phase or to a final serial phase. Generated files declared in `verify.regenerate`
  are rebuilt by the pre-land verification (Rule: design-principles (in AGENTS.md; set in .fgos/instructions/effective/rules.json)., principle 7).
- **Size**: a phase fits one short leader, about one to two days of work. Larger: split it,
  by file boundary first. A phase file with more than 8 numbered steps under its `## Steps`
  heading draws a warning from the plan check, never an error.
- **Execution**: each parallel phase runs as its own Workflow case in its own worktree (what a phase case takes over
  from an earlier one: `fgos-workflow`, "Leading a plan"). Keep at most 2 slices per case; a project with one family
  counts solo as a deviation (one slice per case).
- **Integration**: the last wave holds an integration phase that runs on a tree where the
  earlier phase branches were merged, and runs the domain's pre-land verify on the combined tree. A branch that passes alone does not prove the
  merge. The gate must also hold on a tree that has only some phases.
- **Phase file**: write it so a fresh leader runs it cold, from the file alone:
  1. inputs (what to read, with paths),
  2. the files it may write (its footprint),
  3. steps in order,
  4. the verify command and the pass condition: the phase's own tests plus the project's affected-test
     command (`fgos coding test run --base <branch point>`, which reads the project's `verify.tests`); a
     project that declares no test runner there names its narrow test files. The whole suite (`npm test`, `cargo test --workspace`
     or the project's equivalent) never runs inside a phase: it runs at release, and the pre-land verify runs the
     affected tests,
  5. rollback (how to undo the phase).

## 5. Rules

- A normal plan reaches `ready` in this order: the text lands as `draft`; the reality check, by a reader that did
  not write the plan, whose findings each get a disposition in the plan; the owner's approval; `ready`. A
  `lane: fast` plan takes neither the reality check nor the approval.
- The owner's approval also approves the plan's run frame, one line of the question's `scope.allows`:
  `Run frame: dispatches=<n>, mutatingDispatches=<n>, rigorFloor=<rigor>`, the ceiling of each phase case. `ready` is
  refused without it, the lead opens cases inside it with no further question, and only a case that needs more is
  asked again.
- `ready` is set last, and only after the check passes with no error; `fgos backlog set ... --status ready` asks the
  check itself and refuses a plan that fails it. It is a fact, so it is written through the door —
  `fgos backlog set plan:<dir> --status ready` — after the plan text has landed as `draft`: never a second land of the
  same file.
- `lead` and `running` come from the claim: `fgos backlog claim plan:<dir> --holder <role>`, then
  `fgos backlog set plan:<dir> --status running`. The door refuses `running` on a plan no claim holds
  (`claim-not-held`), and the check fails a plan the record calls `running` with no claim.
- The pre-land verification of the plan's domain doctrine runs the check on every plan a branch carries
  (`fgos coding plan check --diff <base>`, listed in `verify.checks` so `fgos coding verify` runs it); a marked
  plan that breaks the contract must not land, a legacy plan warns on the missing marker and fails only a legacy or
  missing status, and the head land frame refuses a land that drops `contract: plan-v1` from a marked plan.
- Cross-plan order and footprint overlap: the resource referee (`fgos resource-check --portfolio`) is the one
  judge, for the plan check and for admission alike. Overlap with another `ready` or `running` plan is a
  warning naming the plan and paths, never an error, and conflicts are met at land; a cycle or a dangling
  `blockedBy` is an error. Where no host binary resolves the check fails by name and never judges by hand;
  `blockedBy` is for a real ordering, never a workaround for a shared file.
- A plan blocked by an owner question stays `draft` as a whole, but every phase the answer
  does not touch is marked `ready` in the phase record (`fgos backlog set plan:<dir>#phase-<id> --status ready`) and may
  start. List the blocked phase
  and its question; do not hold the others.
- Prior art before design: Rule: before-touching-code, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- A follow-up on a topic whose plan is `done` (a new discussion, a new backlog row) either extends that plan or is a
  new plan. Extend it only when it keeps the same owner and footprint: its status goes back through the door
  (`fgos backlog set plan:<dir> --status draft`); a `done` plan holds no claim, so there is none to release, and `base`
  is never reset by hand — it is set by the claim that reopens the plan (`fgos backlog claim plan:<dir> --holder <role>
  --claim-base <sha>`, or `--advance --claim-base` when the claim passes to a successor). Keep every finished phase
  `done` and add the new ones, list the new discussion and rows in `source`, and
  say in the body why it was extended and what the earlier title meant. Before reopening, check that no plan
  lists it in `blockedBy` (reopening un-satisfies that wait); if one does, write a new plan instead. Otherwise write a
  new plan and cite the old one in `source`.
- Authority map: the validating reviewer rejects a plan whose map is missing or unproven (a row id that
  `fgos coding authority locate` does not return, a `declare` with no reason, an overlap with no `survivor:`).
  Until documentation H2 admission exists, that review is the independent admission step for each `declare`
  in the map; a new component still needs the owner's answered question (`fgos coding authority
  declare --approved-by <q-id>`, or `--approved-by discussion:<ds-id>#<D-ID>` for a settled discussion's decision). The check for `draft` and `ready` plans fails a missing `Authority map`
  heading, a row id that is not in the model and is not a `declare:` line, and an `overlaps` line without
  `survivor:`, and, for each row with `at:`, the failures of `fgos coding authority check --plan`; it skips the rule where the project has no model, and for plans created before 2026-11-24.
- No plan ids, phase numbers, audit labels or finding codes in code comments, test names,
  migration names or commit messages: describe the behavior.
- A planner ends its reply with the status block:
  `Status: DONE | DONE_WITH_CONCERNS | BLOCKED | NEEDS_CONTEXT`, a one-line summary, and
  optional concerns.
