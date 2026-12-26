---
contract: plan-v1
title: "fgos coding verify runs every cheap check, reports all red ones together, and starts the tests only when they are green"
status: draft
blockedBy: []
footprint:
  - domains/coding/rust/src/verify.rs
  - domains/coding/rust/src/settings.rs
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
   finds no text that describes `fgos coding verify` that way without the cheap checks.

## Non-goals

- Any check inside `fgos land` (decision of 2026-12-16, `docs/platform/land/spec.md`).
- A repair command per check, new checks, checks in parallel.
- Formatting or census drift that reaches main without a verify: `p-tf4smfnrei`, `p-uvb6zjvyaa`, `p-6nza57zzsi`.
- The tests check stopping at the first failing crate: `p-aid6tyusln`.
- The default Rust checks (check, clippy, build, tests): none is marked, so they behave as today.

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
covers it. A name that no entry of `verify.checks` carries is refused `settings-invalid`, naming it: a typo must not
silently leave a check unmarked. That includes a key set while `verify.checks` is empty.

**The loop** (`verify` in `domains/coding/rust/src/verify.rs`), over the list in its declared order:

- a cheap check runs even when an earlier cheap check was red;
- an unmarked check does not start once any check is red;
- a red unmarked check ends the run, as today;
- a caught signal ends the loop before the next check starts. Today the red exit of the interrupted child does that by
  itself; a cheap check no longer stops the loop, so it must be asked explicitly (`interrupted()`).

**The answer.** The evidence keeps its shape: `checks` holds every check that ran, with exit and time. The text answer
also prints one line per check that did not start (`<name>: not started`).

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
| 1 | [Verify reports every red cheap check together](phase-01-report-all-cheap-reds.md) | - | domains/coding/rust/src/verify.rs, domains/coding/rust/src/settings.rs, domains/coding/rust/src/test/cargo.rs, domains/coding/rust/tests/verify.rs, domains/coding/rust/tests/test_verbs.rs, packages/config/rust/tests/golden_snapshot.rs, core/config-schema/verify.schema.yaml, core/config-standard/verify.yaml, .fgos/config.yaml, domains/coding/AGENTS.md, domains/coding/pack.yaml, docs/how-to/use-fast-test-feedback-commands.md, docs/platform/component-authority/spec.md, changelog.d/261226-0915-verify-reports-every-red-cheap-check.md | 1 | draft |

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

Pending: a fresh reader checks the landed draft.

## Risks and rollback

- **A heavy check marked cheap by mistake** makes a run with a red cheap check wait for it. A red tree is still never
  reported as passed.
- **Several red cheap checks cost their full time together.** The four took 5 to 16 seconds in six recorded runs, 44 and
  68 seconds in two (discussion, section 3).
- **Until the release is activated**, `fgos doctor` and `fgos config check` on the old release warn that
  `verify.cheapChecks` is unknown and that doc lines differ. Verify works as today.
- **The benefit is small and unmeasured**: no recorded run had two cheap faults at once. The owner approved it knowing that.
- Rollback: `git revert` of the land commit. Evidence already written stays valid.

## Facts

- 2026-12-26, activated release `sha256:36f25a4d...`, two scratch projects: `cheap: true` on an entry made
  `fgos config show` of any path fail; `verify.cheapChecks` read normally, with a warning in `config check`.
- The plan this one waited for, `261223-2330-lead-verify-ticket`, is `done` (land `15fb8d3bf2`). No `ready` or `running`
  plan names any of these code or config files.
- Prior art: verify and `verify.checks` came with plan `261215-1327-coding-pack-test-and-verify`, which rolled its config
  values out in a separate land after a release for the reason above. `git log -S cheapChecks` finds no earlier key.
