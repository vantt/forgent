# Phase 1 facts and baseline

Date 2026-11-29 (Asia/Saigon). Worktree `261124-1030-checkout-crate-create-prune-held-remove-p01`, branch
`checkout-crate-create-prune-held-remove/p01`. Read-only; the only write is this file.

**Boundary question: none** (reasoning in step 3). **Footprint gaps: two** (step 2 and step 5); each adds one file to
phase 2 or phase 3. Neither is a boundary question.

## 1. The four copies

### 1a. `src/runner/repo-locks.mjs` creation helpers

| | `createWorktreeCheckoutSync` (81-93) | `addWorktreeSync` (106-112) / `addWorktree` (113-124) |
|---|---|---|
| branch | caller's `request.branch`; none means `createDetached` (91) | parsed from git-style argv `-b <b>` / `--detach` by `creationRequest` (96-105) |
| path | `request.path`; an existing empty placeholder is `rmdir`ed first (89) | same rule (89 via 107; 119) |
| base | `request.base` (port resolves; `HEAD` default in port) | `HEAD` when `-b`/`--detach` without base (104) |
| holds | asserts lock order `worktree-admin` rank 40 (82); takes `worktree-admin` in Node with `acquireSync`, wait default 30 000 ms (22, 85); hands it to the port as `[res.handle]` (91); releases in `finally` (92) | sync: same; async: `withWorktreeAdmin` (66, 117) |
| refusals | `lock-order-violation` (82); `HolderLockError('lock-held')` with `holders`, `timedOut` (70-78, 86); port refusals raw | lock-held rethrown as is (109); anything else wrapped `git worktree add <args> failed: <msg>` (110, 122) |
| provisioning | none | none |
| callers | `src/workflow/unit-handoff.mjs:343` (only production caller) | **no production caller**: only `test/runner/worktree-admin-multiprocess.test.mjs:11,38,79,102,103,115,124` and `test/runner/repo-locks-multiprocess.test.mjs:11,103-109`; comment at 95 says "remove with the last importer" |

`withWorktreeAdmin` (66) has no `src` caller other than `addWorktree` (117); `test/runner/merge.test.mjs:30` imports it
but never uses it.

### 1b. `src/workflow/unit-handoff.mjs` `createWorkflowWorktree` (338-345)

- Branch: `wf/<workflowRunId>/<unitId>` (288); recovery branch `wf/<run>/<unit>-recovery-<uuid>` (`src/workflow/runner.mjs:190`).
- Path: `worktreeDir` or a fresh `mkdtemp` `<tmpdir>/fgos-wf-wt-XXXXXX` (340), so an empty placeholder exists.
- Base: when `refs/heads/<branch>` already exists, its own oid (342-343). The port refuses any other base with
  `worktree-branch-tip-stale` (`packages/git/rust/src/worktree.rs:862-866`). Otherwise `baseRef` (callers pass `baseSha`, 300).
- Holds: worktree-admin through `createWorktreeCheckoutSync` under scope `worktreeAdminScopeName()` (343; `src/native/execution-door.mjs:427`), 30 s wait.
- Refusals: those of 1a, unwrapped; the caller wraps `could not create the unit's worktree on <branch>: <msg>` (302).
- Provisioning: none (no install, no setup, no record). Returns `realpathSync` of the path (344).
- Callers: `prepareUnitWorktree` (300), `src/workflow/runner.mjs:191` (recovery). Removal already goes through the
  checkout door: `cleanupWorkflowWorktree` → `removeWorktree` (352).

### 1c. `src/runner/merge.mjs` `performCatchUp` create and remove (651-740)

- Branch: `fgw/<id>` (`branchNameFor`). An existing registered checkout of it is reused and never removed (676-677).
- Path when none: `<trustedMain>/.fgos/runtime/git-catchups/<uuid>` (679-681); the path does not exist (no placeholder).
- Base: the branch's own tip `resolveRefSha(repoRoot, ownBranch)` (682).
- Create holds: none passed (`createGitWorktree(options).create(...)` with no `held`, 675, 682), so the port takes
  worktree-admin itself with a 5 000 ms wait (`packages/git/rust/src/refs.rs:995`). No Node lock-order assert.
