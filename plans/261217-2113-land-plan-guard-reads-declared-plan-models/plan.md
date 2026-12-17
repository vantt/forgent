---
contract: plan-v1
title: "The land plan-file guard reads its plan model from the domain pack that declares it"
status: draft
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
  - apps/fgos/src/main.rs
  - apps/fgos/src/wiring/head_relay.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/tests/head_relay.rs
  - apps/fgos/tests/pack_release.rs
  - apps/fgos/tests/pack_route.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/git/contracts/mutation-census.v1.json
  - scripts/lib/git-one-door-declarations.v1.json
  - docs/platform/land/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/host-invocation-routing/spec.md
  - changelog.d/261217-2113-land-plan-guard-reads-declared-plan-models.md
base: aa6b1106a75abe0dfbd35ce44fa71d94aedac7f3
source:
  - p-kf4qq3kn5x
created: 2026-12-17
---

# The land plan-file guard reads its plan model from the domain pack that declares it

## Outcome

A domain pack says in its `pack.yaml` which files are its plans, which `contract:` id they carry, and which of its
verbs checks their content. The land guard reads that declaration and no longer knows the path `plans/<name>/plan.md`
or the name `plan-v1`, and the host's two calls of the content check take the pack and verb from it instead of naming
`coding plan check`. The coding pack is the first to declare a model, and its plans are guarded and checked exactly as
today. A file that no declared model covers is not checked at all.

The owner chose on 2026-12-17 to build this now (see Owner questions). Plan `261217-2108-plan-contract-one-coding-verb`
(row p-swtkbr2abm), which created the check verb and the one walk over shipped packs, is done on main (`28d303d2ed`).

## Facts this plan rests on

Read at `aa6b1106a7` (origin/main) on 2026-12-17.

| Fact | Evidence |
|---|---|
| The guard hard-codes two coding facts: the path (`is_plan_file`) and the marker value `plan-v1`. The other keys it reads (`status`, `footprint`, `host`, `lead`, `planner`, `base`) belong to the platform: the work-item record renders the claim keys, and admission reads the footprint. | `packages/supervision/rust/src/plan_guard.rs` (`is_plan_file`, the marker rule in `plan_file_change`); `packages/work-item/rust/src/render/artifact.rs` `PLAN_KEYS`, `DISCUSSION_KEYS` |
| Three places outside the guard call `is_plan_file`: the `fgos land` consent hook, and the branch and paths sides of the head land port. `discovered_work.rs` and `backlog_checkpoint.rs` use only the module's frontmatter readers. The observe source has a private function of the same name that sorts commits. | `apps/fgos/src/wiring/land.rs:261`, `head_relay.rs:362` and `:402`; `git grep plan_guard::` |
| The guard also protects plans with no `contract:` line. Of the plans on disk, 113 have none, and one of those is `running`. | count over `plans/2*/plan.md`; `plans/261017-1313-fgos-platform-program-board/plan.md` |
| Only coding has a pack. Marketing and council have no `pack.yaml`, and no file of theirs names a path under `plans/`. | `ls domains/*`; `grep plans/ domains/marketing domains/council` |
| `pack_exec::shipped_all` is the one walk over the packs the verified release ships; `load_pack_rows` (the permission table) and the land door's `derived_files` use it. No verified release means no packs. A shipped pack whose manifest is invalid already refuses every `fgos land` with the pack's own code (`pack-manifest-invalid`, `pack-manifest-missing`), before the consent hook runs. | `apps/fgos/src/pack_exec.rs` `shipped`, `shipped_all`, `load_pack_rows`; `apps/fgos/src/wiring/land.rs` `derived_files`, called first in `run_land` |
| The manifest reader refuses an unknown key, so the new key needs the schema and the reader in the same change. Its last added key, `generatedFiles`, is the shape to follow (optional, `PackManifest::generated_files`, refused by name when malformed). | `packages/host-runtime/rust/src/packs.rs` `parse`; `packages/host-runtime/contracts/domain-pack.v1.json` |
| The host names coding's check in two places: `main.rs` installs `pack_exec::capture("coding", ...)` as the asker (`install_coding_pack`, type `AskCoding`), and `backlog_host::plan_check` prepends `["plan", "check"]`. Its callers are the ready check (`check_ready`, with `--as ready`) and `backlog_checkpoint::widen_refusal` (with `--only fast-lane --input -`). An unshipped pack answers `PlanCheck::NotShipped`. | `apps/fgos/src/main.rs:226`; `apps/fgos/src/wiring/backlog_host.rs:168-260`; `apps/fgos/src/wiring/backlog_checkpoint.rs:573` |
| A unit test installs a fake asker; it must keep working with no release. | `apps/fgos/tests/backlog_checkpoint.rs:5018` (`fast_lane_refusing_config`) |
| The fixture release that ships a pack is `apps/fgos/tests/pack_release.rs` (`Scene::with_pack`), with a stub manifest; `pack_route.rs` builds its scene there. The two wiring proofs of the guard (`a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves` in `supervision_verbs.rs`, `a_heads_paths_land_that_drops_a_plans_contract_marker_is_refused_by_the_plan_file_guard_before_any_ticket` in `head_relay.rs`) run with no release. | the three test files |
| The checkpoint also assumes `plans/<dir>/plan.md`. A second model at another path would be guarded at land, but its claim and status would not be rendered. | `apps/fgos/src/wiring/backlog_checkpoint.rs:62`, `:621`, `:681` |
| The mutation census pins the digests of most source files this plan edits (`main.rs`, `pack_exec.rs`, `land.rs`, `head_relay.rs`, `backlog_host.rs`, `backlog_checkpoint.rs`, `plan_guard.rs` and their tests); 2108 re-pinned it with `node scripts/git-one-door-scan.mjs --root . --write-census` and also re-pinned `scripts/lib/git-one-door-declarations.v1.json`. | `packages/git/contracts/mutation-census.v1.json`; 2108 closing report, Deviations |

