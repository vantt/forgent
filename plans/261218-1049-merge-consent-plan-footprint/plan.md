---
contract: plan-v1
title: "Merge consent asks only about what the admitted plan did not show: the land diff against the plan's admitted footprint"
status: draft
priority: P1
blockedBy:
  - 261218-1049-questions-gate-answer-boundary
footprint:
  - plans/261218-1049-merge-consent-plan-footprint/**
  - packages/human-gate/rust/src/decide.rs
  - packages/human-gate/rust/src/subject.rs
  - packages/human-gate/rust/src/ops.rs
  - packages/human-gate/rust/src/lib.rs
  - packages/human-gate/rust/src/project.rs
  - packages/human-gate/rust/tests/decide.rs
  - packages/human-gate/rust/tests/require.rs
  - docs/platform/human-gate/spec.md
  - apps/fgos/src/wiring/human_gate.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/tests/supervision_verbs.rs
  - docs/platform/land/spec.md
  - changelog.d/261218-1049-merge-consent-plan-footprint.md
source:
  - p-i3g5mef3w7
created: 2026-12-18
---

# Merge consent asks only about what the admitted plan did not show

## Outcome

`fgos land` of a branch that serves a running plan no longer asks the owner about paths that plan's admitted
footprint already showed. When every path the branch changes lies inside the plan's footprint as it stood on the
trunk at the plan's claim base, the branch deletes no tracked file, and every high risk class the diff touches is
named by a footprint entry inside that class, the human gate door grants the merge by policy (`human-gate.auto`) and
the record names the plan and base that granted it. Any other land asks exactly as today: a path outside the
footprint, a deletion, a high class reached only through a wide glob such as `packages/**`, a branch that serves no
running plan, or a plan whose claim or footprint cannot be read. Land gains no step and no command runner; the Iron
Law stays a separate refusal, for the reason under Non-goals.

## Facts this plan rests on

Read at `3fddf83b72` (main) on 2026-12-18; refreshed at `cb95575664` (main, after `261218-1049-questions-gate-answer-boundary` landed at `b84b03bc51`) on 2026-12-18.

| Fact | Evidence |
|---|---|
| A merge is decided on its real diff alone: it asks when the diff is `high` (a high-class path, a deletion or outside reach) and for each raised reason. Nothing about the plan reaches the decision. | `packages/human-gate/rust/src/decide.rs` (`decide`, `SubjectKind::Merge` arm); spec section 5 |
| The land builds the merge subject from the branch's diff and asks in process; `Subject.hint` is never serialized or recorded, so an in-process hint can carry the plan footprint without a contract change to the subject. | `apps/fgos/src/wiring/human_gate.rs` (`land_subject`, `land_consent`); `packages/human-gate/rust/src/subject.rs` (`Hint`, `#[serde(skip)]`) |
| The land already names the plan it serves for its Observe record, from a `plans/<dir>/` path or a plan directory name inside the branch. A lead's plan branch is `<plan slug>/plan` (for example `land-trunk-transaction-only/plan` for `plans/261215-1220-land-trunk-transaction-only`), which that helper does not resolve today. | `apps/fgos/src/wiring/land.rs` (`land_plan`); `git branch -a`; plan contract section 4 (Plan branch) |
| The claim of a plan records its holder and `base`; the plan's admitted `plan.md` is on the trunk at that base. Widens recorded after admission reach `plan.md` only later, through the checkpoint. | `apps/fgos/src/wiring/backlog_door.rs` (claim document, `base`); `docs/platform/supervision/spec.md` section 4.2 |
| The Git door reads file contents at a commit without a new primitive. | `packages/git/rust/src/lib.rs` (`Inspect::read_paths_at`) |
| `portfolio::read_plan` parses a plan's frontmatter footprint; the run door's `plan_effective_footprint` is the nearest reader. | `packages/supervision/rust/src/portfolio.rs`; `apps/fgos/src/wiring/unit_run_host/host.rs` |
| Measured 2026-12-18: 20 of the last 80 non-merge commits were `high` (25 percent); the 28 triggering files cluster in `packages/execution` (8), `packages/*/contracts` (12), `packages/git`, `core/config-schema` and `.github/workflows`. | backlog row p-i3g5mef3w7 |
| `fgos gate show` displays a policy grant through `project::Grant`, which carries no reasons today; the basis entry reaches `show` only if the projection copies the `human-gate.auto` reasons onto the grant. | `packages/human-gate/rust/src/project.rs` (`Grant`, `project`) |
| The land spec says the land "reads no plan, backlog, discussion or rendered file" (section 1), while its consent step already reads plan files for the plan-file guard (section 5). Phase 2 states the one further read: the served plan's admitted `plan.md` at the claim base and its claim, at the consent step only. | `docs/platform/land/spec.md` sections 1 and 5 |
| The human-gate crate has one aggregate test target (`tests/all.rs`); `decide` and `require` are its modules, so their proofs run as `--test all decide::` and `--test all require::`. | `packages/human-gate/rust/Cargo.toml`, `tests/all.rs` |
| The spec's section 6 still lists the retired Node Iron Law paths (`src/runner/**`, `bin/fgos.mjs`); the live `iron-law` class in `.fgos/config.yaml` lists the Rust files. | `docs/platform/human-gate/spec.md` section 6; `.fgos/config.yaml` `riskPaths.classes.iron-law` |

## Decisions this plan takes

- **D1. The admitted footprint is `plan.md` at the claim base, without widens.** It is what stood on the trunk
  when the plan was admitted. Widens recorded later (pending or checkpointed) are a lead's own judgment and were not
  shown at admission, so a widened high path still asks; a widened low or medium path never asked anyway. Rejected:
  the effective footprint of `fgos supervisor footprint` (it joins the lead's own pending widens, so a lead could
  widen and then be granted on what it widened).
- **D2. A high class counts as shown only when a footprint entry names it.** An entry names class C when it is a
  concrete path C matches, or a glob whose literal prefix lies inside the literal prefix of one of C's patterns. For
  example `packages/human-gate/rust/src/**` names `human-gate` (`packages/human-gate/**`); `packages/**` and `**`
  name nothing. This is the row's "a class the plan did not name still asks". Made exact at refresh, only ever
  asking more: a class pattern counts only in the form `<Q>/**` with no `**` inside `Q`, and a glob entry names it
  when its leading literal segments match `Q` segment by segment (or the entry equals the pattern); a class whose
  patterns start with `**` (`**/migrations/**`, `**/*.sql`, `**/.env*`) is named only by a concrete entry. Each
  high-class write must lie inside an entry that names one of its high classes, so one listed file of a class does
  not open the rest of that class through a wide glob.
- **D3. Which plan a land serves comes from the branch, through the one helper that already answers it**
  (`land_plan`), extended so `<slug>/plan` resolves to the one running plan whose directory is
  `<YYMMDD-HHMM>-<slug>`. Zero or several matches resolve nothing, and the land asks. No flag is added, because a
  gate must not open for a typed flag (spec section 1). A branch name can be chosen by anyone; the grant it can open
  is bounded to paths that running plan's admission showed, and the record names the plan, so this is the same-user
  limit of spec section 7, stated in the owner question.
- **D5. The core names no coding word.** The human-gate crate takes an *approved scope*: a set of path globs plus
  a text naming its source. It never names plan, footprint, `plan.md` or backlog. The host's land wiring is the
  first and only supplier, from a coding plan's admitted footprint (D1); a land with no supplier has no approved
  scope and decides exactly as today. Core names: approved scope, scope source, names a class, the
  `approved-scope:<source>` reason. Coding names (host wiring only): plan directory, claim base, footprint,
  `<slug>/plan`. Supplying the scope from a domain pack's declared plan model (as
  `261217-2113-land-plan-guard-reads-declared-plan-models` does for the plan-file guard) is a later step, listed
  under Non-goals.
- **D4. The Iron Law stays its own refusal.** It is not a consent: it is the caller's own statement that a failing
  test came first (runner RUL34, spec section 1 "It does not own ... the Iron Law"). Folding it into the plan grant
  would turn a test-first proof into an approval nobody gave. Phase 1 records this reason in the spec.
  This change does not make the Iron Law worse or hide it: on an Iron Law path the land refuses
  `iron-law-unacknowledged` first, exactly as today, before consent is asked, and the agent's move is unchanged
  (prove the failing test, then `--acknowledge-iron-law`). That flag is a bare caller assertion, so it is the next
  jam once merge consent stops asking; it is row p-mi3rofswm7 (P1), not this plan. Nothing this plan adds is cleared
  by a caller flag.

## Acceptance criteria

1. [core] A merge subject whose high-class writes all lie inside an admitted plan footprint that names each touched
   class, with no deletion and no outside reach, decides `auto`; the same subject with one write outside, one
   deletion, or a class reached only through a wide glob decides `ask` with the same reasons as today. Proof:
   `cargo test -p fgos-human-gate --test all decide::`.
2. [core] The policy grant of such a merge is recorded as `human-gate.auto` whose `reasons` carry one entry
   `approved-scope:plan:<plan dir>@<base>` naming the plan and base that granted it, and `fgos gate show` displays it;
   the payload contract is unchanged (`reasons` is already a list of text). Proof:
   `cargo test -p fgos-human-gate --test all require::`.
3. [core] `fgos land <slug>/plan` of a branch inside its running plan's admitted footprint lands with no
   `merge-consent-missing`; the same land with one high path outside that footprint is refused
   `merge-consent-missing` with a `q-` id, as is a branch that serves no running plan. Proof: the land consent
   wiring test in `apps/fgos/tests/supervision_verbs.rs` (`cargo test -p fgos --test supervision_verbs`).
4. [core] `docs/platform/human-gate/spec.md` sections 5, 6 and 8 and its decision history state the plan grant,
   D1 to D4, and the live `iron-law` patterns; `docs/platform/land/spec.md` states that the consent reads the served
   plan; one `changelog.d/` fragment names the user-visible change. Proof: `fgos doc locate "merge consent plan
   footprint"` returns the human-gate spec; the fragment exists.