- Custody: Land takes `dispatch-cwd` for the checkout itself, no wait, scope `catchup-source` (684-686). A refusal is
  `MergeError` with code `lock-held` and lock `dispatch-cwd` (687-689). Land holds it for Sync prepare, abort and
  continue (690-724) and releases it in `finally` (738).
- Provisioning: `provisionDependencies` + `runWorktreeSetupCommands` through the checkout door (706-707), for created and
  reused checkouts alike; no provisioning record is written (`record::write` only in `provision`,
  `packages/execution/checkout/src/provision.rs:354`).
- Remove (only when created, in `finally`, 730-736): Git port `remove` with `held` set to the custody handle,
  `expectedTip` set to the checkout HEAD and `deliveredTo` set to the branch tip. It uses its own evidence digest and
  keeps ignored bytes, the default (`packages/git/node-addon/src/git/worktree.rs:101-103`). A failure never throws: it
  prints `fgos: catchup checkout retained at ...` to stderr (735).
- Observation: when `package.json` declares dependencies, line 706 installs ignored `node_modules` without a record.
  The port then refuses with `worktree-ignored-bytes-preserved` (`packages/git/rust/src/worktree.rs:465-466`), and the
  created checkout is kept. This predates the plan and was not seen in a run here.
- Callers of `performCatchUp`: `src/verbs/merge/approve.mjs:459`, `src/verbs/merge/sync-root.mjs:237`,
  `src/verbs/merge/catchup.mjs:119`.

### 1d. `scripts/lib/git-ports.mjs` `pruneMissingCheckouts` (53-67)

- Input: listed registrations `{ name, checkout }` found under the run's dirs (`worktreeRegistrationsUnder`).
- Per entry: a checkout that is still present is left alone (`checkout-present`, 59). Otherwise it calls the Worktree
  port's `prune({ path })` on the main checkout (`repoPath: trustedMain`, 54-57) and passes no holds. The port takes
  admin itself, and it refuses a held `dispatch-cwd` (`packages/git/rust/src/worktree.rs:1601-1602`).
- Refusal rules (port `prune_missing_worktree`, `packages/git/rust/src/worktree.rs:1458-1520`): path present
  (`worktree-prune-path-present`), registration not proven owned by a completed create record
  (`worktree-prune-registration-unproven`), user-locked, backlink changed, WAL unreadable.
- Never throws: reason = `err.code ?? err.message` (63-65). `prune` is injectable (54).
- Addon: `openPort` → `ensureScriptAddon` loads the payload addon or stages this checkout's (18-30).
- Callers: `scripts/run-tests.mjs:614` (after the run dirs go; injectable `pruneCheckout`, 501) and
  `scripts/lib/test-file-watchdog.mjs:128` (`reapRunDirs`, after the dirs go; injectable `prune`).
- Launcher addon load: the launcher stages the addon into its env before the run (`scripts/run-tests.mjs:132,799`).
  `nativeDoor()` reuses the addon that `loadNativeAddon` already loaded (`src/native/door.mjs:85`). A `checkout.*`
  entry is therefore reachable on the same load path as today's port call.

## 2. What the crate already offers, and the exact API phase 2 adds

Crate `fgos-checkout` (`packages/execution/checkout/Cargo.toml:2`).

**Create.** `create(&CreateRequest)` (`src/create.rs:42-90`) already takes `cwd`, `repo_root`, `state_root`, `writer`,
`path`, `branch: Option<String>` (None = detached), `base: Option<String>`, `provision: Full|None` and `disposable`
(15-32). Only the `worktree` verb uses it (`apps/fgos/src/wiring/worktree.rs:273`). The addon has no entry for it:
`packages/git/node-addon/src/checkout.rs:193-231` exposes only the `fgw/<id>` creators and the verify checkout. Crate
test `a_branch_a_detached_head_and_a_literal_base_each_make_a_checkout` (`tests/checkout.rs:14-41`) already proves a
branch, a detached checkout and a literal base. An addon entry alone is not enough, because of two rule gaps:
- It passes `vec![]` holds (`create.rs:59`), so the port takes admin with a fixed 5 s wait. The Node copy waited 30 s
  and named the holders (`repo-locks.mjs:22,70-78`). `work_create.rs:71-110` (`register`) already does it right: it
  calls `with_admin(&main, wait_ms, ...)` (`src/admin.rs:12-37`) and removes the caller's empty placeholder (91-93).
