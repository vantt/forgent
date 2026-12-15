# Closing report: human gates in two levels (phase 13)

Date: 2026-12-15. Branch `plan/gate-door-two-levels`, rebased onto `origin/main` 116a4a77e9. Not landed, not
released, not pushed. Land, release and backlog writes belong to fg-server2 (sections 6 to 8).

## 1. What each phase built

| Phase | Built |
|---|---|
| 1 | New Rust crate `packages/human-gate` (component `human-gate`). The gate-bypass level reader moved into it, and `gate-bypass` is now a native route (`gate.level.show`). |
| 2 | `fgos gate check` is answered natively. The Node gate-bypass deciders are deleted. |
| 3 | The gate log in the Event Store (`human-gate` stream), plus the approval frame, the projection and the ops (`ask`, `grant`, `require`, `show`) in the crate. A cross-store proof. |
| 4 | Verb wiring for `fgos gate check, ask, grant, require, show, risk`, the `work:<id>[#gate]` question ref, and the Node adapter `src/native/human-gate-door.mjs`. |
| 5 | The Claude `AskUserQuestion` result answers the asking session's own question (PostToolUse hook, channel `hook:claude`). MCP cannot approve. |
| 6 | Workflow consent goes through the door: an approval is a door grant, admission requires it, and the drain folds an approval only under a grant. |
| 7 | Risk is decided from facts and `riskPaths` (config standard and schema). The Iron Law reads the same classes. The keyword list is out of the gates. |
| 8 | Work doors call `require`. Work drops its self-declared approved flag. |
| 9 | Merge consent on the real diff at `fgos approve` and `sync-root`. |
| 10 | Skills ask through the door. `gate-approve` is removed. |
| 11 | The scorecard and the task screen read the door instead of `work.gate-approve`. |
| 12 | Specs, the RUL35 supersede (D-ADR0091), knowledge units and the changelog fragment. |
| 13 | See below. |

Phase 13 itself did seven things:

1. **Self-approval gap closed.** A clear verdict out of the exploring-phase step now requires `work:<id>#contextApprove`.
2. **Workflow outside a repository, default A per q-dwutzjmlz6.** A Workflow with a human gate is refused at start (`event-store-no-repository`, and the refusal names `git init`). A Workflow with no gate still runs there.
3. **Rebase.** Rebased onto origin/main. The code was fitted to origin/main's `State::Defaulted` questions: a default is never consent. The generated views were regenerated, and the three gate contracts were declared through the authority door.
4. **Seal-lock risk measured and fixed.** In npm test, `sync-root --acknowledge-iron-law` failed with `event-seal-failed`.
   - Cause: the nested host call (`fgos gate ...` from a Node verb) ran its own end trigger. That trigger started a detached `events sync` child, which held `event-seal` while Land waited 5 s to seal.
   - Fix: `invokeHost` sets the recursion guard, as the host already does when it starts the payload. Under that guard the host's doors run no start or end trigger, so the Node verb's own triggers run the command's lifecycle once.
   - Proof: `apps/fgos/src/invocation_doors.rs`, test `a_dispatched_invocation_that_opens_the_store_runs_both_triggers_where_the_store_runs_and_a_nested_one_runs_none`. The proof also shows up in `test/event-store/triggers.test.mjs`: before the fix the nested gate call left an extra `event-store-end-trigger` record, and now there is none.
   - Spec: `docs/platform/event-store/spec.md`, "Two callers, one policy".
5. **Store-declaration vector rows for `gate`.** The `gate` verb now has vector rows on both sides, and the shell-entry import list names the gate door.
6. **Decision codes out of test names.** Two renamed test names no longer carry decision codes.
7. **This report.**

## 2. Commits (oldest first, on top of 116a4a77e9)