5. [core][live-proof: supervisor] On the activated release, the share of lands that ask is measured again over the
   next 80 non-merge commits after activation (same method as the 2026-12-18 measure in row p-i3g5mef3w7) and
   recorded in `plans/261218-1049-merge-consent-plan-footprint/reports/`. Provable only once the release that carries
   this change is active and 80 commits have landed through it.

## Non-goals

- No change to `riskPaths` classes or their risk (option B of the row is rejected as the plan: it weakens every land
  of those paths, plan or not).
- No change to the Iron Law, its level or `--acknowledge-iron-law` (D4).
- No change to context, plan or workflow-step gates, nor to `land --paths` (not asked today).
- No new verb, flag, land step, Git primitive or event type.
- No configurable case table (weights, tiers, demotion), no supply of the approved scope from a domain pack's
  declared plan model, and no fix of the Iron Law (row p-mi3rofswm7): the owner chose option A of q-jzlvzktpfh, one
  rule.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The merge decision grants by policy inside an admitted plan footprint (D1, D2) | human-gate | extends `decide` in `packages/human-gate/rust/src/decide.rs`; the approved scope arrives as an in-process `Hint` field (D5) |
| The plan basis of a policy grant, recorded as a `reasons` entry of `human-gate.auto` | human-gate/human-gate-event-payloads.v1 | no schema change: `reasons` is already a list of text |
| The land resolves the plan it serves and reads its admitted footprint at the claim base (D3) | land | extends `land_plan` and the consent closure in `apps/fgos/src/wiring/land.rs`; reads through `Inspect::read_paths_at` and `portfolio::read_plan`, adds no reader |