- It does not remove an empty placeholder, so unit-handoff's `mkdtemp` path would be refused
  `worktree-destination-exists` (`packages/git/rust/src/worktree.rs:837-840`).

Phase 2 API: add `wait_ms: Option<u64>` to `CreateRequest`. `create` registers through the same `register` path as
`work_create.rs`: admin with the caller's wait (default `DEFAULT_ADMIN_WAIT_MS`), placeholder removed. Then
`create.rs:56-69` and `work_create.rs:94-108` are no longer two copies of registration.

- Addon entry: `checkout.createCheckout({ ctx, path, branch, base, provision: 'none'|'full', waitMs })` →
  `{ path, branch }`.
- Node: `createCheckout(repoRoot, { path, branch, base, provision, waitMs, scope })` in `src/runner/worktree.mjs`. It
  keeps the lock-order assert of `createRequest` (`worktree.mjs:384-386`) and the error mapping of `checkoutError`
  (355-375; `lock-held` → `HolderLockError`).
- The `worktree` verb gets `wait_ms: None` → the default wait. That changes the verb's wait from 5 s to 30 s; phase 2
  decides whether `None` should keep the port's own wait instead.

**Prune.** `orphan.rs`'s `prune_missing` (`src/orphan.rs:58-73`) cannot become public as is. It is private, takes the
crate-private `driver`/`main` pair and returns `Result<(), String>`. Its two callers wrap the string as a branch-keyed
refusal (`prune_failed`, 49-56; calls at 145 and 168).

- Phase 2 API: `pub fn prune_missing_checkout(ctx: &Context, path: &Path) -> Result<()>`, over the port's
  `prune_missing_worktree`. `Error::git` keeps the cause as the message (`src/error.rs:60-62`). `prune_missing` and
  both orphan callers use it.
- Addon entry: `checkout.pruneMissingCheckout({ ctx, path })` → `null`.
- Node: `pruneMissingCheckout(repoRoot, path)`. `pruneMissingCheckouts` keeps its per-entry never-throw policy and its
  reason string: the cause text arrives as `err.message`, so `reason` stays e.g.
  `worktree-prune-registration-unproven`.

**Remove under held custody.** Neither crate remove works while Land holds custody:
- `remove(&RemoveRequest)` (`src/remove.rs:215-309`) passes `vec![]` holds (282). The port then accepts only a free
  custody lock and refuses a held one with `worktree-custody-held-or-unknown`
  (`packages/git/rust/src/worktree.rs:550-571`).
- `remove_worktree(&WorkRemove)` (`src/work_remove.rs:40-73`) takes its own custody lease without waiting
  (`remove_under_custody` 88, via `git::custody`, `src/git.rs:146-159`). With Land holding `dispatch-cwd`, it refuses
  `LockHeld`.

What Land needs:
- delivered-to set to the branch tip and expected tip set to the checkout HEAD;
- provisioned bytes set aside first (`around_removal`, `src/remove.rs:186-210`);
- ignored bytes kept;
- the caller's custody handle passed through.

`WorkRemove` with `delivered_to: Some(tip)` already computes exactly that (`work_remove.rs:122-135`).

- Phase 2 API: `pub fn remove_worktree_held(request: &WorkRemove, custody: BorrowedHandle<'_>) ->
  Result<Option<Retained>>`. `remove_under_custody` takes the lease either from `git::custody` or from the caller, in
  one body.
- Addon entry: `checkout.removeWorktreeHeld(request, loans)`, where `loans: Vec<External<Loan>>` is consumed by
  `handover::consume` (`packages/git/node-addon/src/git/handover.rs:64-73`).
- Node: `removeWorktree(repoRoot, path, { deliveredTo, custody })` calls it through `withNativeLocks(nativeDoor(),
  [custody], ...)` (`src/git/native.mjs:6-9`). `withCheckoutCustody` already uses that shape
  (`src/runner/worktree.mjs:52-59`).

