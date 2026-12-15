# Validate and red-team: human gate door plan (2026-12-14)

Plan: `plans/261030-1029-harden-gate-door-two-levels/` (13 phases), base `74d843425c`.
Procedure: ak-plan `validate-workflow.md` and `red-team-workflow.md`, applied by the revising agent. This run had no
owner in the loop, so every validation question was answered from code evidence instead of an interview. The four
red-team lenses were applied in one pass rather than by spawned reviewers.
Tier: Full (13 phases). All four verification roles were used: fact checker, contract verifier, flow tracer and
scope auditor.

## 1. Verification results

- Claims checked: 58 (file paths, symbols, verbs and flags, test files, cargo package names, contract fields).
- Verified 51 | Failed 7 (all fixed below) | Unverified 0.
- Each failure was a stale claim carried over from the 2026-10-30 draft or a gap in the first rewrite. The table in
  plan.md "Why this plan was revised" records the stale paths: the hook table, the addon, the architecture manifest,
  the spec roots, the test runner and the Iron Law users. Findings F1-F12 below cover the gaps.
- Checks run against this tree:
  - `fgos resource-check --plan`: accept, 13 units, 0 findings. Every collision is between dependency-ordered waves;
    none falls inside a wave.
  - `node scripts/plan-contract-check.mjs --plan`: ok, no legacy warning.
  - Every test file the phases name exists, and so do the cargo packages `fgos`, `fgos-gateway`, `fgctl`,
    `fgos-questions`, `fgos-distribution`, `fgos-config`, `fgos-observe` and `fgos-work-state`.
  - The web scripts are `vitest run` and `tsc -b && vite build`.
  - `scripts/run-tests.mjs` builds the checkout's host (`cargo build ... -p fgos`, line 48), so the Node tests of
    phases 6, 8 and 9 see the new `gate` verb.

## 2. Validation questions (answered from evidence)

1. **[Architecture] Should the door keep its own question record and dashboard route, or ask through the questions door?**
   - Options: own record and route | questions door (Recommended).
   - **Answer:** questions door.
   - **Evidence:** the questions door already gives an owner-only answer by ancestry
     (`packages/questions/rust/src/usecase.rs:393`). It also has a `gateway:` route (`:418`) and S04 routes.
   - **Rationale:** design principle 1 (one door) and L10.
2. **[Assumptions] Can MCP be told apart from the dashboard by process ancestry?**
   - Options: ancestry | env marker set by the MCP adapter (Recommended).
   - **Answer:** env marker.
   - **Evidence:** `/mcp` is nested on the same router, process and token as REST (`apps/fgos-gateway/src/gateway.rs:1314`).
   - **Rationale:** ancestry is identical for both.
3. **[Data format] Should the Workflow round drop `approved` for `grant`?**
   - Options: replace | keep `approved` as the record and add `grant`, with admission deciding from the door (Recommended).
   - **Answer:** keep and add (F6).
   - **Evidence:** the fold reads `p.approved` (`src/workflow/case-projection.mjs:119`); rounds are written at
     `src/workflow/case-runtime.mjs:270`.
   - **Rationale:** no ledger format change, a clean rollback, and history stays readable.
4. **[Tradeoff] What should the merge digest be: the tree id or the patch-id?**
   - Options: tree id | `git patch-id --stable` against the merge base (Recommended).
   - **Answer:** patch-id (F5).
   - **Evidence:** the drift check already treats a patch-id-equal commit as delivered (`src/state/drift-status.mjs:91`).
   - **Rationale:** with a tree-id digest every trunk move re-asks an unattended merge (product priority 1 and 2).
5. **[Risk] Can the Node callers reach the door under the Work state lock?**
   - Options: allow | call before the lock (Recommended).
   - **Answer:** before the lock.
   - **Evidence:** `exec-under-hot-lock` (`packages/holder-lock/rust/src/hot_record.rs:258`); the hot lock is per write
     (`src/state/hot-lock.mjs:365`).