## Order

This plan runs after `261218-1049-questions-gate-answer-boundary` (`blockedBy`). Both write
`apps/fgos/src/wiring/human_gate.rs`, `docs/platform/human-gate/spec.md`, `packages/human-gate/rust/src/ops.rs` and
`packages/human-gate/rust/tests/require.rs`, and that plan removes `gate grant --ask` from `ops.rs`; this plan writes
against those files as they stand after it lands.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The door grants a merge inside an admitted plan footprint](phase-01-door-plan-footprint-grant.md) | - | packages/human-gate/rust/src/decide.rs, packages/human-gate/rust/src/subject.rs, packages/human-gate/rust/src/ops.rs, packages/human-gate/rust/src/lib.rs, packages/human-gate/rust/src/project.rs, packages/human-gate/rust/tests/decide.rs, packages/human-gate/rust/tests/require.rs, docs/platform/human-gate/spec.md | 1 | draft |
| 2 | [The land hands the served plan's admitted footprint to the door](phase-02-land-reads-served-plan.md) | 1 | apps/fgos/src/wiring/human_gate.rs, apps/fgos/src/wiring/land.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/land/spec.md, changelog.d/261218-1049-merge-consent-plan-footprint.md | 2 | draft |

Checked with `fgos resource-check --plan` and `node scripts/plan-contract-check.mjs --plan`: the two phases are
serial (phase 2 calls the crate API phase 1 adds) and share no file.

Footprint overlap with other plans (advice, met at land): `apps/fgos/src/wiring/land.rs` with any plan touching the
land wiring; `packages/human-gate` with the human-gate class. Plan `261217-2113` named in the row is `done`; plan
`261218-0042-authority-violations-to-zero` (row p-qshb4uhujq) shares no path with this footprint.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land 261218-1049-merge-consent-plan-footprint/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| A new way for a merge grant to be issued (trust boundary of the grant) | q-jzlvzktpfh |

### Split
Two serial phases by layer: the pure door rule first (its own proof in the crate), then the host wiring that feeds
it. One phase each is about half a day; nothing gains from a staged release, and the revert path is one revert of
the plan branch's land.

The plan branch is named with the plan's full directory so the land resolves the plan through `land_plan` as it
stands today, before phase 2 widens it to `<slug>/plan`.

## Owner questions

- q-jzlvzktpfh: May fgos land grant merge consent by itself when the diff stays inside the footprint of the plan
  as it was admitted? Answered by the owner on 2026-12-18: A (plan footprint grants), as this plan writes it.

## Risks and rollback

| Risk | Proof point at validating |
|---|---|
| D2's "names a class" rule is wrong for a pattern shape in use (for example `packages/*/contracts/**`), so a plan that did list the contract file still asks, or a wide entry grants. | A table test over every class pattern in `.fgos/config.yaml` and the bundled standard, with one concrete entry and one wide glob each. |
| The claim base is missing on plans admitted before claims carried it, so those plans keep asking. | Fail closed by design: no base, no hint, the land asks as today. |
| A branch named for another running plan's slug is granted within that plan's admitted footprint. | Stated in the owner question; the auto record names plan and base, so it is visible in `fgos gate show`. |

Rollback: revert the plan branch's land commit. No data migrates and no schema changes: the plan basis is a text
entry of the existing `reasons` list of `human-gate.auto`, so events written before the revert stay readable by the
reverted code.