**Footprint gap (phase 2):** `mod handover` is private in `packages/git/node-addon/src/git.rs:11`; `checkout.rs` needs it
`pub(crate)`. Add `packages/git/node-addon/src/git.rs` to phase 2's footprint (one-line visibility change).

## 3. Boundary question

None.

- Custody of a Land candidate stays Land's. Land acquires `dispatch-cwd` (`merge.mjs:684-686`) and releases it (738).
  The crate only borrows the handle, which the port already accepts today (733). There is no new custody owner.
- Each copy's refusal rules either map onto an existing crate or port rule, or stay with the Node caller:
  - admin wait and holders: `admin.rs`;
  - empty placeholder: `work_create.rs:91-93`;
  - lock order: Node `createRequest`;
  - prune proof: the port;
  - kept by the caller: the launcher's never-throw list, unit-handoff's error wording, Land's "retained" warning.
- One behaviour shifts: if Land's catchup create uses the default wait, it waits up to 30 s for worktree-admin instead
  of 5 s. That is the door's own default (`DEFAULT_ADMIN_WAIT_MS`, `admin.rs:8`), not a new policy.

## 4. Baseline

- Worktree HEAD: `bc3b12d2f6d8dfa8dbd7f8dd9ea9617370d08ec9`. `main` has since moved to
  `6a305d3bf755a08b932903dfa17ddacee8c241a4` (not in this worktree).
- Load class: heavy (> 10). `uptime` read 10.16 / 15.32 / 14.13 before (08:30:03) and 41.22 / 22.96 / 16.86 at the
  timed cargo run (08:31:30), mostly from this phase's own build. Re-measure at the same class.
- Sandbox: this worktree's filesystem is read-only, including the plan directory. Evidence:
  `target/debug/.cargo-build-lock: Read-only file system (os error 30)`; `touch .fgos/runtime/...`: Read-only file
  system; `mkdir plans/.../reports`: EROFS.

| measure | result |
|---|---|
| `cargo test -p fgos-checkout` | The first run failed before building: `error: failed to open: .../target/debug/.cargo-build-lock  Read-only file system (os error 30)`. Re-run with `CARGO_TARGET_DIR` in the session scratchpad: warm-up 32.67 s (build 20.37 s); timed second run **9.96 s wall**, green, **47 tests** (lib 1, `tests/checkout.rs` 19, `tests/record.rs` 6, `tests/work.rs` 21, doc 0) |
| `node --test test/workflow/unit-handoff.test.mjs test/runner/merge.test.mjs test/runner/merge-land.test.mjs` | **could not run**: 15.98 s wall, 96 tests, 26 pass, 70 fail. Every failure is `git-addon-unavailable: addon not shipped on this channel: onboard this project with fgctl init` (code `git-addon-not-shipped`, `src/native/door.mjs:46`). `unit-handoff.test.mjs` fails at load (17:49, `executionVocabulary`). Declared tests: 15 + 81 + 14 |
| same files through `node scripts/run-tests.mjs <files>` | could not run: `EROFS: read-only file system, open '.../.fgos/runtime/git-addon/05b8e93ee22eb64e/fgos.node.36679.tmp'`, then `no test was run: ... the process door is unavailable: git-addon-unavailable` (47.78 s wall) |

Phase 4 or the lead must take the Node wall time and pass counts on a writable checkout with a staged addon, before the
phase 3 merge, at the same load class.

Line counts (`wc -l`, at `bc3b12d2f6`):