```
b676c12c5e docs(plan): revise the human gate door plan for today's code
1c2b5ee27e refactor(human-gate): move the gate-bypass level reader into a new human-gate crate
bf3516709f feat(human-gate): answer `fgos gate check` natively; delete the Node gate-bypass deciders
230fb0cb42 test(rust-host): regenerate the version envelope vector for the `gate` verb
3410ac1cdc feat(human-gate): gate log, frame, projection and ops in the crate
c9b628938a chore(authority): declare the human-gate component
50de2a597f feat(human-gate): fgos gate ask, grant, require, show and risk, and the Node adapter
8a32d33236 refactor(human-gate): the host adapter reads the gate-bypass level; the crate stays pure domain
300548daac feat(questions): the Claude AskUserQuestion result answers the asker's own question; MCP cannot approve
883f224559 feat(workflow): a gate approval is a human gate door grant; admission requires it
29b49ae11f feat(human-gate): decide risk from facts and riskPaths; the Iron Law reads the same classes
bd0f1e87f6 fix(workflow): the drain folds an approval only under a grant the human gate door holds
4272e67307 feat(human-gate): merge consent on the real diff at approve and sync-root
7367e997de feat(human-gate): Work doors require the human gate door; Work drops its approved flag
6c9e88090d feat(observe): the scorecard and the task screen read the human gate door, not work.gate-approve
7c71fc5633 feat(human-gate): skills ask through the gate door; gate-approve is removed
a48887d24e docs(human-gate): specs, the RUL35 supersede and the changelog describe the built gate door
b492a3126b fix(human-gate): a clear verdict out of the exploring step asks the context gate
979e8d0423 feat(workflow): a gated Workflow outside a repository is refused at start
a68475a212 fix(human-gate): fit the gate door to origin/main's defaulted questions; regenerate views
5258625ede fix(human-gate): declare the gate door's three contracts; the cross-store test folds a defaulted question
37ffd8dd08 test(human-gate): store-declaration vector rows for the gate verb; the shell entry's arm imports name the gate door
dd402013c0 fix(event-store): a host call a Node verb makes for a door runs no lifecycle trigger
dc5c7fd143 test(intake): renamed gate tests name no decision code
```

This report's own commit follows them.

## 3. Test evidence (closing gate, AC11)

### Cargo

`cargo test --workspace --no-fail-fast` on the rebased tree: 5960 passed, 2 failed, 14 ignored.

| Failure | Class | What settled it |
|---|---|---|
| `model_checks`: a human-gate contract file did not have exactly one row | Branch-caused, fixed | 5258625ede declared the rows. `model_checks` then passed 28/28. |
| `backlog_add` `two_adds_of_one_idea_at_once…`: lock-busy after 10 s under load | Environmental | Passed 20/20 on rerun. |

- `cargo test -p fgos-human-gate`: green.
- The `invocation_doors` tests (19) and `routing` tests: green after dd402013c0.
- `cargo clippy --workspace --all-targets -D warnings`: exit 0. `cargo clippy -p fgos` after dd402013c0: clean.
- Gateway: `cargo test` exits 0. Gateway clippy fails with three errors (`rmcp::model::ServerInfo` is deprecated at `mcp.rs:475-476`, and `map_or` at `gateway.rs:1036`). This is **pre-existing**: origin/main's `apps/fgos-gateway/src`, `Cargo.toml` and `Cargo.lock`, checked out into this worktree, give the same three errors.

### npm test

The full run on the rebased tree, before dd402013c0, covered 500 files and 5993 `test()` calls. It reported 32 `not ok` lines and seven files that hit the 600 s watchdog.

- The machine was under load (one fgos_git WAL test ran for more than 20 minutes).
- Disk fell to 14 GB free on `/`, and `/tmp` (tmpfs) was 79% used.

Every failing file was rerun on its own. Each one now falls into one of three classes.

**Branch-caused, fixed:**