6. **[Scope] Should phase 7 (L) be split?**
   - Options: split into two phases | keep it, with two ordered commits (Recommended).
   - **Answer:** keep it.
   - **Rationale:** the Node half needs this repository's `riskPaths` rows, which need the schema from the Rust/config
     half. A split adds a wave and no parallelism. Steps 1-3 and 4-5 are separate commits.

## 3. Red-team findings and fixes

| # | Finding | Lens | Sev. | Evidence | Disposition and fix |
|---|---|---|---|---|---|
| F1 | Draft paths stale (hook table, addon, manifest, spec roots, test runner, Iron Law users) | Fact checker | Critical | `git log` of `4259868c5b`; `packages/distribution/rust/src/agent_hooks.rs`; `packages/component-authority/model/components.yaml` | Accept. All phases rewritten on current paths (plan.md "Why this plan was revised") |
| F2 | The door would duplicate the owner-question store (own pending record, own dashboard route, own channel check) | Scope critic | High | `packages/questions/rust/src/usecase.rs:393-460`; `apps/fgos-gateway/src/gateway.rs:1008` | Accept. A gate ask is a store question and a grant is a human-channel answer (phases 3-5) |
| F3 | The MCP marker cannot be set: `call_verb` goes through `VerbGateway::run_verb(args)`, which takes no environment, and MCP shares the REST process | Flow tracer | High | `apps/fgos-gateway/src/ports.rs:17-22`; `apps/fgos-gateway/src/mcp.rs:166`; `gateway.rs:1314` | Accept. Phase 5: `spawn_fgos_verb` takes an optional extra env; `build_mcp_service` wraps its gateway in an adapter that sets `FGOS_CALLER_CHANNEL=mcp`; `gateway.rs` added to the footprint |
| F4 | A dashboard approval of a Work item would be recorded as a terminal answer, so its channel would be lost | Contract verifier | Medium | `apps/fgos-gateway/src/gateway.rs:976` passes `--source gateway:<caller>` to `fgos answer` | Accept. Phase 4: `gate grant --source gateway:*` only (`source-not-allowed` otherwise). Phase 8: `answer --approve` forwards `--source` |
| F5 | A tree-id merge digest re-asks after every trunk move | Failure mode | High | `src/state/drift-status.mjs:91` (patch-id equivalence already used) | Accept. Phase 9 digest = `git patch-id --stable` against the merge base; tests prove a clean rebase keeps the grant and a content change drops it |
| F6 | Replacing `approved` with `grant` in Workflow rounds changes the ledger format, re-judges finished cases and makes rollback re-ask | Failure mode | High | `src/workflow/case-projection.mjs:119`; `src/workflow/case-runtime.mjs:270` | Accept. Phase 6 keeps `approved` as the record of a grant, adds `grant`, refuses a hand-written approval without a grant, and admission calls `require` (the authority). `src/workflow/store.mjs` leaves the footprint |
| F7 | `fgos authority check --diff` in phases 2 and 7 reports `packages/human-gate/**` unowned while the declare waits for the owner | Scope auditor | Medium | phase 1 defers the declare; `fgos authority check --help` (`--diff` refuses added violations) | Accept. Phases 2 and 7 accept only that finding and record it; phase 13 declares first, renders, then requires a clean check |
| F8 | The hook route can be forged by any same-user process piping a payload; the gateway token can be read by an agent | Security | High | `apps/fgos/src/wiring/questions_hook.rs:19,212` (the Claude caller is the session of the process environment, which an agent's own shell shares; the payload is stdin); `gateway.rs` bearer token | Accept as the owner's Q3 (a) limit, not a new decision. Phase 12 names both forge routes in the spec; every answer records `via`, writer and machine. Verifying the transcript was rejected: Claude may write the transcript after PostToolUse, and the transcript is just as writable |
| F9 | The questions receipt hook is documented as writing no project state; the new event writes an answer | Contract verifier | Medium | `apps/fgos/src/wiring/questions_hook.rs:4` | Accept. Phase 12 updates questions spec section 8; phase 5's use case is the only writer and is a separate entry from `answer` |
| F10 | Agent-caller tests are unreliable because the test runner itself may run under Claude Code | Failure mode | Medium | `apps/fgos/tests/git_recover_confirm_dead.rs:105,136` (orphaned owner subshell; `/bin/sh` copied as `claude`) | Accept. Phase 4 Rust tests use the same helpers; phase 6 mirrors them once in `test/helpers/owner-and-agent-callers.mjs`, reused by phases 8 and 9 |
| F11 | A sandboxed worker may have no `fgos` for the prompt's Iron Law self-check | Assumption | Medium | `src/runner/prompt-templates/worker-prompt-skill-pointer.txt` (Iron Law evidence section) | Accept. Phase 7: the prompt names the fallback (compare changed files to `riskPaths` rows with `ironLaw: true`); `approve` remains the enforcing check |
| F12 | `fgos answer --approve` with no pending gate question: should it refuse or answer? | Assumption | Medium | `apps/fgos-gateway/src/gateway.rs:961-976` (the dashboard approve button on any ask) | Accept. Phase 8 answers it as a clarification with the warning `no-pending-gate`, so a non-gate ask still works and nobody believes a grant was made |
| R1 | Split phase 7 | Scope | Medium | see validation question 6 | Reject: no parallelism gained |
| R2 | Make the door cache its fold | Scope | Medium | none, only a cost guess | Reject: no evidence; phase 3 measures p95 and opens an item only if it exceeds 20 ms (RUL104) |

Severity: 1 Critical, 6 High, 7 Medium. Of the 14 findings, 12 were accepted and 2 rejected.

## 4. Whole-plan consistency sweep

- **Superseded terms.** Searched every plan file for "tree id", "instead of `approved`", "no `approved`", "read as a
  clarification", "Work batch after T5", "fgos-gate" and `src/workflow/store.mjs`. None remains, except where plan.md
  "Why this plan was revised" describes the old crate name as history.
- **Plan and phase files agree:**
  - plan.md footprint and the phases table match the phase files: phase 5 has `gateway.rs`; phase 6 has the helper
    and no `store.mjs`; phases 7 and 9 have their test files; phase 12 has the decision baselines.
  - The Landing "on-disk format changes" and the Authority map row describe `approved` as a kept record.
  - The Risks table names all three forge routes and the patch-id digest.
- **Resource check.** `fgos resource-check --plan` after the edits: no collision inside a wave.
- **Unresolved contradictions:** none.

## 5. Owner action

Declaring the new component needs one answered question. Everything else above was settled from evidence.

- **What is happening:** the plan adds the `human-gate` component, which owner decision 55 approved on 2026-10-30.
  `fgos authority declare --kind component` refuses a new component without an answered owner question (`--approved-by <q-id>`).
- **Cause:** decision 55 came before the question store, so it carries no `q-` id the verb can check.
- **Options:**
  - (a) **Recommended, default:** approve declaring `human-gate`, with the row in
    `reports/human-gate-component-row.json` written by phase 1. Cost: one answer. Phase 1 runs the declare; if the
    answer comes later, phase 13 does.
  - (b) Implement without the declare and land with the new paths unowned. Cost: the authority check stays red, and
    the land gate refuses it.
  - (c) Hold the plan. Cost: the whole branch waits.
- **Recommendation:** (a).
- **Scope of the answer:** this one declare. It does not reopen decision 55 or answers 1a-4a.

Ask it with `fgos questions ask` (ref `plan:261030-1029-harden-gate-door-two-levels`). Record the `q-` id in plan.md
Host steps and Beyond the rule. This revision did not ask it, at the owner's request to skip process steps.
