---
contract: plan-v1
title: "The land plan-file guard reads its plan model from the domain pack that declares it"
status: withdrawn
priority: P3
blockedBy:
  - 261217-2108-plan-contract-one-coding-verb
footprint:
  - plans/261217-2113-land-plan-guard-reads-declared-plan-models/**
  - packages/host-runtime/contracts/domain-pack.v1.json
  - packages/host-runtime/rust/src/packs.rs
  - packages/host-runtime/rust/tests/packs.rs
  - domains/coding/pack.yaml
  - packages/supervision/rust/src/plan_guard.rs
  - packages/supervision/rust/tests/plan_guard.rs
  - apps/fgos/src/pack_exec.rs
  - apps/fgos/src/wiring/head_relay.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/head_relay.rs
  - apps/fgos/tests/pack_release.rs
  - apps/fgos/tests/pack_route.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/land/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/host-invocation-routing/spec.md
  - changelog.d/261217-2113-land-plan-guard-reads-declared-plan-models.md
base: e555338d9ae2cdcfe1f004d802fe4d6197f9ddb0
source:
  - p-kf4qq3kn5x
created: 2026-12-17
---

# The land plan-file guard reads its plan model from the domain pack that declares it

## Outcome

A domain pack says in its `pack.yaml` which files are its plans, which `contract:` id they carry, and which of its
verbs checks their content. The land guard reads that declaration and no longer knows the path `plans/<name>/plan.md`
or the name `plan-v1`. The coding pack is the first to declare a model, and its plans are guarded exactly as today. A
file that no declared model covers is not checked at all.

**The owner chose to wait for a second domain with plans** (see Owner questions), so this plan is withdrawn. Picked up
again, it also needs plan `261217-2108-plan-contract-one-coding-verb` (row p-swtkbr2abm), which creates the content check
verb that the declaration names.

## Facts this plan rests on

Read at `e555338d9a` on 2026-12-17.

| Fact | Evidence |
|---|---|
| The guard hard-codes two coding facts: the path (`is_plan_file`) and the marker value `plan-v1`. The other keys it reads (`status`, `footprint`, `host`, `lead`, `planner`, `base`) belong to the platform: the work-item record renders the claim keys, and admission reads the footprint. | `packages/supervision/rust/src/plan_guard.rs`; `packages/work-item/rust/src/render/artifact.rs` `PLAN_KEYS`, `DISCUSSION_KEYS` |
| Three places outside the guard call `is_plan_file`: the `fgos land` consent hook, and the branch and paths sides of the head land port. `discovered_work.rs` and `backlog_checkpoint.rs` use only the module's frontmatter readers. The observe source has a private function of the same name that sorts commits. | `apps/fgos/src/wiring/land.rs:249`, `head_relay.rs:362` and `:402`; `rg is_plan_file` |
| The guard also protects plans with no `contract:` line. Of the plans on disk, 113 have none, and one of those is `running`. | count over `plans/2*/plan.md`; `plans/261017-1313-fgos-platform-program-board/plan.md` |
| Only coding has a pack. Marketing and council have no `pack.yaml`, and no file of theirs names a path under `plans/`. | `ls domains/*`; `grep plans/ domains/marketing domains/council` |
| The host already reads every shipped `pack.yaml` from the running release, whose files it verifies once per process. A branch cannot change what it reads. | `apps/fgos/src/pack_exec.rs` `shipped`, `load_pack_rows`; `legacy_exec.rs` `resolve_payload` |
| The manifest reader refuses an unknown key, so the new key needs the schema and the reader in the same change. | `packages/host-runtime/rust/src/packs.rs` `parse` |
| The checkpoint also assumes `plans/<dir>/plan.md`. A second model at another path would be guarded at land, but its claim and status would not be rendered. | `apps/fgos/src/wiring/backlog_checkpoint.rs:62`, `:631`, `:691` |
| The blocking plan adds `fgos coding plan check`, and host code will call it by that name in two places: before `ready` is written, and when a fast plan is widened. It also makes the land read the pack manifests, with no new process, and adds a test fixture of a release that ships a pack. | `plans/261217-2108-plan-contract-one-coding-verb/` phases 1 to 3, read as a draft on 2026-12-17 |

Prior art: the rules came into `plan_guard` in `142757f4d6`, the head land port was filled in `7fca78c6f5`, and the
claim rule was added in `f099808dbf`. The history of the symbol shows no earlier declared plan model. Reused here: the
pack manifest reader, the payload locator and the glob matcher `fgos_write_scope::matches`.

Impact analysis: the provider answers `in-process`, but its tool was not available in the planning session. The caller
list above comes from text search alone, so that proof is weak. Phase 1 runs the impact tool before its first edit.

## Choices

| Choice | Chosen | Rejected, and why |
|---|---|---|
| What decides that a file is a plan | the declared file glob | The `contract:` value alone, as the row words it: the unmarked plans would lose the guard, and a new file could leave its marker out to avoid it. |
| What the `contract:` id does | It is the marker that must stay: a plan whose trunk text carries the declared id keeps it | Using it to pick between models on one glob: two models may not claim the same files, so there is nothing to pick. |
| An unknown or missing `contract:` on a file the glob covers | The envelope rules (footprint, host, claim) still apply | Skipping it: one invented word in a new file would let a branch write a claim line. |
| A file no model covers | Not checked at all | The envelope on every markdown file: it would judge files that are not plans. |
| Who names the envelope keys | The platform, fixed in `plan_guard` | The pack, as the row suggests: the platform writes and reads these keys, so a pack that renamed one would switch the guard off without anyone seeing it. |
| What the declared check verb is for | The two host calls of the plan check read it from the model, so the host stops naming `coding plan check` | Declaring it with no reader: a key nobody reads can be wrong without anyone seeing it. |
| A manifest or release that cannot be read | The land is refused as `plan-model-unreadable` | Treating it as "no model": a broken file would switch the guard off. |

## Acceptance criteria

1. [core] `plan_guard.rs` holds neither the plan path nor the marker value:
   `rg -n 'plan-v1|Some\("plans"\)|fn is_plan_file' packages/supervision/rust/src/plan_guard.rs` prints nothing.
2. [core] `domains/coding/pack.yaml` declares the model `plan-v1`, its glob `plans/*/plan.md` and its content check
   verb, and `cargo test -p fgos-host-runtime` proves the reader refuses a malformed declaration by name.
3. [core] For coding plans nothing changes: every existing case of `packages/supervision/rust/tests/plan_guard.rs`
   passes with the same refusal code.
4. [core] A file no declared model covers passes with every rule on, and a covered file with a missing or unknown
   `contract:` id is still refused for a claim line: cases in the same file.
5. [core] `fgos land` and a head's land still refuse when the model comes from a release's pack manifest, and a release
   whose pack manifest cannot be read refuses with `plan-model-unreadable`: the wiring tests in
   `apps/fgos/tests/supervision_verbs.rs` and `apps/fgos/tests/head_relay.rs`.
6. [core] Host code no longer names coding's check verb: `rg -n 'plan check' apps/fgos/src/wiring` finds no argv, and the
   ready and widen cases of the blocking plan still pass.
7. [core] Land runs no command and has no new step: `fgos land --json` reports the same step names as before, and the
   diff starts no process.
8. [core] The land, supervision and host invocation specs say where the model is declared, what an uncovered file means
   and who owns the envelope keys.

## Non-goals

- The rules of the content check, when it runs, and the Node script: plans `261217-2108-plan-contract-one-coding-verb`
  and `261217-2109-plan-contract-node-check-retired`.
- Letting the portfolio, the checkpoint, the claim render or the observe sources read a plan path other than
  `plans/<dir>/plan.md`. The first domain that needs another path brings that work.
- A plan model for marketing or council.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `planModel` key of the pack manifest | host-runtime/domain-pack.v1 | one optional mapping: `contract`, `files`, `check` |
| its rules in the manifest reader | host-runtime | grows `parse` in `packages/host-runtime/rust/src/packs.rs` |
| coding's declaration | coding-pack | data in `domains/coding/pack.yaml` |
| the guard's `PlanModel` argument | supervision | survivor: supervision; retired: `is_plan_file` and the `plan-v1` literal in `packages/supervision/rust/src/plan_guard.rs` |
| the host function that lists the declared models, and the check verb of the model that covers a path | host-surface | beside `load_pack_rows` in `apps/fgos/src/pack_exec.rs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Declare the plan model in the pack and make the guard read it](phase-01-declared-plan-model.md) | - | packages/host-runtime/contracts/domain-pack.v1.json, packages/host-runtime/rust/src/packs.rs, packages/host-runtime/rust/tests/packs.rs, domains/coding/pack.yaml, packages/supervision/rust/src/plan_guard.rs, packages/supervision/rust/tests/plan_guard.rs, apps/fgos/src/pack_exec.rs, apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/head_relay.rs, apps/fgos/tests/pack_release.rs, apps/fgos/tests/pack_route.rs, apps/fgos/tests/supervision_verbs.rs, packages/git/contracts/mutation-census.v1.json, docs/platform/land/spec.md, docs/platform/supervision/spec.md, docs/platform/host-invocation-routing/spec.md, changelog.d/261217-2113-land-plan-guard-reads-declared-plan-models.md | 1 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land land-plan-guard-reads-declared-plan-models/plan | lead |
| land the closing report | fgos land --paths "plans/261217-2113-land-plan-guard-reads-declared-plan-models/**" --message "<message>" | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| The guard that keeps two leads off one plan stops checking files no pack declares as plans | q-dhuqnp3llv |