| Failure | Fix |
|---|---|
| `test/architecture.test.mjs` "the shell entry statically imports only its leaves…": `bin/fgos.mjs` imports the gate door | 37ffd8dd08 |
| `test/cli/fgos-manifest.test.mjs` "every shape list has vector rows on its true and its false side": `gate mutatesStore` had no vector rows | 37ffd8dd08 |
| `test/event-store/triggers.test.mjs`, end-trigger and start-trigger records: one extra record each, from the nested `gate show` host call | dd402013c0 |
| `test/cli/fgos-iron-law-gate.test.mjs` sync-root, plus the approve/sync-root Land tests in `test/direct/fgos-merge.test.mjs`, `merge-gate.test.mjs` and `self-improve-loop`: `event-seal-failed` under load | dd402013c0. Removing the nested publish child removes the cause. Under load these also passed before the fix: 12/12, 50/50, 25/25 and 1/1 run singly. |

After the fixes, the branch-affected files (the 39 changed test files, plus the trigger, friction-client, convention-client, approve, workflow-runner-cli and gate event-store tests) ran together: **925 of 926 passed**. The one failure is the environmental door row below.

**Environmental:**

| Failure | Evidence |
|---|---|
| `architecture.test.mjs` "every door row holds…": `apps/fgos-gateway/web/dist/assets/index-*.js` contains `endSession` | A local web build in a git-ignored directory (`apps/fgos-gateway/web/.gitignore`). `endSession` comes from origin/main's `web/src/api/client.ts` (e5cf95d353). A checkout with no local `dist` passes. |
| `test/scripts/mailbox-live-confined.test.mjs` "two heads in two sandboxes…" | `copyfile` into `/tmp` fails with errno -122 (EDQUOT). `/tmp` is a 16 GB tmpfs at 79% used by other sessions. The test writes to `/tmp` directly. |
| `test/rust-host/dev-host.test.mjs` "concurrent dev consumers…" | Its 20 s barrier timed out 3 times under load, then passed 10/10 three times in a row at load about 3. |
| `test/workflow/workflow-runner-cli.test.mjs` `workflow answer --approve`: "Rust host timed out after 5000ms" | Load. Passed 6/6 run singly. |
| Watchdog timeouts in `fgos-merge`, `intake/plan`, `loop-verify-retry-breaker`, `closing-block`, `fgctl-init*` and `fgctl-upgrade`, and the dispatched cases in `spawn-worker`, `worktree-admin-multiprocess`, `workflow-runner-seats`, `help-routes` (manifest byte-identical) and the dev door | Load. Each passed singly: 50/50, 85/85, 10/10, 7/7, 3/3, 8/8, 19/19, 17/17, 6/6, 6/6, 8/8 and 10/10. |

**Pre-existing:**

- Gateway clippy (above).
- `node scripts/check-decision-codes.mjs` exits 1 with 244 findings, all on lines origin/main already carries. The branch's own two were removed in dc5c7fd143.

### Other checks

| Check | Result |
|---|---|
| `node scripts/export-command-selectors.mjs --check` | OK |
| `check-decision-citation-drift` | No new findings (76 baselined) |
| `doc-health` | 0 findings |
| `plan-contract-check --plan …` | ok |
| AC1 grep | Prints nothing. `HEAVY_KEYWORDS` appears only in `src/intake/classify.mjs`. |
| AC2 routes | `gate-bypass` is native with `gate.level.show`. `gate` is native with its six subcommands. There is no `gate-check` or `gate-approve` key. |

### Measures (plan only, against merge-base 116a4a77e9)

| Area | Files changed | Insertions | Deletions |
|---|---|---|---|
| `src bin` | 28 | 717 | 837 |
| `packages apps` | 76 | 6608 | 844 |
| `test` | 53 | 862 | 1364 |

The `src bin` row is net negative, so AC14 is met.

## 4. Named debt

