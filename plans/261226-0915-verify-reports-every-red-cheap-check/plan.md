---
contract: plan-v1
title: "fgos coding verify runs every cheap check, reports all red ones together, and starts the tests only when they are green"
status: withdrawn
blockedBy: []
base: 67192adfc62a50b8ee4209ca000169985d1a9e8b
footprint:
  - domains/coding/rust/src/verify.rs
  - domains/coding/rust/src/settings.rs
  - domains/coding/rust/src/cli.rs
  - domains/coding/rust/src/test/cargo.rs
  - domains/coding/rust/tests/verify.rs
  - domains/coding/rust/tests/test_verbs.rs
  - packages/config/rust/tests/golden_snapshot.rs
  - core/config-schema/verify.schema.yaml
  - core/config-standard/verify.yaml
  - .fgos/config.yaml
  - domains/coding/AGENTS.md
  - domains/coding/pack.yaml
  - docs/how-to/use-fast-test-feedback-commands.md
  - docs/platform/component-authority/spec.md
  - changelog.d/261226-0915-verify-reports-every-red-cheap-check.md
  - plans/261226-0915-verify-reports-every-red-cheap-check/**
source:
  - plans/discussions/ds-3l4p5jn5vf-discover-p-ecofaploih/DISCUSSION.md
  - p-ecofaploih
created: 2026-12-26
---

# fgos coding verify runs every cheap check, reports all red ones together, and starts the tests only when they are green

> Withdrawn on 2026-12-26 with the owner's agreement, before any code: `p-6ql7xbzfcl` replaces it. Ordered groups of checks
> per moment give the same outcome, and `verify.cheapChecks` would have been thrown away. Direction:
> [checks and moments](reports/planner-261226-1035-checks-and-moments-direction.md).

Mode: standard (2 flags: public contract, a config schema; existing covered behaviour, the stop at the first red check).
A smaller lane would not cover it: the change adds a config key and edits a protected config section.

## Outcome

A person or agent that runs `fgos coding verify` on a branch with several cheap faults sees all of them in one answer,
before any test starts (D1 of `ds-3l4p5jn5vf`, end state approved in `q-4ihtfo46k6`). A project that names no cheap
check sees no change. In this repository the behaviour starts when a release that carries the change is activated.

## Acceptance criteria

1. [core] With two red cheap checks, one verify run reports both, the unmarked check after them does not start, the run
   exits 1 and the evidence says failed. Proof: `domains/coding/rust/tests/verify.rs` (both reported, not started,
   evidence) and `domains/coding/rust/tests/test_verbs.rs` (the exit, through the real config file).
2. [core] With all cheap checks green the unmarked checks run as today, and a list without marks still stops at its first
   red check. Proof: `domains/coding/rust/tests/verify.rs`; the existing test
   `the_first_failing_check_stops_the_rest_and_evidence_records_failed` keeps its assertions.
3. [core] This repository's plan contract, authority, format and citations checks are marked cheap; its tests check is
   not. Proof: `verify.cheapChecks` in `.fgos/config.yaml`.
4. [core] The config schema, the config standard, the coding doctrine and the how-to say what the command now does.
   Proof: `git grep -n "stopping at the first that fails\|stops at the first that fails" -- core domains docs .fgos/config.yaml`
   hits only the unchanged description of `verify.checks` in the schema, the standard and `.fgos/config.yaml`, each with
   the description of `verify.cheapChecks`, which states the exception, in the same section; every other hit names the
   cheap checks itself.

## Non-goals

- Any check inside `fgos land` (decision of 2026-12-16, `docs/platform/land/spec.md`).
- A repair command per check, new checks, checks in parallel.
- Formatting or census drift that reaches main without a verify: `p-tf4smfnrei`, `p-uvb6zjvyaa`, `p-6nza57zzsi`.
- The tests check stopping at the first failing crate: `p-aid6tyusln`.
- The default Rust checks (check, clippy, build, tests): their content and order stay, and none is marked unless a project
  marks it. Turning the defaults and the fixed thresholds into pack data that a project can override is its own backlog row.

## Design

**The mark is a second key, `verify.cheapChecks`: a list of names from `verify.checks`.** Default `[]`. For this
repository: `[plan-contract, authority, fmt, citations]`.

The discussion left the name of the mark to the planner. The obvious form, `cheap: true` on each entry of
`verify.checks`, was tried against the activated release and rejected: the schema of an entry admits only `name` and
`run`, so a release that does not know the mark refuses the **whole** config file (`config-schema ...
keyword=additionalProperties`), even for an unrelated key. Every machine that pulls main before it activates the new
release would lose every verb that reads config. An unknown key directly under `verify` is only a warning
(`config-unknown-key`), and `verify.checks` still reads. So the second key lands in one step with the code, on every
machine, and an old release simply behaves as today.

| Alternative | Why not |
|---|---|
| `cheap: true` per entry, in two lands with a release between | Waits for a release on every machine that shares main, with no check that they all have it; one early pull breaks a machine |
| The entry form plus a schema that tolerates unknown entry keys | The tolerance itself must first be released everywhere: the same wait |
| Treat every check before `tests` as cheap, no mark | Changes projects that declared a list and did not ask (criterion 2) |

**The key's rules.** `x-fgos-scope: project-only`, `x-fgos-sensitivity: command`, like `verify.tests`: it is read whole
from the trusted main checkout, so a branch cannot choose it. The existing `verify` entry of `protectedConfigPaths`
covers it. The names are matched against the checks verify will run: the project's `verify.checks`, or the pack's default
checks when that list is empty, so a project can mark a default check without copying the whole list. A name that matches
none of them is refused `settings-invalid`, naming it: a typo must not silently leave a check unmarked.

**What belongs where** (owner, 2026-12-26). `fgos coding verify` stays the one command that checks a branch; fgOS ships
the best default checks with the coding pack, and a project customizes them if it wants. Here the code holds only the
running rule; which checks are cheap is the project's data. The defaults themselves stay as they are in this plan.

**The loop** (`verify` in `domains/coding/rust/src/verify.rs`), over the list in its declared order:

- a cheap check runs even when an earlier cheap check was red;
- an unmarked check does not start once any check is red;
- a red unmarked check ends the run, as today;
- a caught signal ends the loop before the next check starts. Today the red exit of the interrupted child does that by
  itself; a cheap check no longer stops the loop, so it must be asked explicitly (`interrupted()`).

**The answer.** The evidence keeps its shape: `checks` holds every check that ran, with exit and time. The answer also
names the checks that did not start: one line each in the text (`<name>: not started`), and `notStarted` in the JSON
answer, added beside `evidencePath` and not written to the evidence file. A confined lead reads only the JSON, through
its ticket.

**The description of `verify.checks` stays as it is.** The commit hook judges `.fgos/config.yaml` with the activated
release, and a changed doc line there is a failing `config-doc-drift`; the branch's own render test
(`test/config/committed-config-render.test.mjs`) refuses the old line once the schema text changes. No text passes both.
So the exception is stated in the description of the new key, which the activated release reads only as unknown.

**Who edits `.fgos/config.yaml`.** The lead, as its own small fix (one file, under 20 lines): the commit helper of a unit
drops `.fgos/` paths (`packages/execution/engine/src/unit_run/git_port.rs`, `scoped_changed_paths`), so a worker's edit
would be lost.

**The policy digest.** `checksDigest` covers the mark only for a marked check, so a list without marks keeps its digest
and its evidence file name. Marking changes the digest, as any change of the policy does.

**Risk map**

| Component | Risk | Proof |
|---|---|---|
| Verify loop | medium: a wrong rule could report a red tree as passed | `passed` turns false on any red check and never back; tests of criteria 1 and 2 |
| Config key read by older releases | high if refused, none as designed | measured on the activated release, see Facts |
| Doctrine texts | low | the grep of criterion 4 |

impact-analysis: full (GitNexus present); a `git grep` for `VerifyCheck {` found the three files that build the struct,
all in the footprint.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Verify runs all cheap checks and reports them together | `coding-pack` | changes the existing verb; at: domains/coding/rust/src/verify.rs |
| Config key `verify.cheapChecks` and its reader | `coding-pack` | the `verify` section is owned by the coding domain and read through the existing config door; at: domains/coding/rust/src/settings.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Verify reports every red cheap check together](phase-01-report-all-cheap-reds.md) | - | domains/coding/rust/src/verify.rs, domains/coding/rust/src/settings.rs, domains/coding/rust/src/cli.rs, domains/coding/rust/src/test/cargo.rs, domains/coding/rust/tests/verify.rs, domains/coding/rust/tests/test_verbs.rs, packages/config/rust/tests/golden_snapshot.rs, core/config-schema/verify.schema.yaml, core/config-standard/verify.yaml, .fgos/config.yaml, domains/coding/AGENTS.md, domains/coding/pack.yaml, docs/how-to/use-fast-test-feedback-commands.md, docs/platform/component-authority/spec.md, changelog.d/261226-0915-verify-reports-every-red-cheap-check.md | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Protected config: this plan adds `verify.cheapChecks: [plan-contract, authority, fmt, citations]` to `.fgos/config.yaml`, inside the protected section `verify`. It names existing checks; it adds, removes or weakens none | pending |

### Split
One phase and one land: the code, the key and this repository's value are useless apart, and because older releases only
warn about the key, no release has to come between them. A `git revert` is a real way back.

## Owner questions

The approval question of this plan, which carries the Beyond-the-rule item.

## Reality check

Reader: a fresh agent that did not write the plan, by reading the code and records and running the activated release on scratch copies, 2026-12-26.
Worst case: a run whose first cheap check is red answers after about 83 seconds (the slowest recorded sum of the four) instead of under a second; a red tree is never reported as passed.
Not checked: nothing was built and no test was run; whether a sandbox can write `.fgos/config.yaml` in a worktree; a land after main changed the same config lines.

| finding | disposition |
|---|---|
| The commit hook refuses a new doc line for `verify.checks`, and the render test refuses the old one | accepted: the description of `verify.checks` stays; the new key states the exception, so no follow-up commit is needed. Rechecked by the planner on a copy of the real config: warnings only |
| No route for editing and committing `.fgos/config.yaml` in a linked worktree | accepted: the lead's own step, with the skip-worktree bit and a check of the commit |
| The measurements were out of date, and "no run had two faults" cannot be known | accepted: 26 records recounted, claim reworded |
| A confined lead would not see the checks that did not start | accepted: `notStarted` in the JSON answer |
| The stop on a signal had no proof | accepted: a test in step 4 |
| Verify lacked the config render test | accepted: added |
| The grep of criterion 4 was ambiguous | accepted: the allowed hits are named |
| Overlap with a wide draft plan was not named | accepted: Risks |
| `@fgos:why` needs the form `[actor] reason` | accepted: step 5 |
| The Git spawn declaration of `verify.rs` goes stale if its line or function changes | accepted: step 3 keeps both |

After the reading, on the owner's direction of 2026-12-26, the planner changed one rule (names also match the default
checks) and dropped this repository's list of checks from the pack's doctrine. The reader did not see these two changes.

## Risks and rollback

- **A heavy check marked cheap by mistake** makes a run with a red cheap check wait for it. A red tree is still never
  reported as passed.
- **A red cheap check no longer answers at once.** In the 25 full runs recorded on this machine the four took 5.8 to 83.2
  seconds together, over 20 seconds in seven. Today a red first check answers in under a second; it will wait for the rest.
- **Until the release is activated**, `fgos doctor` and `fgos config check` on the old release warn that
  `verify.cheapChecks` is unknown. Verify works as today.
- **The benefit is small and unmeasured.** One of 26 recorded runs stopped at a cheap check. Two cheap faults at once
  cannot be seen in the records, because verify stops at the first.
- **Overlap with a draft plan.** `261225-0948-coding-deliver-uses-the-design` claims `domains/coding/**`, the config
  schema and standard, and `.fgos/config.yaml`. Whichever lands second rebases; neither needs the other.
- Rollback: `git revert` of the land commit. Evidence already written stays valid.

## Facts

- 2026-12-26, activated release `sha256:36f25a4d...`, two scratch projects: `cheap: true` on an entry made
  `fgos config show` of any path fail; `verify.cheapChecks` read normally, with a warning in `config check`.
- The plan this one waited for, `261223-2330-lead-verify-ticket`, is `done` (land `15fb8d3bf2`). No `ready` or `running`
  plan names any of these code or config files.
- Prior art: verify and `verify.checks` came with plan `261215-1327-coding-pack-test-and-verify`, which rolled its config
  values out in a separate land after a release for the reason above. `git log -S cheapChecks` finds no earlier key.
