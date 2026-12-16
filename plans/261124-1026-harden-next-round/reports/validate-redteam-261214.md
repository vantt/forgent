# Validate and red-team: HARDEN next round (2026-12-14)

The plan was revised on 2026-12-14. It now has 47 phases and is checked against `74d843425c`, plus the gate plan's
branch `plan/gate-door-two-levels` at `d603b6d2b6`. Procedure: `ak-plan` `validate-workflow.md` (Full tier, 5 or more
phases) and `red-team-workflow.md`, both run by the planner. The owner told the planner to decide from evidence, so the
interview steps were answered from the code. A question that truly needs the owner went to the plan's owner questions.

## Validation (Full tier)

- **Fact check (planner).**
  - Every footprint path in the phase table was checked with `test -e`. Before the fix, 14 existing-file paths were
    wrong; all are corrected. Examples: `apps/fgos/src/wiring/{supervision,questions,dispatch_decide,init}.rs`; the two
    seat-binding door names; `internal-route.lock-fd.v1.json`; `packages/execution/node-addon`;
    `src/report/capability-plan-lint.mjs`; `test/runner/land-vs-manual-commit.test.mjs`; the dispatch test names.
  - The rest are files a phase creates.
  - The counts in `phase-00-recount.md` §1 were re-measured by the security reviewer and hold: 249 files, 55 routes,
    22 rows, 14 bridge lines.
- **Commands.** Every `cargo test` line was checked against the crate names. Four lines passed two filters, which cargo
  rejects; they are fixed. `fgos authority check` needs `--all`; fixed.
  - `fgos-gateway` and `herdr-dashboard` are outside the workspace, so they now run with `--manifest-path`.
  - Plain `node --test` cannot load the host, so every phase uses the one-file test door (`run-one`, defined in
    `phase-00-recount.md`).
- **Contract check.** `node scripts/plan-contract-check.mjs --plan plans/261124-1026-harden-next-round` prints `ok`. It
  also passes with the status set to `ready` as a trial; the only warnings are cross-plan footprint overlap, which is
  advice. `fgos resource-check --plan` reports no collision inside the plan. One collision it found was fixed: wave 3
  shared `changelog.d/`, so each phase now names its own fragment file.
- **Assumptions answered from evidence (no owner needed):**
  - `fgos authority check --all` accepts a model path with no file. Tried by moving `src/portfolio/plan-sections.mjs`
    aside: ok, 0 problems. So 1a and 2 can share a wave.
  - A missing test file fails `run-tests` (status 1), so land gates that name deleted tests must change first.
  - The land reads main's config (`session_write_publish.rs:378,626`).

## Red team

Four reviewers ran: Failure Mode (Flow Tracer), Assumption Destroyer (Scope Auditor), Scope & Complexity (Contract
Verifier) and Security (Fact Checker). They raised 35 findings: 7 Critical, 19 High, 9 Medium. Every finding cited
file:line evidence, so none was auto-rejected.

**Dispositions:**
- 30 accepted: 27 applied to `plan.md`, the phase files or `phase-00-recount.md`, and 3 sent to owner questions.
- 3 accepted with changes (A, below).
- 2 rejected, with the reason given.