1. **LAND BLOCKER: authority, six new `hexagon/order-downward` edges.**
   - The edges run from `discovery.mjs`, `plan.mjs`, `iron-law-gate.mjs`, `verbs/state/read.mjs`, `case-admission.mjs` (domain) and `case-verbs.mjs` to `src/native/human-gate-door.mjs` (infra).
   - The land gate runs `fgos authority check --diff {base}`, which refuses them. Evidence: `npm run fgos:dev -- authority check --diff origin/main` reports 6 new and 73 old violations.
   - Origin/main 9e4a670e91 set the hexagon order (entry, infra, use-case, domain, kernel). Node has no port-injection mechanism, and about 265 older use-case-to-infra edges have the same shape.
   - An exception line that names no backlog row is refused (`exception-no-row`), and this lead may not write the backlog.
   - Choice for fg-server2 or the secretary:
     - **(A)** Open one backlog row and add exception lines that reclassify these six files' edge to the gate door. Cite the row, following the `(placement: p-…)` precedent. This is the smallest change, and the Rust port of Work and Workflow (plan 261124-1026) retires it.
     - **(B)** The owner picks a Node port-injection mechanism wired at `bin/fgos.mjs`. That is a new mechanism under RUL104, so it needs an owner choice.

     Recommended: A.
   - **Resolved (A), commit 781a4936f8:** the six edges are owned exceptions under p-wqd7c2tfii: `hexagon: infra` lines on `discovery.mjs`, `plan.mjs`, `verbs/state/read.mjs` and `iron-law-gate.mjs` (reason ends "removed by p-wqd7c2tfii"), the two workflow files at their component's infra default, and the Iron Law wording moved to `iron-law-level.mjs`; `authority check --diff` reports 0 new violations. It still answers `exception-row-unknown` until the row file `plans/backlog/p-wqd7c2tfii-*.md` is landed on main and merged into this branch.
2. **`invokeHost` callers outside a Node verb now skip host triggers.** The callers are a script calling the decision-index authority model, `friction`, `convention` or `gate` through `invokeHost`. Any events they write stay durable in the open batch until the next trigger seals them (spec §16: nothing is lost). Accepted; recorded here, so it does not have to be found again.
3. **`src/native/host-bin.mjs` lies outside the plan footprint.** It is the one Node-to-host door, so the seal fix had to go there.
4. **The Defaulted-to-pending mapping has no owning proof of its own.** Only the exhaustive match enforces it at compile time, in `apps/fgos/src/wiring/human_gate.rs` and `cross_store.rs`.
5. **`.fgos/gate-bypass.json` deletion is left to main** (phase 1 note).
6. **D-ADR0091 recording in the decision index happens at land** (`fgos decision-index`).
7. **The gate `require` p95 (about 98 ms) was not re-measured** after the rebase.
8. **Pre-existing, not this plan's:** gateway clippy (section 3), and the `TaskDetail.test.tsx` D17 tier-2 note (phase 11).

## 5. Q-dwutzjmlz6

Default A is built. If the owner later answers B or C, that opens its own change (human-gate spec §11).

## 6. Live-proof items for fg-server2 (AC9, AC12)

- **AC9.** In a Claude Code session, run `fgos gate ask` and answer the question. Then `fgos gate show --json` must show the grant with channel `hook:claude`. A dashboard answer given on the second machine must be seen by `require` on the first machine after `fgos events sync`.
- **AC12.** Rehearse a rollback on a full clone. After events of the new release, the previous release must run `fgos events status`, `fgos doctor` and `fgos list` without refusing the `human-gate` stream.

Then, in order:

1. Resolve debt 1.
2. `fgos release check --worktree /home/vantt/projects/forgent-worktrees/261030-1029-harden-gate-door-two-levels`
3. `fgos land --branch plan/gate-door-two-levels`
4. Release and activation.
5. `fgos doctor` through the installed shim.
6. The owner-machine guide in Vietnamese.

Rollback: revert the merge and re-activate the previous release.

## 7. Phase status rows fg-server2 must set

Phases 1 to 13 are done on the branch. Each row is set through the work-item door; this lead writes no backlog:

```
fgos backlog set <plan-row-or-phase-id> --status done   # one per phase 1..13 of plans/261030-1029-harden-gate-door-two-levels
```

The plan's own status (`status: draft` in `plan.md`) moves to done through the same door once it has landed.