| group | files | lines |
|---|---|---|
| Node | `src/runner/worktree.mjs` 539, `src/runner/repo-locks.mjs` 124, `src/workflow/unit-handoff.mjs` 445, `src/runner/merge.mjs` 1203, `scripts/lib/git-ports.mjs` 84, `scripts/run-tests.mjs` 880, `scripts/lib/test-file-watchdog.mjs` 226 | **3501** |
| Rust | `packages/execution/checkout/src/*.rs` (15 files) 2756, `packages/git/node-addon/src/checkout.rs` 321 | **3077** |
| test | crate `tests/**` (5 files) 1309; `test/workflow/unit-handoff.test.mjs` 258, `test/runner/repo-locks-multiprocess.test.mjs` 110, `test/runner/worktree-ports.test.mjs` 139, `test/runner/worktree.test.mjs` 1013, `test/runner/merge.test.mjs` 1647, `test/runner/merge-land.test.mjs` 235, `test/scripts/run-tests.test.mjs` 1387, `test/architecture.test.mjs` 2692 | **8790** |
| other | door row yaml 37, `packages/git/contracts/mutation-census.v1.json` 5033, `test/suite-baseline.json` 513, `docs/platform/git/spec.md` 1473, `docs/platform/runner/spec.md` 230 | 7286 |

Two files outside the footprint will also change (see sections 2 and 5): `test/runner/worktree-admin-multiprocess.test.mjs`
(165 lines, phase 3) and `packages/git/node-addon/src/git.rs` (phase 2).

Guard and census today: `NAMED_DOOR_DEBT` lists the job at `test/architecture.test.mjs:1796`; census hashes for
`scripts/lib/git-ports.mjs` (1461), `src/runner/merge.mjs` (1624, rows 4886/4893), `src/runner/repo-locks.mjs` (1632),
`src/workflow/unit-handoff.mjs` (1769).

Criterion 2 note: over `src`, `rg "createGitWorktree\("` also matches the port's own Node binding at
`src/git/worktree.mjs:7` (`export function createGitWorktree(`), which stays. The door pattern excludes it with
`(?<!function )`; plain `rg` does not. Phase 4 should read that hit as the definition, not a call.

## 5. Tests to retire or move

| test | proves | owner after |
|---|---|---|
| `test/runner/repo-locks-multiprocess.test.mjs:95` `addWorktree runs git worktree add under the worktree-admin lock` | the `addWorktree` copy: lock-held while admin is held, then the add, then a wrapped port refusal | retire. Lock-held: crate `tests/work.rs:115` plus a new phase 2 crate test (create at branch/path/base with a held admin and the caller's wait). Node wiring: `worktree-admin-multiprocess.test.mjs:151` |
| `test/runner/worktree-admin-multiprocess.test.mjs:57` 8 processes x 20 rounds of `addWorktreeSync` | concurrent creates serialize under admin, every registration intact | **move**, not delete: it is the only multi-process proof of admin serialization. Rewrite the child onto the surviving door (`createCheckout` / `createWorkflowWorktree`) |
| same file `:74` main held does not block `addWorktree`; admin held does not block main | lock independence | move the add half onto `createWorkflowWorktree`; the main half stays as is |
| same file `:97` `addWorktree` under a held main scope is `lock-order-violation` | Node lock-order assert | move onto the surviving Node create (`createRequest` assert, `worktree.mjs:384-386`); no other test proves it |
| same file `:109` `addWorktreeSync` waits, then lock-held past `waitMs` with holders | admin wait and holders | retire; owned by crate `tests/work.rs:115` and the Node wiring proof at `:151` |
| same file `:144` `createWorkflowWorktree adds through the lock and releases it` | unit-handoff wiring | keep (now through the door) |
| `test/runner/merge.test.mjs:30` unused `withWorktreeAdmin` import | nothing | drop with `withWorktreeAdmin` |

These stay, because each proves more than a copy:
- `test/workflow/unit-handoff.test.mjs`: 15 tests on hand-off text and gates; none creates a worktree.
- `test/workflow/workflow-runner-worktrees.test.mjs:29,166`: unit-handoff create and cleanup wiring.
- `test/runner/merge-land.test.mjs:89,104` and `test/runner/merge.test.mjs:1596,1619`: catchup outcomes, the Land wiring
  proof. The new crate test owns "remove under held custody".
- `test/scripts/run-tests.test.mjs:521,569`: launcher policy with an injected prune. The new crate test owns "prune of a
  missing checkout"; the port owns its refusal rules.

**Footprint gap (phase 3):** `test/runner/worktree-admin-multiprocess.test.mjs` imports `addWorktree` and
`addWorktreeSync` (11, 38) and must change in the same commit that deletes them; add it to phase 3's footprint.