### Split

One phase and one land: the manifest key, the guard and the host wiring do not work apart, and one revert undoes them.

## Owner questions

- q-dhuqnp3llv: Let each domain declare its own plan files to the land guard now, or wait for a second domain?
  **Answered by the owner on 2026-12-17: wait for a second domain.** This plan is withdrawn and row p-kf4qq3kn5x stays
  open with this plan as its design.

The rule the answer followed: if the answer is to wait, this plan is set `withdrawn` and the row stays open with this plan as its design. If the
answer is to go ahead, the plan goes `ready` after its facts about the blocking plan are read again in the landed code.

## Risks and rollback

- **The guard goes quiet by mistake.** A declaration lost from `pack.yaml` would leave coding plans unguarded. The
  wiring tests run against the repository's own `domains/coding/pack.yaml`, so removing it turns them red.
- **A broken release refuses lands.** With no readable pack manifest, every branch land is refused, because the guard
  cannot tell which files are plans. The blocking plan already refuses a land on an invalid manifest; this one adds the
  case of no verified release. The refusal names the file; activating the previous release repairs it.
- **Shared files.** The blocking plan edits the pack manifest, its reader and the land wiring too. It lands first, so the
  line numbers here will have moved.
- Rollback: revert the land commit. Nothing is stored outside the repository.