| # | Finding (reviewer) | Sev | Disposition | Where applied |
|---|---|---|---|---|
| 1 | Land reads main's config; gates name files the branch deletes (FM1) | Crit | Accept | Host step `fgos land --paths .fgos/config.yaml` before the branch; 4a and 4g edit the gates (`.fgos/config.yaml:350,357,378`) |
| 2 | 4e moves modules `registrations.mjs` imports (FM2) | Crit | Accept | 4e keeps `skill-wrappers.mjs` (moves in 5p), deletes the dead `git-hooks` re-export, owns `registrations.mjs` |
| 3 | Gate plan overlap wider than the file list (FM3, AD1, SC4) | Crit | Accept (A) | One park rule in the plan revision: semantic overlap parks (5a, 5b, 4a, everything from 3e on); line-level registry and baseline edits rebase |
| 4 | Pre-commit beacon switch refuses commits before activation (FM4, SEC5) | High | Accept | 1c is Rust-only (op plus fail table as tests); the hook switch and the Node deletion move to 5o, a release later |
| 5 | Partial lands leave unshippable states (FM5) | High | Accept | "Landable checkpoints" in plan.md; 3h–3j and 5p–5q never land apart |
| 6 | Route JSON compiled in; phases must regenerate (FM6, SC1) | High/Crit | Accept | Phases before 4a run `export-command-selectors.mjs` and list both JSON files; after 4a every verb change edits both files by hand; 4a's check uses `npm run fgos:dev` |
| 7 | 4e copies `refuse-symlink` (twin) (FM7) | Med | Accept | No copy; 5o moves it |
| 8 | 5c moves porting truth out of JSONL (FM8, AD8) | Med | Accept | Q-C revised (L3, recommended (b)); 5c parked on the owner; smoke test and missing paths added |
| 9 | Gate plan revised: `human-gate`, `src/native/human-gate-door.mjs` (AD2) | High | Accept | Plan revision, 5f inputs and footprint, 5o step |
| 10 | 1f deletes files `head-request.mjs` imports until 1g (AD3) | Crit | Accept | 1f deletes nothing; 1g deletes the seven files with `head-request.mjs` |
| 11 | Door rows missing from footprints (AD4) | High | Accept | 3d, 4c, 4d, 4g footprints and steps |
| 12 | `ARM_STATIC_IMPORTS` equality test (AD5) | High | Accept | `test/architecture.test.mjs` in 1b, 1e, 1g, 4b, 4c, 5e |
| 13 | Verify commands that cannot run (AD6) | High | Accept | Single cargo filters; `--manifest-path` for gateway and dashboard; real distill smoke test |
| 14 | 5a grep and footprint (AD7) | High | Accept | Anchored grep, missing files added, `work-state/spec.md` added |
| 15 | 4d deletes a module a test imports (AD8) | Med | Accept | `test/setup/agent-hooks.test.mjs` import repointed (line-level, not a park) |
| 16 | Phases over one session (AD9) | Med | Accept (A) | Not split: a phase above one session runs as checkpointed sessions on one branch, each ending at a green commit (stated in each file). Splitting 20 phases would double the shared-file waves for no gain in proof |
| 17 | Inconsistent park rule (AD9) | Med | Accept | Same as 3 |
| 18 | Rollback "revert a phase" is false (AD9) | Med | Accept | Rollback rewritten: revert in reverse order from the tip |
| 19 | 4a leaves the annotations contract registered (SC2) | High | Accept | 4a retires it in `contracts.yaml` and updates the descriptor and architecture map |
| 20 | 5q misses the release workflow and 28 `legacyNode` users (SC3) | Crit | Accept | 5q steps and footprint; the "one release" compatibility shims are now owner question Q-E, not an agent choice |
| 21 | 5b edits gate-plan gateway code and changes API with no changelog (SC4) | High | Accept | 5b parked; changelog fragment; REST `answer` kept until 5h |
| 22 | D-R11 moves merge consent onto land (trust boundary) (SC5) | Crit | Accept | Q-D in Beyond the rule; 5f parked on it; D-R11 rewritten |
| 23 | D-R4 overrides owner decision 76(b) (SC6) | High | Accept (A) | Kept as an agent decision: the owner-approved zero-Node outcome leaves no Node home for the hook. Stated in Beyond the rule, closes `p-kmjpeyui2e` Q1, reported to the owner; the parity-runner item goes to 3d step 1 |
| 24 | Declines and timed baselines dropped (SC7) | High | Accept | Acceptance 9 "declined by the owner" plus Q-F; acceptance 5 adds p50/p95 per route (live proof, fg-server2) |
| 25 | Missing changelog and catalogue entries (SC8) | Med | Accept | 3g, 5e, 5n, 5f, 5i |
| 26 | D-R2/D-R3 take others' decisions (SC9) | Med | Accept D-R3, reject D-R2 | D-R3 rewritten: no ownership moves, first to reach a frozen file deletes it. D-R2 stands: the discussion's goal is zero Node, the owner told agents to decide inside it, and the work-state spec already says "deleted, not ported"; Q-A now says other projects were not measured |
| 27 | Relay ports drop argument checks (SEC1) | Crit | Accept | 1e records every refusal code as vectors before porting; a test walks the file |
| 28 | Relay `session start/stop` frames lose `stopVerb` rules (SEC2) | High | Accept | 1e keeps them; 1g ports them with vectors; a table-walk test gates the `exec_payload` deletion |
| 29 | Lead write cage has no Rust owner (SEC3) | High | Accept | 1f step 1 `cage_of`; `originHold`, `rotation-in-progress` listed |
| 30 | MCP could answer owner questions (SEC4) | High | Accept | 5b deletes MCP `ask_work`/`answer_work`, with a test; `approve_work` goes in 5f (gateway in its footprint) |
| 31 | Manifest bump: frozen contract, digest, `require_git_addon` (SEC6) | High | Accept | Q-E; exactly-one payload with digest and a negative test; `require_git_addon` retired |
| 32 | Delete guard loses Codex zsh-trap and shell detection (SEC7) | Med | Accept | 1b wiring-test rows |
| 33 | `main-checkout-reset` drops two guards (SEC8) | Med | Accept | 1d step 1 |
| 34 | Ticket runner becomes an exec door (SEC9) | Med | Accept | 1e step 3: `current_exe`, path under the ticket dir, argv re-check, negative tests |
| 35 | Gate plan phase 05 owns `store.mjs`; 4b deleted its exports (planner's own check) | — | Applied | 4b leaves the dead exports to 5m |

**Rejected:**
- SC9 part D-R2. Reason given in row 26.
- FM5's "merge 3h–3j and 5p–5q into one phase". Replaced by the landable-checkpoint rule, which gives the same safety
  without 3-session phases.

## Decision delta and sweep

The plan files were searched for stale terms after the fixes: `fgos-gate`, `src/gate/door`, `Q-C default (a)`, the
old wave ranges and "three owner questions". Nothing is left.

What changed:
- **Owner questions** grew from three to six. Q-C is revised; Q-D, Q-E and Q-F are new.
- **Parked phases:** 5a, 5b and 5c are now parked.
- **Draft phases:** about 16.5 sessions (1a–1h, 2, 3a–3d, 4b–4g, 5j) runnable now.

The contract check was run again after every change and prints `ok`.