Prior art: the rules came into `plan_guard` in `142757f4d6`, the head land port was filled in `7fca78c6f5`, and the
claim rule was added in `f099808dbf`. The history of the symbol shows no earlier declared plan model. Reused here:
the manifest reader and its `generatedFiles` pattern, the one walk `pack_exec::shipped_all`, the asker seam of
`backlog_host::plan_check` and `PlanCheck::NotShipped`, the fixture `pack_release.rs`, and the glob helpers
`fgos_write_scope::matches` and `globs_meet`. Nothing new is built where 2108 left a door.

Impact analysis: the caller list above comes from text search (`git grep`) alone, so that proof is weak. Phase 1 runs
the impact tool before its first edit.

## Choices

| Choice | Chosen | Rejected, and why |
|---|---|---|
| What decides that a file is a plan | the declared file glob | The `contract:` value alone, as the row words it: the unmarked plans would lose the guard, and a new file could leave its marker out to avoid it. |
| What the `contract:` id does | It is the marker that must stay: a plan whose trunk text carries the declared id keeps it | Using it to pick between models on one glob: two models may not claim the same files, so there is nothing to pick. |
| An unknown or missing `contract:` on a file the glob covers | The envelope rules (footprint, host, claim) still apply | Skipping it: one invented word in a new file would let a branch write a claim line. |
| A file no model covers | Not checked at all (owner, q-dhuqnp3llv) | The envelope on every markdown file: it would judge files that are not plans. |
| Who names the envelope keys | The platform, fixed in `plan_guard` | The pack, as the row suggests: the platform writes and reads these keys, so a pack that renamed one would switch the guard off without anyone seeing it. |
| What the declared check verb is for | The host's asker takes the plan file, finds the model that covers it and runs that pack's check verb; `backlog_host` and `main.rs` stop naming `coding` and `plan check` | Declaring it with no reader: a key nobody reads can be wrong without anyone seeing it. |
| An invalid pack manifest | Refused with the pack's own code, as 2108's `derived_files` already does, from the same `shipped_all` walk | A new code `plan-model-unreadable` (this plan's first draft): a second code for one fault, and the land refuses before the guard runs anyway. |
| No verified release | No models, so no plan file is guarded or checked, as `shipped_all`, the generated-files read and `PlanCheck::NotShipped` already answer | Refusing every land: every land test and every unreleased dev binary would need a release fixture, and an installed `fgos` always runs from a verified release. |
| Two packs whose globs can name one file | Refused `pack-manifest-invalid`, naming both packs | Picking one: the guard would depend on pack order. |

## Acceptance criteria

1. [core] `plan_guard.rs` holds neither the plan path nor the marker value:
   `rg -n 'plan-v1|Some\("plans"\)|fn is_plan_file' packages/supervision/rust/src/plan_guard.rs` prints nothing.
2. [core] `domains/coding/pack.yaml` declares the model `plan-v1`, its glob `plans/*/plan.md` and its check verb
   `plan check`, and `cargo test -p fgos-host-runtime` proves the reader refuses a malformed declaration by name.
3. [core] For coding plans nothing changes: every existing case of `packages/supervision/rust/tests/plan_guard.rs`
   passes with the same refusal code.
4. [core] A file no declared model covers passes with every rule on, and a covered file with a missing or unknown
   `contract:` id is still refused for a claim line: cases in the same file.
5. [core] `fgos land` and a head's land still refuse when the model comes from a release's pack manifest (the
   repository's own `domains/coding/pack.yaml`), and two packs whose globs meet refuse `pack-manifest-invalid` and the
   trunk does not move: the wiring tests in `apps/fgos/tests/supervision_verbs.rs` and `apps/fgos/tests/head_relay.rs`.
6. [core] Host code no longer names coding's check verb: `git grep -n '"coding"\|"plan", "check"' -- apps/fgos/src/main.rs apps/fgos/src/wiring/backlog_host.rs apps/fgos/src/wiring/backlog_checkpoint.rs`
   prints nothing, and the ready and widen cases of `apps/fgos/tests/pack_release.rs`,
   `apps/fgos/tests/backlog_checkpoint.rs` and `supervisor_widen_on_a_fast_plan` in `supervision_verbs.rs` still pass.
7. [core] Land runs no command and has no new step: `fgos land --json` reports the same step names as before, the diff
   starts no process, and one land walks the shipped packs once (`derived_files` and the model list share one
   `shipped_all` read).
8. [core] The land, supervision and host invocation specs say where the model is declared, what an uncovered file means
   and who owns the envelope keys.

## Non-goals

- The rules of the content check, when it runs, and the Node script: plan `261217-2108-plan-contract-one-coding-verb`
  (done) and plan `261217-2109-plan-contract-node-check-retired`. The pack's own check keeps reading `plans/` itself.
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
| the host function that lists the declared models, and the asker that runs the check verb of the model covering a plan file | host-surface | beside `shipped_all` in `apps/fgos/src/pack_exec.rs`; retired: `install_coding_pack`/`AskCoding` naming `coding` and the `["plan", "check"]` prefix in `backlog_host.rs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Declare the plan model in the pack and make the guard read it](phase-01-declared-plan-model.md) | - | packages/host-runtime/contracts/domain-pack.v1.json, packages/host-runtime/rust/src/packs.rs, packages/host-runtime/rust/tests/packs.rs, domains/coding/pack.yaml, packages/supervision/rust/src/plan_guard.rs, packages/supervision/rust/tests/plan_guard.rs, apps/fgos/src/pack_exec.rs, apps/fgos/src/main.rs, apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/head_relay.rs, apps/fgos/tests/pack_release.rs, apps/fgos/tests/pack_route.rs, apps/fgos/tests/supervision_verbs.rs, packages/git/contracts/mutation-census.v1.json, scripts/lib/git-one-door-declarations.v1.json, docs/platform/land/spec.md, docs/platform/supervision/spec.md, docs/platform/host-invocation-routing/spec.md, changelog.d/261217-2113-land-plan-guard-reads-declared-plan-models.md | 1 | draft |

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
  The first answer (2026-12-17 21:33) was to wait. **The owner reversed it on 2026-12-17 at about 21:50 and chose to
  build it now** ("261217-2113 làm luôn"). The plan is a draft again; its facts were read again against the landed
  code of the blocking plan at `aa6b1106a7`. The question store still holds the first answer; the reversal was given
  in the owner's chat.

## Risks and rollback

- **The guard goes quiet by mistake.** A declaration lost from `pack.yaml` would leave coding plans unguarded. The
  wiring tests run against the repository's own `domains/coding/pack.yaml`, so removing it turns them red.
- **No verified release means no guard.** An `fgos` run with no release manifest beside it (a bare `cargo build`
  binary) guards no plan file, as it already reads no generated-files key and checks no plan before `ready`. An
  installed or `npm run fgos:dev` host always runs from a verified release.
- **A broken release refuses lands.** An invalid pack manifest already refuses every land since 2108; this plan adds
  the overlapping-glob case to the same refusal. The refusal names the file; activating the previous release repairs it.
- **Shared files.** 2108 touched the same manifest, reader, land wiring and census; its line numbers are the ones above.
  A plan landing in between moves them again; re-read before editing.
- Rollback: revert the land commit. Nothing is stored outside the repository.
