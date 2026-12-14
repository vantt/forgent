---
contract: plan-v1
title: "Human gates in two levels: one Rust gate door decides, Work only shows"
description: "Move gate-bypass and gate-check into a Rust human-gate component, give it an Event Store log, ask and answer through the owner-question store, enforce grants at every guarded step, decide risk from facts, and retire self-declared approvals and the risk-keyword gates."
status: draft
priority: P2
created: 2026-10-30
revised: 2026-12-14
blockedBy: []
base: 74d843425c42e9e361b11d35f8459b65debba8d1
source:
  - plans/261021-1118-harden-low-layers-bottom-up/plan.md (owner decisions 55 and 56)
  - plans/reports/brainstorm-261029-1743-harden-gate-two-levels-shape.md
  - plans/reports/research-261029-1740-harden-gate-two-levels-facts.md
  - plans/261030-1029-harden-gate-door-two-levels/plan.md (draft of 2026-10-30, before the 2026-12-14 revision)
footprint:
  - plans/261030-1029-harden-gate-door-two-levels/**
  - Cargo.toml
  - Cargo.lock
  - packages/human-gate/**
  - packages/work-state/rust/src/lib.rs
  - packages/work-state/rust/src/work_source.rs
  - packages/work-state/rust/Cargo.toml
  - packages/observe/rust/src/scorecard.rs
  - packages/questions/rust/src/refcheck.rs
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/tests/**
  - packages/questions/contracts/refusals.v1.json
  - packages/event-store/contracts/consumers.v1.json
  - packages/host-runtime/rust/src/catalog.rs
  - packages/host-runtime/contracts/command-route-annotations.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/config/rust/src/bundle.rs
  - packages/config/rust/tests/**
  - packages/config/contracts/fixtures/**
  - packages/distribution/rust/src/agent_hooks.rs
  - packages/distribution/rust/tests/goldens/agent-hooks-vectors.json
  - packages/distribution/contracts/agent-hooks.v1.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/component-authority/model/components.yaml
  - apps/fgos/Cargo.toml
  - apps/fgos/src/main.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/invocation_doors.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/human_gate.rs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/wiring/questions_hook.rs
  - apps/fgos/tests/cli_tests.rs
  - apps/fgos/tests/human_gate_verb.rs
  - apps/fgos/tests/questions_hook.rs
  - apps/fgos/tests/questions_verb.rs
  - apps/fgctl/tests/goldens/uninstall-answer-failed.json
  - apps/fgctl/tests/goldens/uninstall-answer-plan.json
  - apps/fgos-gateway/src/remote_invocation.rs
  - apps/fgos-gateway/src/mcp.rs
  - apps/fgos-gateway/src/gateway.rs
  - apps/fgos-gateway/web/src/screens/TaskDetail.tsx
  - apps/fgos-gateway/web/src/screens/TaskDetail.test.tsx
  - .claude/settings.json
  - .fgos/gate-bypass.json
  - .fgos/config.yaml
  - core/config-standard/riskPaths.yaml
  - core/config-schema/riskPaths.schema.yaml
  - bin/fgos.mjs
  - src/cli/command-registry.mjs
  - src/native/human-gate-door.mjs
  - src/state/gate-bypass.mjs
  - src/state/store.mjs
  - src/state/replay.mjs
  - src/verbs/state/read.mjs
  - src/intake/discovery.mjs
  - src/intake/plan.mjs
  - src/intake/classify.mjs
  - src/intake/risk-keywords.mjs
  - src/evolve/iron-law.mjs
  - src/runner/iron-law-gate.mjs
  - src/runner/prompt-templates/worker-prompt-skill-pointer.txt
  - src/verbs/merge/approve.mjs
  - src/verbs/merge/sync-root.mjs
  - src/verbs/merge/iron-law-level.mjs
  - src/workflow/case-admission.mjs
  - src/workflow/case-projection.mjs
  - src/workflow/case-runtime.mjs
  - src/workflow/case-verbs.mjs
  - core/skills/fgos-fanout/SKILL.md
  - core/skills/fgos-routing/SKILL.md
  - core/task-specs/fgos-fanout.md
  - domains/coding/skills/**
  - domains/coding/task-specs/**
  - domains/coding/workflows/bugfix.yaml
  - domains/coding/workflows/feature.yaml
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - test/**
  - docs/**
  - changelog.d/261214-human-gate-door.md
  - scripts/check-decision-codes.baseline.json
  - scripts/check-decision-citation-drift.baseline.json
  - apps/fgos/tests/fixtures/**
---

# Human gates in two levels

Owner decision 55 (`plans/261021-1118-harden-low-layers-bottom-up/plan.md`, list item 55) and its owner answers,
decision 56 (Q1-Q4 all (a)). Shape:
[brainstorm-261029-1743](../reports/brainstorm-261029-1743-harden-gate-two-levels-shape.md) (its section "Owner
answer and HARDEN's challenge" overrides earlier sections). Facts of 2026-10-29:
[research-261029-1740](../reports/research-261029-1740-harden-gate-two-levels-facts.md). Revision record:
[reports/validate-redteam-261214.md](reports/validate-redteam-261214.md).

## Why this plan was revised (2026-12-14)

The 2026-10-30 draft deferred the build to a later Work batch. It is now built at once, on branch
`plan/gate-door-two-levels`, phases in order, and pushed for fg-server2 to land. Re-measured on main `74d843425c`:

| Draft assumption | What main holds now | Change in this plan |
|---|---|---|
| Hook table in `src/setup/agent-hooks.mjs` | Deleted in `4259868c5b`; the table is `hook_rows()` in `packages/distribution/rust/src/agent_hooks.rs` with `packages/distribution/contracts/agent-hooks.v1.json` and golden vectors | Phase 5 edits the Rust table; the precedent is the questions receipt hook (`203d4746ae`) |
| No pending-question store; the gate door owns `ask`, `grant`, a CLI channel check and new dashboard routes | The owner-question component exists (`packages/questions`, `docs/platform/questions/spec.md`): Event Store stream, owner-only `answer` by process ancestry (`answer-not-owner`), dashboard S04 lists and answers questions (`POST /v1/questions/{id}/answer`), receipt hook. Its spec's non-goals defer "folding gates and the `AskUserQuestion` hook" to the Work layer, which is this plan | The gate door asks and reads answers through the questions door (design principle 1, L10). No new gateway route, no new CLI channel check, no gate copy of the question. The door's own log holds only the subject and frame of each ask and the policy grants |
| Crate `packages/gate`, `fgos-gate` | `gate` already names the agent launch gate (`launch-gate` component, `packages/run-supervisor/rust/src/gate/`) and the Workflow ledger's `gate.answer` | Component `human-gate`, package `packages/human-gate`, crate `fgos-human-gate`, Event Store domain `human-gate` |
| Node reaches the door through a new addon module | The combined addon moved to `packages/execution/node-addon`; Node reaches native verbs through `invokeHost` (`src/native/host-bin.mjs`); `test/node-files-baseline.txt` lets Node only shrink | One thin Node adapter `src/native/human-gate-door.mjs` over `invokeHost` (one baseline line with its reason), called outside the Work state lock. No addon ABI change |
| `docs/architecture-manifest.json` | Replaced by the component authority model (`packages/component-authority/model/components.yaml`) | Model rows instead of manifest entries; a new component is declared with `fgos authority declare` |
| Specs under `docs/specs/*` | Moved to `docs/platform/*` (RUL34/35/37/64 in `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`) | Phase 12 paths updated |
| Focused tests through a lane runner `fr.mjs` | `node scripts/run-tests.mjs <file>...` runs chosen files and sets `FGOS_HOST_BIN` | Every phase names its exact commands |
| Iron Law used by `approve`, `sync-root` only | Also `src/verbs/merge/merge.mjs` and the worker prompt `src/runner/prompt-templates/worker-prompt-skill-pointer.txt` (passes the description) | Phase 7 moves both |
| `gate-check`, `gate-approve` routes `legacy-cli`; `gate-bypass` native (`work.gate-bypass.show`) | Unchanged | As planned |

## Outcome

- One Rust component, the **human gate door** (`packages/human-gate/rust`, crate `fgos-human-gate`), is the only
  authority that decides whether a guarded step needs a human (`decide`), records a question (`ask`), turns a human
  answer into a grant (`grant`) and refuses a guarded step without a grant (`require`).
- The door is the only writer of its events (`human-gate.asked`, `human-gate.auto`). They ride the Event Store, so a
  grant made on one machine reaches an agent on another and outlives the asking session. The question and its
  answer live once, in the owner-question store; the door never copies them.
- A grant is a policy grant (`human-gate.auto`) or an approving answer to the door's question given through a human
  channel: the Claude Code hook on the real `AskUserQuestion` result, the dashboard, or a terminal with no agent CLI
  among its process ancestors. An answer relayed by the secretary or a shaper is not a grant.
- Work and the dashboard only show gate state. No code decides from the Work view.
- Risk comes from facts of the action (written paths against one path-class table `riskPaths`, deletions, reach
  outside the worktree, size), never from words. `src/intake/risk-keywords.mjs` leaves every gate, the Iron Law
  included (RUL35 superseded).
- An agent can no longer approve itself by typing a flag.

## Acceptance criteria

1. [core] No production path keeps the old deciders: `rg -n "readGateBypassLevel|canAutoApprove|gateCheckUseCase|recordGateApprove|risk-keywords|classifyIronLaw" src bin core domains`
   prints nothing, and `rg -n "HEAVY_KEYWORDS" src` prints only `src/intake/classify.mjs` (Q2 (a)).
2. [core] Routes: `node -e` over `packages/host-runtime/contracts/command-routes.json` shows `gate-bypass` native
   with operation `gate.level.show`, `gate` native with subcommands `check`, `ask`, `grant`, `require`, `show`,
   `risk`, and no `gate-check` or `gate-approve` key; `node scripts/export-command-selectors.mjs --check` passes.
3. [core] A guarded step with no grant is refused by its verb, by name: `cargo test -p fgos-human-gate --test require`;
   the wiring proofs in `test/workflow/case-admission.test.mjs`, `test/intake/plan.test.mjs`,
   `test/intake/discovery.test.mjs` and `test/verbs/merge/approve.test.mjs`.
4. [core] An agent cannot grant: `fgos gate grant`, `fgos answer <id> --approve` and `fgos workflow answer --approve`
   from a caller with an agent CLI among its ancestors write nothing and refuse `answer-not-owner`; from a plain
   terminal they grant (`apps/fgos/tests/human_gate_verb.rs`, `test/workflow/case-admission.test.mjs`).
5. [core] A grant written on store A is honoured by `require` on store B after one sync:
   `cargo test -p fgos-human-gate --test cross_store`.
6. [core] A change inside the approved frame does not ask again; a write outside the frame or in a higher risk class
   does: `cargo test -p fgos-human-gate --test frame --test facts`.
7. [core] The Iron Law reads `riskPaths` classes with `ironLaw: true` and no description:
   `cargo test -p fgos-human-gate --test risk` passes, including the case that every former `MODULE_RULES` path still
   matches under this repository's `.fgos/config.yaml`; `node scripts/run-tests.mjs test/cli/fgos-iron-law-gate.test.mjs`
   passes; `test/evolve/iron-law.test.mjs` is retired with `src/evolve/iron-law.mjs`.
8. [core] The hook turns a recorded `AskUserQuestion` result into an answer of the asking session's own question and
   refuses another session's: `cargo test -p fgos --test questions_hook`.
9. [core][live-proof: fg-server2] Live: in a Claude Code session `fgos gate ask`, answer the question, and
   `fgos gate show --json` shows the grant with channel `hook:claude`; a dashboard answer on the second machine is
   seen by `require` on the first after `fgos events sync`.
10. [core] MCP cannot approve: `answer_work` takes no approve argument and `approve_work` with no grant is refused
    `merge-consent-missing` (`cargo test -p fgos-gateway mcp`).
11. [core] `npm test` and `cargo test --workspace` show no new red against the branch point (closing gate,
    `fgos release check --worktree <path>`).
12. [core][live-proof: fg-server2] Rollback rehearsal on a full clone: after events of the new release, the previous
    release runs `fgos events status`, `fgos doctor` and `fgos list` without refusing the `human-gate` stream.
13. [core] Specs, the RUL35 supersede (minted `D-ADR` id) and `changelog.d/261214-human-gate-door.md` describe the
    final behaviour: `node scripts/check-decision-codes.mjs`, `node scripts/check-decision-citation-drift.mjs` and
    `node scripts/doc-health.mjs` pass.
14. [debt-ok] Net Node size of the plan is below zero:
    `git diff --shortstat 74d843425c -- src bin` shows more deletions than insertions.

## Non-goals

- No new human channel beyond the three of decision 55, and no new dashboard route or screen: S04 already lists and
  answers store questions.
- No change to `ironLaw.level` semantics (RUL64) or to the test-first proof the Iron Law asks for; only its risk input
  changes.
- No change to the Work `awaiting-human` status machine (FSM edges stay); only what releases a consent park changes.
- No Workflow ledger cutover to the Event Store (RUL-WF-24 stays). The Workflow round keeps the answer text; consent
  comes from the door.
- No port of Work or Workflow to Rust (plan `261124-1026-harden-next-round` does that later; this plan owns the
  gate-related code first, and its Node edits are the minimum that moves authority to the door).
- No questions-component change beyond two: a `work:<id>[#<gate>]` ref form and the `AskUserQuestion` result route
  of the receipt hook.
- No land, release or activation on this branch; fg-server2 does them.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Component `human-gate`: decide, ask, grant, require, show, risk; level reader | declare: component human-gate | New Rust component approved by owner decision 55. Layering `stack=T3-event, hexagon=domain, orchestration-ring=none, domain-scope=core`; `uses: packages/config/rust, packages/write-scope, packages/git/rust` (the level reader resolves the project root as it does today); infra exception for `src/level.rs` (reads config files, as `packages/work-state/rust/src/lib.rs` does). Owns: gate decision, gate grant, enforcement at guarded steps. mustNotOwn: the question record (questions), Work item status (work-item). Phase 1 runs the declare (Host steps) |
| Level reader and `gate-bypass` provider moved | `work-item` | survivor: human-gate; retired: `packages/work-state/rust/src/lib.rs` level reader and provider, `src/state/gate-bypass.mjs` |
| `fgos gate check` (native) | `work-item` | survivor: human-gate; retired: `gateCheckUseCase` in `src/verbs/state/read.mjs`, `case 'gate-check'` in `bin/fgos.mjs`, route `gate-check` |
| Event Store consumer `human-gate` and its contract | `event-store` | Registered in `packages/event-store/contracts/consumers.v1.json` like `questions`; no Node cache |
| Gate questions through the questions door; `work:` ref form | `questions` | Reuses `ask`, `answer`, the owner check and S04; extends `refcheck.rs` with one form. survivor: questions; retired: none |
| `AskUserQuestion` result answers the asker's own question | `agent-hook-table` | One Claude PostToolUse row of kind `questions`; survivor: `questions` receipt hook; retired: none |
| Self-declared approval records | `work-item` | survivor: human-gate; retired: `gate-approve` verb, `recordGateApprove`, the `approved` flag on `work.move`, `move --approve`; the Workflow round's `approved` stops being an authority (kept as the record of a grant) |
| Risk from facts and `riskPaths` config section | `config` | Section registered through the config door (standard, schema, bundle); survivor: human-gate `risk`; retired: `src/intake/risk-keywords.mjs` as a gate input, `MODULE_RULES` in `src/evolve/iron-law.mjs` |
| Iron Law on `riskPaths` classes | `runner` | survivor: `src/runner/iron-law-gate.mjs` over `fgos gate risk`; retired: `src/evolve/iron-law.mjs` |
| Merge consent at `fgos approve` and `sync-root` | `runner` | Calls the door; no new flag |
| Node adapter to the door | `work-item` | `src/native/human-gate-door.mjs`, the one Node caller of `fgos gate`, until plan `261124-1026` moves its callers to Rust |

## Prior art (what existed, what is reused, what is missing)

Searched with `git log -S` on `gate-bypass`, `gateApprove`, `human-consent`, `HEAVY_KEYWORDS`, `canAutoApproveMergedGate`,
`read_gate_bypass_level`, `gateCheckUseCase`, `agent-hooks.mjs`, `AskUserQuestion`, `answer-not-owner`.

| Prior art | Where | Reused how |
|---|---|---|
| Owner-question store: ask, owner-only answer by process ancestry, dashboard answer, receipt hook | `packages/questions/rust`, `apps/fgos/src/wiring/questions.rs`, `questions_hook.rs`; spec `docs/platform/questions/spec.md` sections 4, 5, 8, 10 | The door's `ask` is a store question and a grant is an approving answer. The hook gains the `AskUserQuestion` result route |
| Workflow consent guard, digest-bound (`consent-missing`, `consent-stale`, `consent-subject-unknown`) | `src/workflow/case-admission.mjs` `guardMustRows`, fold `src/workflow/case-projection.mjs` `CASE_FOLD['gate.answer']`, digest `stepSubjectDigest` (`src/workflow/ref-digests.mjs`) | The model of `require`; its three refusal names are the door's. Phase 6 moves the consent source onto the door |
| Rust level reader with config-then-legacy fallback | `packages/work-state/rust/src/lib.rs` `read_gate_bypass_level` | Moved, not rewritten, into `fgos-human-gate` (phase 1), legacy fallback dropped (Q1 (a)) |
| Event Store consumer with no Node cache, store log adapter | `packages/event-store/contracts/consumers.v1.json` (`questions`, `mailbox`); `apps/fgos/src/wiring/identity_log.rs` `StoreLogDoor` | The door's log port is wired to the same adapter |
| Agent-ancestry check | `packages/identity/rust/src/resolve.rs` `agent_in_ancestry`, used by the questions caller | Reached only through the questions owner check; the door adds no second check |
| Native hook wiring of a questions event | `203d4746ae` (questions receipt hook) | Same file set for the PostToolUse row |
| Path-glob matcher | `packages/write-scope` (`globsMeet`, `matchesIncludingStore`) | `risk` matches `riskPaths` patterns with it; no second glob matcher |
| Iron Law module list | `src/evolve/iron-law.mjs` `MODULE_RULES` | Becomes this repository's `riskPaths` rows with `ironLaw: true` |
| Node to native verbs | `src/native/host-bin.mjs` `invokeHost` | The adapter's only transport |
| gate-bypass history D1-D11, tsk-224 measurement (83.6% false trigger) | `docs/history/gate-bypass/CONTEXT.md`, `docs/knowledge/why-gate-bypass-is-shaped-the-way-it-is/gate-bypass-design.md` | D2 (mechanical open-items check) and D11 (monotone toward asking) kept; D1 and D4 superseded by decision 55 |

Missing today, built here: a writer of gate events only the door owns; a grant that crosses machines; a refusal at
the guarded verb for the two skill gates and at merge; facts-based risk; human channels that exclude relayed
answers; the `AskUserQuestion` result route.

## Data flow (end state)

1. A guarded caller (skill via `fgos gate check`, discovery advance, materialize, `fgos approve` and `sync-root`,
   Workflow admission) builds a **subject**: kind (`context`, `plan`, `merge`, `workflow-step`), ref (`work:<id>` or
   `case:<run>#<step>`), facts (declared writes and capabilities before work; the real diff at merge), optional
   digest, hint text, raise reasons.
2. `decide(subject)` reads policy once (bypass level, `riskPaths`, open items, self-reported cost) and returns `auto`,
   `ask` or `deny` with reasons. `auto` appends `human-gate.auto` (a policy grant).
3. `ask(subject, question)` asks an owner question through the questions door (id `q-...`, ref names the subject) and
   appends `human-gate.asked {askId, subject, frame, approveOption}`. A Work item may also park (`awaiting-human`,
   display and frontier only).
4. A human answers the question: dashboard S04, `fgos questions answer` or `fgos gate grant` from a terminal with no
   agent ancestor, or the Claude hook on the real `AskUserQuestion` result. The questions door records the answer and
   its route (`via`), the writer (`src`) and machine (`origin`).
5. The guarded step calls `require(subject)`. The door folds its stream and the answers of its own questions and
   refuses with a named reason unless a grant covers the subject (inside the frame, or the same digest at merge).
6. `fgos gate show`, `fgos show`, `fgos questions`, the dashboard and the scorecard read state; only `require`
   decides.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Human-gate crate, level reader and `gate-bypass` (move)](phase-01-crate-and-level-reader.md) | - | Cargo.toml, Cargo.lock, packages/human-gate/rust/Cargo.toml, packages/human-gate/rust/src/lib.rs, packages/human-gate/rust/src/level.rs, packages/human-gate/rust/tests/level.rs, packages/work-state/rust/src/lib.rs, packages/work-state/rust/Cargo.toml, packages/host-runtime/rust/src/catalog.rs, packages/host-runtime/contracts/command-route-annotations.json, apps/fgos/Cargo.toml, apps/fgos/src/main.rs, apps/fgos/src/cli_projector.rs, apps/fgos/src/invocation_doors.rs, apps/fgos-gateway/src/remote_invocation.rs, apps/fgos/tests/cli_tests.rs, packages/component-authority/model/components.yaml, .fgos/gate-bypass.json, docs/platform/human-gate/spec.md | 1 | draft |
| 2 | [Native `fgos gate check`; Node gate-bypass deciders deleted](phase-02-native-gate-check.md) | 1 | packages/human-gate/rust/Cargo.toml, packages/human-gate/rust/src/lib.rs, packages/human-gate/rust/src/decide.rs, packages/human-gate/rust/src/subject.rs, packages/human-gate/rust/tests/decide.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, apps/fgos/tests/cli_tests.rs, bin/fgos.mjs, src/state/gate-bypass.mjs, src/verbs/state/read.mjs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-route-annotations.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, test/rust-host/command-routes.test.mjs, test/state/gate-bypass.test.mjs, test/node-files-baseline.txt, packages/component-authority/model/components.yaml, domains/coding/skills/fgos-coding-exploring/references/gate-mechanics.md, domains/coding/skills/fgos-coding-validating/references/gate-auto-approve-mechanics.md, domains/coding/skills/fgos-coding-exploring/SKILL.md, domains/coding/skills/fgos-coding-validating/SKILL.md, .agents/skills/fgos-coding-exploring/, .agents/skills/fgos-coding-validating/, plugins/fgOS/skills/fgos-coding-exploring/, plugins/fgOS/skills/fgos-coding-validating/ | 2 | draft |
| 3 | [Gate log, frame, projection and ops in the crate](phase-03-gate-log-and-ops.md) | 2 | packages/human-gate/rust/Cargo.toml, packages/human-gate/rust/src/lib.rs, packages/human-gate/rust/src/subject.rs, packages/human-gate/rust/src/log.rs, packages/human-gate/rust/src/frame.rs, packages/human-gate/rust/src/project.rs, packages/human-gate/rust/src/ops.rs, packages/human-gate/rust/src/channel.rs, packages/human-gate/rust/tests/frame.rs, packages/human-gate/rust/tests/require.rs, packages/human-gate/rust/tests/cross_store.rs, packages/human-gate/contracts/, packages/event-store/contracts/consumers.v1.json, Cargo.lock | 3 | draft |
| 4 | [`fgos gate` verb wiring, `work:` ref, `risk`, Node adapter](phase-04-gate-verb-and-node-adapter.md) | 3 | packages/human-gate/rust/Cargo.toml, packages/human-gate/rust/src/lib.rs, packages/human-gate/rust/src/risk.rs, packages/human-gate/rust/src/frame.rs, Cargo.lock, packages/human-gate/rust/tests/risk.rs, packages/questions/rust/src/refcheck.rs, apps/fgos/Cargo.toml, apps/fgos/src/main.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/tests/human_gate_verb.rs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, src/native/human-gate-door.mjs, test/node-files-baseline.txt | 4 | draft |
| 5 | [Claude `AskUserQuestion` answer hook; MCP cannot approve](phase-05-hook-and-mcp.md) | 4 | packages/questions/rust/src/usecase.rs, packages/questions/contracts/refusals.v1.json, apps/fgos/src/wiring/questions_hook.rs, apps/fgos/tests/questions_hook.rs, packages/distribution/rust/src/agent_hooks.rs, packages/distribution/rust/tests/goldens/agent-hooks-vectors.json, packages/distribution/contracts/agent-hooks.v1.json, packages/distribution/contracts/doctor-registry.v1.json, apps/fgctl/tests/goldens/, .claude/settings.json, apps/fgos-gateway/src/mcp.rs, apps/fgos-gateway/src/gateway.rs, test/setup/agent-hooks.test.mjs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-manifest.json | 5 | draft |
| 6 | [Workflow consent onto the door](phase-06-workflow-consent.md) | 4 | src/workflow/case-admission.mjs, src/workflow/case-projection.mjs, src/workflow/case-runtime.mjs, src/workflow/case-verbs.mjs, test/workflow/, test/helpers/owner-and-agent-callers.mjs | 5 | draft |
| 7 | [Risk from facts, `riskPaths`, Iron Law on the same facts, keyword list out of the gates](phase-07-risk-from-facts.md) | 4 | packages/human-gate/rust/src/decide.rs, packages/human-gate/rust/tests/decide.rs, packages/human-gate/rust/tests/facts.rs, packages/human-gate/rust/tests/risk.rs, core/config-standard/riskPaths.yaml, core/config-schema/riskPaths.schema.yaml, packages/config/rust/src/bundle.rs, packages/config/rust/tests/, packages/config/contracts/fixtures/, .fgos/config.yaml, src/evolve/iron-law.mjs, src/runner/iron-law-gate.mjs, src/runner/prompt-templates/worker-prompt-skill-pointer.txt, src/verbs/merge/iron-law-level.mjs, src/verbs/merge/approve.mjs, src/verbs/merge/sync-root.mjs, src/intake/classify.mjs, src/intake/risk-keywords.mjs, packages/component-authority/model/components.yaml, test/node-files-baseline.txt, test/evolve/, test/runner/prompt-templates.test.mjs, test/intake/classify.test.mjs, test/cli/fgos-iron-law-gate.test.mjs, test/direct/fgos-merge.test.mjs, test/direct/merge-gate.test.mjs, test/cli/fgos-approve.test.mjs, test/e2e/self-improve-loop.test.mjs | 5 | draft |
| 8 | [Work doors call `require`; Work drops its approval flag](phase-08-work-doors.md) | 6, 7 | src/intake/discovery.mjs, src/intake/plan.mjs, src/state/store.mjs, src/state/replay.mjs, bin/fgos.mjs, src/verbs/state/read.mjs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/questions.rs, apps/fgos/tests/questions_verb.rs, test/intake/, test/state/, test/cli/fgos-move.test.mjs, test/cli/fgos-intake-4.test.mjs, test/cli/fgos-return.test.mjs | 6 | draft |
| 9 | [Merge consent at `fgos approve` and `sync-root` on the real diff](phase-09-merge-consent.md) | 5, 7 | src/verbs/merge/approve.mjs, src/verbs/merge/sync-root.mjs, src/runner/iron-law-gate.mjs, test/verbs/merge/, test/cli/fgos-approve.test.mjs, test/direct/merge-gate.test.mjs, core/skills/fgos-fanout/SKILL.md, core/task-specs/fgos-fanout.md, .agents/skills/fgos-fanout/, plugins/fgOS/skills/fgos-fanout/ | 6 | draft |
| 10 | [Skills ask through the door; `gate-approve` removed](phase-10-skills-and-gate-approve-removal.md) | 8, 9 | domains/coding/skills/, domains/coding/task-specs/, domains/coding/workflows/bugfix.yaml, domains/coding/workflows/feature.yaml, core/skills/fgos-routing/SKILL.md, .agents/skills/fgos-coding-discovering/, .agents/skills/fgos-coding-exploring/, .agents/skills/fgos-coding-planning/, .agents/skills/fgos-coding-validating/, .agents/skills/fgos-routing/, plugins/fgOS/skills/fgos-coding-discovering/, plugins/fgOS/skills/fgos-coding-exploring/, plugins/fgOS/skills/fgos-coding-planning/, plugins/fgOS/skills/fgos-coding-validating/, plugins/fgOS/skills/fgos-routing/, bin/fgos.mjs, src/state/store.mjs, src/state/replay.mjs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, test/cli/fgos-gate-approve.test.mjs, test/cli/command-registry.test.mjs, test/cli/subcommand-flag-drift.test.mjs, test/cli/fgos-decision-kind.test.mjs, test/rust-host/command-routes.test.mjs, test/event-store/staging-returns.test.mjs, test/state/store.test.mjs, test/state/runtime-coordination.test.mjs | 7 | draft |
| 11 | [Observe and dashboard read the door, not `work.gate-approve`](phase-11-observe-and-dashboard.md) | 8 | packages/work-state/rust/src/work_source.rs, packages/observe/rust/src/scorecard.rs, apps/fgos-gateway/web/src/screens/TaskDetail.tsx, apps/fgos-gateway/web/src/screens/TaskDetail.test.tsx | 7 | draft |
| 12 | [Specs, the RUL35 supersede, knowledge units, changelog fragment](phase-12-docs-and-changelog.md) | 8, 9 | docs/, changelog.d/261214-human-gate-door.md, scripts/check-decision-codes.baseline.json, scripts/check-decision-citation-drift.baseline.json | 7 | draft |
| 13 | [Integration: combined tree, closing gate, closing report](phase-13-integration.md) | 10, 11, 12 | plans/261030-1029-harden-gate-door-two-levels/reports/ | 8 | draft |

Waves and hot files (checked with `fgos resource-check --plan` and `node scripts/plan-contract-check.mjs`):

- One writer per hot file per wave. `src/cli/command-registry.mjs` with the regenerated `command-routes.json` and
  `command-manifest.json` is written by phases 2 (`gate check`), 4 (the other `gate` subcommands, through the
  registry entry phase 2 made), 5 (hook help line), 8 (`answer`, `move` flags) and 10 (`gate-approve`), each in a
  different wave. Phase 4 also writes `apps/fgos/src/wiring/human_gate.rs` and `packages/human-gate/rust/src/lib.rs`
  after phase 3; phase 7 adds no module to `lib.rs` (its policy lives in `decide.rs`, which phase 2 created, and
  `risk.rs`, which phase 4 created).
- Each phase's footprint names every file it may write, generated files included (`command-routes.json`,
  `command-manifest.json` from `node scripts/export-command-selectors.mjs`, `Cargo.lock`, the skill renders from
  `npm run build:skills`). Wave-mates never regenerate the same file (`fgos resource-check --plan` shows no
  collision inside a wave).
- `bin/fgos.mjs`: phase 2 (wave 2), phase 8 (wave 6), phase 10 (wave 7). `src/state/store.mjs` and `replay.mjs`:
  phases 8 and 10. `packages/component-authority/model/components.yaml`: phases 1 (through `fgos authority
  declare`), 2 and 7. `test/node-files-baseline.txt`: phases 2, 4 and 7. All in different waves.
- `.claude/settings.json` (phase 5) is the repository's rendered hook file, edited the way `203d4746ae` did, by
  re-rendering from `hook_rows()`; never hand-written beyond that render.
- Phase 13 is the integration phase: it re-runs the full gate on the combined tree.

Phase size: every phase fits one agent session with focused tests. Phases 3, 7 and 8 are the largest (about one day
each); each was split by file boundary from the 2026-10-30 draft (phase 02 became 3 and 4; phase 07 became 10 and 11).

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| declare the new component before its first code lands (phase 1 step 1) | fgos authority declare --kind component --row plans/261030-1029-harden-gate-door-two-levels/reports/human-gate-component-row.json --approved-by q-3fdusgenyz | done 2026-12-14 after phase 3 (`npm run fgos:dev -- authority declare ...`), once the store showed q-3fdusgenyz answered; phase 13 re-runs `fgos authority check` only |
| mint the RUL35 supersede id (phase 12 step 1, needs the network) | fgos identity mint d-adr --json | implementing agent of phase 12 |
| closing gate on the plan's change against the branch point | fgos release check --worktree /home/vantt/projects/forgent-worktrees/261030-1029-harden-gate-door-two-levels | fg-server2 land machine (lead), before land |
| land the branch | fgos land --branch plan/gate-door-two-levels | fg-server2 land machine (lead) |
| doctor on the activated release after activation | fgos doctor | fg-server2 land machine (supervisor) |

### Cleanup

Standing rule. The implementing agents work only in this worktree; the land door removes it after land.

### Beyond the rule

| item | question |
|---|---|
| New component `human-gate` (`fgos authority declare`) | q-3fdusgenyz, answer (a) "G-a" (owner, 2026-12-14 21:46): approve declaring the component. Declared 2026-12-14 after phase 3, citing it |

### Split

Waves of disjoint phases on one branch, then one land. Splitting into staged releases would add twins (an old and a
new approval path side by side) that this plan deletes anyway; the reverse path is one revert of the merge plus
re-activating the previous release, and the state the plan touches outside the worktree (new Event Store events, one
new config section, new questions) is ignored or warned about by the previous release (acceptance 12 rehearses it).
The keyword floor is still ported in phase 2 and removed in phase 7 so that the first two phases stay a pure move
proven by the old case set.

## Owner answers (2026-10-30 17:26, decision 56)

The owner chose «1a 2a 3a 4a». Q1 (a): delete the legacy `.fgos/gate-bypass.json` fallback in phase 1. Q2 (a): the
heavy list moves into `classify.mjs` as a non-gating size hint; `src/intake/risk-keywords.mjs` is deleted. Q3 (a):
accept the same-OS-user limit; every grant records its channel and session (in this revision: the answer's `via`,
the event's writer `src` and machine `origin`), and the gate spec states the limit. Q4 (a): ship the small generic
`riskPaths` set (migrations, `*.sql`, CI workflows, `.env*`, secrets and keys). The full five-part questions are in
the 2026-10-30 draft (`git show 74d843425c:plans/261030-1029-harden-gate-door-two-levels/plan.md`).

## Owner questions

Answered: q-3fdusgenyz (approve declaring the `human-gate` component), answer (a) "G-a", owner, 2026-12-14 21:46.
The declare ran on 2026-12-14 after phase 3, citing q-3fdusgenyz. `fgos authority check --diff 74d843425c` then
refuses on three port-wiring edges and one problem that the component row and the phase 1 layout bring, not phase 3
or 4: the domain crate declares and uses the infra module `level.rs` (`lib.rs -> level.rs`, `decide.rs -> level.rs`
for `LEVELS`), the crate depends on `fgos-git` for the level reader's project root (`lib.rs -> packages/git`), and
the `level.rs` exception names no backlog row (`exception-no-row`). Moving `LEVELS` into `decide.rs` only turns the
second edge around (`level.rs -> decide.rs` breaks order-downward), so it was not kept. The fix is a layout choice
for the lead: move the level reader (and its `fgos-git` dependency) out of the domain crate into
`apps/fgos/src/wiring/`, or open the backlog row that removes the exception and accept the edges. Everything
else was settled from code evidence and is recorded in `reports/validate-redteam-261214.md`.

## Landing

- The branch is pushed once all phases are done; fg-server2 lands it (Host steps). It may land in one drop. If it
  must be cut, phases 1-2 can land alone (drop A: a language move, no on-disk format change, skills renamed to
  `fgos gate check`); phases 3-12 land together (drop B), because the door added in 3-4 and the paths it replaces are
  deleted only in 6-10 (L10 across the drop).
- fg-server2 after land: build, stage and activate the release; `fgos doctor` through the installed shim; the
  rollback rehearsal (acceptance 12); the live proofs (acceptance 9); an owner-machine guide in Vietnamese under
  `plans/reports/` (path from `fgos convention path`) naming pull, build, activate, doctor, the one smoke per drop
  and the rollback below.
- **On-disk format changes (drop B only):** new Event Store consumer `human-gate` with types `human-gate.asked` and
  `human-gate.auto` (project scope, sealed); new owner questions with refs `work:<id>#<gate>`; answers with `via`
  `hook:claude`; Workflow rounds and their `gate.answer` ledger events carry `grant` (a `q-` id) beside `approved`; Work stops writing `approved` on
  `work.move` and `work.gate-approve` (old events replay as plain answers or are ignored); new config section
  `riskPaths`; `.fgos/gate-bypass.json` is no longer read (drop A).

## Risks and rollback

| Risk | L x I | Mitigation |
|---|---|---|
| Same-user limit: an agent can deliberately fake a hook payload, answer from a detached terminal, or call the dashboard with the gateway token | M x H | Channel checks raise the bar from a flag to a deliberate forge; the answer records `via`, writer and machine; Q3 (a); the spec says it |
| Cross-machine grant arrives late (sync cadence) | M x M | `require` names the pending question id in its refusal; `fgos events sync` is the fix; question events are sealed on write |
| Frame matching too loose | L x H | Risk class is part of the frame; the merge check on the real diff is mandatory and digest-exact (phase 9, `git patch-id --stable`, so a clean rebase does not re-ask) |
| A Node call site spawns the host under the Work state lock | M x H | Every door call is placed before the lock is taken; the hot guard refuses `exec-under-hot-lock` loudly, and the phase tests run the real paths |
| Open Workflow cases and Work parks approved under the old flag ask again after upgrade | M x M | Fails toward asking; the owner guide lists `fgos workflow status` and `fgos list --status awaiting-human` before activation |
| The previous release refuses the new stream or config section on rollback | L x H | Acceptance 12 rehearsal before the land is announced; config readers of the old release warn `config-unknown-key` (config spec section 7), they do not refuse |
| Claude Code changes the PostToolUse payload | M x M | Parser keyed on the shape measured from real transcripts (`toolUseResult.answers`, question text to selected label); an unknown shape is a quiet no-op, so the owner answers on the dashboard |
| A large branch crosses five components | H x M | Small phases with focused proofs, waves only where files are disjoint, integration phase on the combined tree |

**Rollback:** revert the land merge commit and re-activate the previous release on every workspace and both
machines; record the revert SHA. Events of the `human-gate` stream and gate questions stay in the store; the previous
release ignores the unknown consumer's types (rehearsed, acceptance 12). If the rehearsal shows a refusal, fg-server2
does not land until a fix ships.
