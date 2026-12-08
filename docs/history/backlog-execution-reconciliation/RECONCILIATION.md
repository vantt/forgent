# Backlog ↔ execution reconciliation

Item: `tsk-3vv` (initial pass, 2026-08-08); updated under `p-xwlnza4fsz` (2026-12-08, `plans/261208-1033-full-gate-green-under-load/phase-09-backlog-reconciliation.md`). Reconciles every PBI row still marked `proposed` under `plans/backlog/` against the execution layer and codebase.

No PBI status is changed here. `plans/backlog/*.md` holds the authoritative per-row status; flipping a row's status belongs to the owning plan/land or explicit triage, not this reconciliation ledger.

## How to read a verdict

| Verdict | Means | Evidence required |
|---|---|---|
| `resolved` | Real code/state already satisfies the row's CoS | ≥1 fgOS item id (`tsk-*`) **and** ≥1 `path:line` |
| `partial` | Some claims satisfied, some not | Same, plus what remains |
| `open` | Nothing in the execution layer satisfies it, or full completion needs judgment/verification beyond the row | none — an honest "still proposed" |
| `stale` | The mechanism the row complains about no longer exists | a `path:line` or a commit sha |

Every `resolved`/`partial` citation below was read in the worktree at reconciliation time. A state field or a prior report was never accepted as proof — that is the failure mode this item exists to end. For rows added on 2026-12-08 without `tsk-*` execution items, each section summarizes the row's own file (title, why, done-when, related plans/notes) and explicitly notes where full code/live verification or owner judgment remains open.

## Result

- **2026-08-08 baseline (`tsk-3vv`)**: 31 proposed rows: **7 resolved**, **2 partial**, **2 stale**, **20 open**.
- **2026-12-08 pass (`p-xwlnza4fsz`)**: **230 proposed rows** under `plans/backlog/`: **3 resolved** (retained from baseline), **2 partial** (retained from baseline), **1 stale** (`p-3s3x2sjk7e`), **224 open** (14 retained + 210 newly reconciled). 15 previously reconciled rows whose `plans/backlog/` status is now `done` or `dropped` were moved out of active `### <id> — verdict:` headings into the table below.

`node scripts/check-backlog-reconciliation.mjs` re-derives the `proposed` set from `plans/backlog/` on every run, so a newly added `proposed` row starts failing until it is reconciled here.

## Closed or dropped since prior reconciliation (2026-12-08)

These 15 rows carried `### <id> — verdict:` sections from earlier passes, and their files in `plans/backlog/` now record status `done` or `dropped` (`check-backlog-reconciliation.mjs` requires active sections only for `proposed` rows):

| Row ID | Current status | Prior verdict | Notes |
|---|---|---|---|
| `tsk-p7-shadow-binders` (`p-kqoljdbtbf`) | `done` | `open` | Migrated to `p-kqoljdbtbf` and completed |
| `p-51f4eb7e` | `done` | `open` | Closed in `plans/backlog/` |
| `p-782e25aa` | `dropped` | `open` | Dropped in `plans/backlog/` |
| `p-88b4ae1e` | `dropped` | `open` | Dropped in `plans/backlog/` (`bee` codebase) |
| `p-b822cf9f` | `dropped` | `open` | Dropped in `plans/backlog/` |
| `p-bb89e653` | `dropped` | `open` | Dropped in `plans/backlog/` (`bee` codebase) |
| `p-dc785743` | `dropped` | `open` | Dropped in `plans/backlog/` (`bee` codebase) |
| `p-4b7dd2ed` | `done` | `resolved` | Closed in `plans/backlog/` |
| `p-af05e742` | `dropped` | `stale` | Dropped in `plans/backlog/` |
| `p-4c81ca74` | `dropped` | `stale` | Dropped in `plans/backlog/` |
| `p-58f890f3` | `dropped` | `resolved` | Dropped in `plans/backlog/` |
| `p-26c4a4fd` | `done` | `resolved` | Closed in `plans/backlog/` |
| `p-b91d487a` | `done` | `resolved` | Closed in `plans/backlog/` |
| `p-c3a41d07` | `done` | `open` | Closed in `plans/backlog/` |
| `p-c7e90b52` | `done` | `open` | Closed in `plans/backlog/` |

---

### p-09351985 — verdict: partial

Tách core verb-logic thành lib gọi được độc lập CLI.

Half satisfied. Verb-logic **is** callable from Node without spawning the
CLI: this session's own gate-bypass check imported `listWork`
(`src/state/store.mjs:954`) and `canAutoApprove` directly, and the Iron Law
check imports `changedFiles`/`classifyIronLaw` the same way. `bin/fgos.mjs`
imports its logic from `../src/` (`bin/fgos.mjs:66` among many).

Not satisfied: "CLI trở thành client mỏng". `bin/fgos.mjs` is 4439 lines
with verb bodies inline in the switch — `case 'compound'` alone runs from
`bin/fgos.mjs:1319` with its validation and write logic in place, not
delegated to a lib function. No fgOS item claims this refactor.

Remaining: extract the inline verb bodies so the CLI is genuinely a thin
client. Related item `tsk-1ri` touched adjacent ground but does not claim
this CoS.

### p-28dd950c — verdict: open

Multi-focus: 2+ simultaneously active goals.

`fgos goal set` takes exactly one id and stores a singular `view.focus`
(`bin/fgos.mjs:3808`). No multi-focus concept exists in the state layer.

### p-2a39f940 — verdict: partial

Neither fgOS trigger path reaches an MVP2-equivalent outcome.

**(a) resolved.** `fgos return`'s branch-aware path exists:
`bin/fgos.mjs:2406` reads `item.branchHeadAtTake` as "the ONLY signal that
discriminates" and `bin/fgos.mjs:2414` counts commits on the item's own
`fgw/<id>` branch rather than the original checkout's HEAD.
`branchHeadAtTake` is written at claim time for every pick
(`src/runner/claim-port.mjs:139` region) — confirmed live in this session's
own claim, which recorded `branchHeadAtTake: e567cfb`. Items: `tsk-53f`
(claim choke-point), `tsk-k8u`.

**(b) not resolved.** `fgos-runner` still has no root override.
`bin/fgos-runner.mjs:98` calls `resolveRepoRoot(process.cwd())` and
`src/runner/paths.mjs:30` shells out to `git rev-parse --show-toplevel`
with no `--root`/`FGOS_ROOT` flag anywhere. Pointing the headless trigger
at a testbed still requires that testbed to be its own git repo.

Remaining: the (b) half — a cwd-rooted override for the runner.

### p-99592f2a — verdict: open

anti-loop suy ra có-người-can-thiệp từ sự-kiện-mang-vai-người.

The proxy is unchanged and still exactly as described:
`src/runner/anti-loop.mjs:142` tests `event.payload.role === 'human'` AND
`src/runner/anti-loop.mjs:143` tests `answer !== undefined || reason !==
undefined`. No explicit human-intervention flag on the event exists.

The surrounding comment now documents the trigger-set as CLOSED
(`src/runner/anti-loop.mjs:114`), which bounds the decay the row warned
about but does not remove the proxy the row asked to replace.

### STR27 — verdict: open

Orchestrator service tầng fleet.

No registry/heartbeat/lease/capacity service exists. The row's own gate
("chỉ mở khi có nhu cầu fleet thật") has not been triggered.

### STR36 — verdict: open

Metric riêng cho từng fix của vòng evolving.

No per-fix metric exists alongside `src/evolve/`'s entropy trend. The row's
own gate ("chỉ mở khi entropy-trend chứng minh không đủ nhạy") has not been
triggered.

### STR38 — verdict: open

Human-UI listener (web/chat) trên đất Host Adapter.

No HTTP/chat translator exists; there is no daemon or consumer layer under
`src/` at all. Stands on STR37/STR48, themselves unbuilt.

### STR48 — verdict: open

Kênh attention/push như một subsystem có delivery-semantics.

No consumer daemon exists — no at-least-once, dedup, routing, ack or
escalation machinery anywhere under `src/`. Three fgOS items reference it
(`tsk-42i` blocked, `tsk-5dj` todo, `tsk-65i` todo); none has delivered it.

### STR52 — verdict: open

Domain thứ hai THẬT: marketing.

`src/state/workflow-stage-graphs.mjs` registers `coding` as the only domain
ever driven through the loop; no `marketing` registry entry exists. The
row's own blocking scope question (shared store vs separate install) is
still unanswered — no decision record answers it.

### STR62 — verdict: open

Sibling-aware / agent-driven on-demand cross-item context.

No `sibling` concept exists in the data model; the only match under
`src/state/` is prose in a comment (`src/state/graph-harness.mjs:49`).
The row's own gate ("chỉ mở lại nếu baseline parent-only chứng minh không
đủ") has not been triggered.

### STR69b — verdict: open

Vệt event gần nhất + diff giàu hơn khi người quay lại gate.

`MATERIAL_FIELDS` is still exactly `['title', 'status']`
(`src/state/awaiting-context.mjs:15`) — unchanged from what the row
describes. The widening decision the row asks for has not been taken.

### STR70a — verdict: resolved

Checkpoint distillate + record chốt 3-phần lên gate.

All three CoS clauses are satisfied in real code:

- **`awaitingContext` carries the distillate + the 3-part record.**
  `src/state/awaiting-context.mjs:78` projects the agent's checkpoint as of
  the latest `ask` (`askRationale`/`askAlternatives`/`askSource`) and the
  human's final word as of `answer` (`rationale`/`alternatives`/`source`),
  replacing the old one-line `reason`. Written through
  `src/state/store.mjs:591`.
- **`actor` folded into the gate record.** `src/state/replay.mjs:442`
  writes `[gate]: { actor, at, verify }` onto `gates[id]` — the exact
  precondition the row named as missing. Confirmed live: this item's own
  `gates.tsk-3vv.planApprove` carries `actor: "human"`.
- **Distillate non-authoritative, only `answer` authoritative** — recorded
  as such at `src/state/awaiting-context.mjs:81`.

Items: `tsk-19zm` (D2/D4, done), `tsk-ma4` (done), `tsk-63c` (done).

### STR70b — verdict: open

Raw backstop cho cuộc bàn ở gate — chờ Q1.

Deliberately deferred by the row itself, and the blocker still holds: O3's
consumer/daemon layer does not exist under `src/` or `bin/`, and L1 has not
been opened for O2. Nothing has changed the shape of Q1.

### STR71 — verdict: open

Chất lượng câu hỏi gate (ask self-sufficiency).

No mechanism enforces or measures self-sufficient `ask` text. Referenced by
`tsk-539` (todo) and `tsk-65i` (todo); neither has delivered it.

### STR80 — verdict: open

`index.md` mỗi ngăn + `log.md` lịch sử đổi theo ngày.

No `docs/<quadrant>/index.md` exists. The row's own gate ("chỉ đáng làm khi
số tài liệu mỗi ngăn tăng thật") has not been triggered.

### STR81 — verdict: open

Kiểm lệch giữa frontmatter và log cho `enduser-docs-index`.

The authority side exists — `fgos doc-sources` is a real verb
(`bin/fgos.mjs:2180`) — but no drift check compares a document's
frontmatter source-links against it. The repo has analogous checkers for
decisions (`scripts/check-decision-citation-drift.mjs`), none for this.

### p-810b034e — verdict: resolved

No shared input-check layer records WHERE a malformed verb call came from.

Built. `src/cli/invocation-fault-log.mjs:86` exports
`recordInvocationFault({ fgosDir, cwd, verb, faultClass, message, argv })`,
which records the writer identity, the argv and the cwd — the
session/skill/original-command provenance the row asked for — resolved via
`src/cli/invocation-fault-log.mjs:37`'s `resolveWriterIdentity`. Wired into
the single CLI door at `bin/fgos.mjs:66`.

The row also demanded a real `fgos-coding-exploring` pass before construction
rather than deciding architecture in the backlog; that happened —
`docs/history/cli-invocation-fault-provenance/CONTEXT.md:3` names item
`tsk-5z0`, with a `plan.md` alongside it.

### p-73d99989 — verdict: resolved

**[NGHIÊM TRỌNG — rủi ro mất dữ liệu thật]** `reclaimOrphanedCheckout`
force-removes ANY existing checkout without checking for a live session.

Patched in four layers, all inside `reclaimOrphanedCheckout`
(`src/runner/worktree.mjs:201`):

1. **DATA-LOSS GUARD** (`src/runner/worktree.mjs:183`, item `tsk-1os`) — a
   genuine crash-orphan is clean; a dirty checkout is refused.
2. **REPO-ROOT GUARD** (`src/runner/worktree.mjs:212`, item `tsk-k8u` D1) —
   refuses when the orphan resolves to `repoRoot` itself.
3. **LIVE SESSION GUARD** (`src/runner/worktree.mjs:226`, item `tsk-1tm`) —
   refuses when the checkout is the calling session's own live worktree, or
   one the session's cwd is nested inside. This is precisely what the row
   asked for.
4. `isCheckoutDirty` re-checked before the removal
   (`src/runner/worktree.mjs:255`, defined at `:168`).

Beyond the row's ask, `createWorktree`'s reuse path no longer destroys at
all — it *relocates* (`relocateOrphanedCheckout`, `src/runner/worktree.mjs:312`,
called from `createWorktree` at `src/runner/worktree.mjs:461`,
item `tsk-3lx`), so the one call site that caused the original zero-destroy
incident keeps the checkout alive at a new path.

This is the worked example that motivated `tsk-3vv`: a CRITICAL-labelled
row, still `proposed`, whose complaint was answered four times over. Item
`tsk-3yl` also cites it.

### p-cf1280a6 — verdict: open

`Continue anyway?` dialog of a codex council seat in a worktree without project hooks.

Seen once, not reproduced. A failed round that closes its pane now keeps the
last 40 screen lines (`src/runner/dispatch/herdr-round.mjs`, `screenTail`,
commit `0eb9dfe64`), so a recurrence leaves evidence to act on.

## Proposed rows reconciled on 2026-12-08 (p-xwlnza4fsz)

### p-1837c4c7 — verdict: open

A pi-backed run keeps no transcript, so a blocked or failed claim cannot be audited afterwards (`plans/backlog/p-1837c4c7-a-pi-backed-run-keeps-no-transcript-so-a.md`, P3, `execution-core`).

**Why:** Seen on `unit-run-1792618444653-dbc49199` (`pi-herdr`): `stdout.log`/`stderr.log` keep only the last 39 lines and no pi session file survives under the confined HOME, so commands behind a blocked/failed claim are lost. **Done when:** A pane run keeps the full terminal transcript or CLI session log in `runDir` for every transport, proven by a test after pane close. **Status:** No plan or execution claim addresses this yet.

### p-24dxhwq7zr — verdict: open

Councils cost many tokens because they are unstable, not because they think much (`plans/backlog/p-24dxhwq7zr-councils-cost-many-tokens-because-they-are.md`, P1, `workflow`).

**Why:** Architecture-advisory councils fail seats (hooks dialog hang, early exits, reopen refs pointing to failed rounds) and re-read full context on resume. **Done when:** Each council records per-seat attempts/tokens/outcomes, reports cost lost to instability, fixes the top causes at source, and completes without manual resume. **Status:** Per-row notes record that measurement landed in `plans/261118-0936-ops-metrics` (`80d1349a1`, `725522d1e`, `36445e48f`); the instability cost report and source fixes remain open (full verification needs live council metrics beyond this row).

### p-255ethjzzt — verdict: open

Windows build: `fgos-git` calls `libc` and `MetadataExt` dev/ino with no `cfg(unix)` gate (`plans/backlog/p-255ethjzzt-windows-build-fgos-git-calls-libc-and-metadataext-dev-ino-with-no-cfg-unix-gate.md`, P2, `git`).

**Why:** Windows CI (`windows-latest` runs `47245279507` and `47191507438`) fails to compile `fgos-git` (7 Unix-only errors) and `fgos-process` targets `containment_conformance` and `containment_windows` (5 errors each). **Done when:** Those targets build on `windows-latest` in both workflows. **Status:** Found in `261203-1922` debt; related to `p-ffz65fjo6u` and `p-uaodratg6d`; still open.

### p-265qfonr5w — verdict: open

Dropping the host recursion guard (`FGOS_RUST_HOST_RECURSION_GUARD`) for a child that calls `fgos` is hand-written in six places (`plans/backlog/p-265qfonr5w-dropping-the-host-recursion-guard-for-a-child.md`, P3, `unplaced`).

**Why:** Multiple Node and Rust callers separately repeat the variable name and removal rule (`src/event-store/maintenance.mjs:19`, `packages/distribution/rust/src/uninstall.rs:418`, `packages/distribution/rust/src/agent_hooks.rs:2049`, `packages/run-supervisor/rust/src/controller/launch.rs:65`, `apps/fgos/src/wiring/gateway_control.rs:113`, `apps/fgos/src/invocation_doors.rs:105`; older `src/setup/agent-hooks.mjs` and `src/run-supervisor/direct-launch.mjs` retired). **Done when:** One helper per side owns the rule and a `doors` row blocks a copy. **Status:** Still duplicated across Rust/Node; needs owner/OPC cleanup.

### p-2bs36vzzlc — verdict: open

Windows flake in the identity directory test of a dead holder replaced under the lock (`plans/backlog/p-2bs36vzzlc-windows-flake-in-the-identity-directory-test-of.md`, P2, `identity`).

**Why:** `packages/identity/rust/tests/directory.rs:1823` failed on `windows-latest` by picking `read_dir().next()` after a fixed 300 ms sleep. **Done when:** The test picks the entry by name/content without fixed sleep and passes repeatedly on `windows-latest`. **Status:** Row notes state it was fixed in `261202-1059` (phases 2, 3), but the directory test remains unproven on Windows because `windows-latest` focused tests fail at the release build; stays open until Windows CI proves it.

### p-2la4xozwby — verdict: open

Driving measure 6 (defect detection latency) has no source (`plans/backlog/p-2la4xozwby-driving-measure-6-defect-detection-latency-has.md`, P3, `observe`).

**Why:** `m6-detection-latency.query.json` requires `fgos.plan.defect.detected` spans, which no producer emits, so the measure answers `unmeasured`. **Done when:** Review/verify/validation emitters write `fgos.plan.defect.detected` spans and m6 answers rows on a fixture plan. **Status:** Unbuilt; no plan claims it.

### p-2lb5zjj7wq — verdict: open

Other projects use component authority: first model, default layerings, and next language reader (`plans/backlog/p-2lb5zjj7wq-other-projects-use-component-authority-first-model-default-layerings-next-language-reader.md`, P1, `component-authority`).

**Why:** Component authority currently only serves this repo; adopting projects have no bootstrap path, default layerings, or non-Node/Rust reader. **Done when:** Documented first-model bootstrap, overridable default layerings, a real-project-driven next-language reader, and a scratch-project test. **Status:** Depends on `p-glsrogszi7` and needs a shaper discussion for language choice.

### p-2otwq4fuc5 — verdict: open

`agy` shows a transient not-logged-in line at startup that can be misread as a dead login (`plans/backlog/p-2otwq4fuc5-agy-shows-a-transient-not-logged-in-line-at-startup-that-can-be-misread-as-a-dead-login.md`, P2, `supervision`).

**Why:** `agy` prints "not logged in" while running its startup check, which `LOGIN_PHRASES`/`classify_pane` can misclassify as dead-login. **Done when:** A fresh `agy` pane during startup check is not classified dead-login while a truly logged-out `agy` still is, with one proof. **Status:** No plan or fix landed yet.

### p-2rrz76g6lv — verdict: open

One umbrella plan for speed, bottleneck removal and stability (`plans/backlog/p-2rrz76g6lv-one-umbrella-plan-for-speed-bottleneck-removal-and-stability-every-related-backlog-row-discussion-and-plan-gathered-landing-and-release-blockers-first-supervision-p1-owner-2026-12-07.md`, P1, `supervision`).

**Why:** Speed/stability fixes are fragmented across many rows, discussions (`ds-pr6dpmhutx`, `ds-dprl34qtmj`), and plans (`261205-1653-*`, `261207-1357`, `261205-1709`, `261205-2218`) without a single prioritized disposition. **Done when:** One settled discussion and ready plan order every related row, discussion, and plan with blockers first. **Status:** `261207-1719-speed-stability-umbrella` and `261208-1033-full-gate-green-under-load` exist, while full umbrella disposition across all listed candidates remains open.

### p-2wb2lfgky3 — verdict: open

Head start preflight (`plans/backlog/p-2wb2lfgky3-head-start-preflight-supervisor-priority-medium.md`, P2, `session-host`).

**Why:** Every head's start ritual and skill commands need sandbox proof before its first turn, refusing start by name on failure (generalizing window 2's proof; sibling `p-radq263tbx`). **Done when:** Sandbox test per persona (supervisor and lead first) refusing failed starts by name. **Status:** Still proposed; no plan implements it.

### p-32aibvgmma — verdict: open

The Git fetch-mapping fix does not repair missing or stale provenance (`plans/backlog/p-32aibvgmma-the-git-fetch-mapping-fix-does-not-repair.md`, P2, `git`).

**Why:** When mappings exist but provenance is missing or names a different remote URL, the `git-publication-refspecs` fix does nothing (moved from `src/setup/git-checks.mjs` to `apps/fgos/src/wiring/doctor/git.rs`), so Event Store refusals (`packages/event-store/rust/src/refspec.rs:23,38`) cannot point at `fgos doctor --fix`. **Done when:** The fix repairs missing/mismatched provenance with tests per case and refusals point to `fgos doctor --fix`. **Status:** Open; requires checking/updating the Rust doctor fix.

### p-33ekaafjer — verdict: open

`fgos release check` on a branch tip that edits a skill source fails the skill drift guard (`plans/backlog/p-33ekaafjer-fgos-release-check-on-a-branch-tip-that-edits-a-skill-source-fails-the-skill-drift-guard-because-land-regenerate-rebuilds-agents-skills-only-at-land.md`, P2, `session-host`).

**Why:** `land.regenerate` (`npm run build:skills`) rebuilds `.agents/skills` only at land, so pre-land `fgos release check` on a branch editing skill sources fails `test/setup/skill-wrappers.test.mjs`. **Done when:** Either the check runs `land.regenerate` on its check checkout or the lead procedure names the post-land gate as the path. **Status:** Still open (no decision/fix applied yet).

### p-36af7086 — verdict: open

Run a real 3-4 phase plan on an external project through both `herdr-cook-plan` and fgOS dispatch/coordination (`plans/backlog/p-36af7086-research-260929-1203-herdr-cook-plan-vs-fgos.md`, P2, `unplaced`).

**Why:** `research-260929-1203-herdr-cook-plan-vs-fgos-dispatch-coordination.md` proposed comparing real throughput and friction on an external project (per D-ADR0035 mission boundary) rather than static code comparison. **Done when:** Both runs complete on the same external project with concrete friction/throughput notes. **Status:** Not started.

### p-3c9e7a15 — verdict: open

Every third-party dependency gets an upgrade record and acceptance tests in its owning package (`plans/backlog/p-3c9e7a15-every-third-party-dependency-gets-an-upgrade.md`, P3, `packaging-distribution`).

**Why:** Only `packages/yaml-doc` and `packages/config` carry `upgrade-record.md` and bump tests; workspace crates (`tokio`, `serde`, `rustix`, `sha2`, `libc`, etc.) and the gateway lack records. **Done when:** Every workspace and gateway dependency has an upgrade record and bump tests under the `docs/platform/packaging-distribution/spec.md#dependency-upgrade-discipline` convention. **Status:** Still proposed.

### p-3kjg52xfaa — verdict: open

Split `src/util/` to the components that own its files (`plans/backlog/p-3kjg52xfaa-split-src-util-to-the-owning-components.md`, P2, `platform-foundations`).

**Why:** `src/util/` mixes code belonging to multiple components, blocking layering placement (`ds-zfqskcns7j`). **Done when:** Every `src/util/` file moves to an owning component with callers updated and no new shared bucket (L10). **Status:** Open; depends on step A of `ds-zfqskcns7j`.

### p-3rqqbow2zp — verdict: open

A head ticket stays `running` after its runner died, and a head that lost its host scope keeps a live pane with a dead socket (`plans/backlog/p-3rqqbow2zp-a-head-ticket-stays-running-after-its-runner-died-and-a-head-that-lost-its-host-scope-keeps-a-live-pane-with-a-dead-socket-so-its-wake-cannot-close.md`, P1, `runner`).

**Why:** Ticket `c-80027` stayed `running` after runner death, `c-3966-1796621538824` stayed `running` after ENOSPC killed its gate and ticket write, and a head losing host scope leaves a dead request socket so wakes cannot close. **Done when:** Tickets with dead runners/units or ENOSPC ticket-write failures settle terminally, and socket/host-scope-lost wakes close or replace automatically, with proofs. **Status:** Open; no fix landed.

### p-3s3x2sjk7e — verdict: stale

`merge-gate` no-wait test asserts a 5 s wall-clock bound and fails the release check under full-suite load (`plans/backlog/p-3s3x2sjk7e-merge-gate-no-wait-test-asserts-a-5-s-wall-clock-bound-and-fails-the-release-check-under-full-suite-load.md`, P1, `git`).

**Why:** The row cites `test/direct/merge-gate.test.mjs:374` asserting `Date.now() - started < 5000` under load. **Evidence:** The 5000 ms literal is gone — `test/direct/merge-gate.test.mjs:375` now asserts `Date.now() - started < DEFAULT_LOCK_WAIT_MS / 2` (changed in commit `fa5fe80ec3` on 2026-12-07). **Remaining:** `plans/261208-1033-full-gate-green-under-load/plan.md:91` assigns phase 10 to confirm under full-gate load and close the row.

### p-3sy6timboa — verdict: open

Move invocation faults onto the record contract (`plans/backlog/p-3sy6timboa-move-invocation-faults-onto-the-record-contract.md`, P3, `observe`).

**Why:** `.fgos/logs/invocation-faults.jsonl` uses dual writers (Rust `invocation_fault.rs` and Node `invocation-fault-log.mjs`) with a custom shape instead of the v2 Observe record contract. **Done when:** Faults are written as a declared Observe record kind by Rust, Node retires with the last Node verb, and `metrics faults` reads records. **Status:** Open L10 debt from `ops-metrics`.

### p-3u7ntmlhyz — verdict: open

A case of a conductor-driven workflow cannot be checked for freshness (`plans/backlog/p-3u7ntmlhyz-a-case-of-a-conductor-driven-workflow-cannot-be.md`, P3, `workflow`).

**Why:** `readCase` supplies no `currentDigests`, prose `subject` values lack a locator, and locator-validation ownership is unresolved (`plans/261023-1619-collaboration-degree-spec/part-b-evidence-hardening.md` B5). **Done when:** For `domains/coding/workflows/feature.yaml`, `readCase` returns `currentDigests`, changed subjects mark milestones stale, unresolvable locators fail closed with `current-digest-unknown`, and ownership is named. **Status:** Open; depends on `p-3ydqquajy2` and `p-xtwobjzl2i`.

### p-3xlj2ihxxu — verdict: open

Keep a plan's measures after its run directories are pruned (`plans/backlog/p-3xlj2ihxxu-keep-a-plan-s-measures-after-its-run.md`, P3, `observe`).

**Why:** Run/unit/verify metrics are projected live from `.fgos/assignments`, so retention pruning erases finished plans' tokens, attempts, and phase times from `fgos metrics query`. **Done when:** At plan `done`, deterministic summary records are written through the write door ref'd to the plan, proven across directory pruning. **Status:** Linked to `p-tslryr3buq`; still open.

### p-43k6sgxn66 — verdict: open

`fgos authority declare --approved-by` should accept a settled discussion decision id, not only an answered question id (`plans/backlog/p-43k6sgxn66-authority-declare-approved-by-accepts-a-settled-discussion-decision-id-not-only-a-question-id.md`, P2, `component-authority`).

**Why:** `authority declare --kind component` rejects settled discussion D-IDs in `--approved-by`, forcing duplicate owner questions (`q-5sog3pzmqn`). **Done when:** `--approved-by` accepts both answered question IDs and settled discussion D-IDs verified against the decision record, with a lowest-layer test. **Status:** Open; no plan has implemented it.

### p-4qbpdv2cfw — verdict: open

Three cross-platform test gaps left by the S4 gate (`plans/backlog/p-4qbpdv2cfw-three-cross-platform-test-gaps-left-by-the-s4.md`, P3, `packaging-distribution`).

**Why:** `agent_hooks.rs` recorded-case test (Unix-only), `doctor/git.rs` fetch-mapping row test (Linux-only), and `wiring/uninstall.rs` hooks-path macOS case lack Windows/macOS coverage. **Done when:** Each runs or is gated with a named cause on Windows and macOS. **Status:** Open; awaits OPC review and cross-OS test work.

### p-4vd4wcbl5d — verdict: open

`fgos` run from a linked worktree outside the main checkout cannot find its installation (`plans/backlog/p-4vd4wcbl5d-fgos-run-from-a-linked-worktree-outside-the.md`, P2, `packaging-distribution`).

**Why:** `packages/distribution/rust/src/launcher.sh:6` and `launcher-cmd.txt:60` walk up only from `$PWD` for `.fgos/installation`, failing in `forgent-worktrees/<wt>`. **Done when:** The launcher resolves the main checkout's activation via git common dir on Linux, macOS, and Windows, proven by a linked-worktree launcher test. **Status:** Open (note: `plans/261126-0856-launcher-runs-owning-release-in-linked-worktree` touched adjacent territory; verifying whether any part of this launcher defect remains open requires reading `launcher.sh` and `launcher-cmd.txt` against Windows/macOS/Linux).

### p-4vjneux6wv — verdict: open

`distill.mjs add` can write extra frontmatter keys into its own index file from a crafted url (`plans/backlog/p-4vjneux6wv-distill-mjs-add-can-write-extra-frontmatter.md`, P3, `unplaced`).

**Why:** `core/skills/distill/scripts/distill.mjs:245,282-293` interpolates `url` directly and only checks prefix, allowing newlines to inject frontmatter keys. **Done when:** `cmdAdd` refuses newlines and control characters in `url` with a test proving crafted URLs write no file and valid URLs round-trip. **Status:** Open; untouched.

### p-4vrkzdsrop — verdict: open

Split the identity directory store and the identity crate root by role (`plans/backlog/p-4vrkzdsrop-split-the-identity-directory-store-and-the-identity-crate-root-by-role.md`, P3, `identity`).

**Why:** `src/identity/directory-store.mjs` and `packages/identity/rust/src/lib.rs` held layering exceptions after `261127-1247-component-authority-layerings`. **Done when:** Both held exceptions are removed with no violations in `fgos authority check --all`. **Status:** Row notes state the code split ran in `261202-1059`, while the crate-root T2 exception remains for the optional `fgos-git` Cargo edge (`q-o3phawkaug`); requires owner/model judgment to close.

### p-522xoxmaqm — verdict: open

Cut the time a land holds the merge slot: run heavy gates outside the slot, hold it only for fast-forward, skip heavy gates for doc-only lands (`plans/backlog/p-522xoxmaqm-cut-the-time-a-land-holds-the-merge-slot-run-the-heavy-gates-outside-the-slot-take-it-only-for-the-final-fast-forward-skip-heavy-gates-for-doc-only-lands.md`, P1, `supervision`).

**Why:** Holding the merge slot across fetch, prepare, gates, regenerate, and commit blocks small lands and backlog writes (`merge-slot-busy`). **Done when:** Owner and shaper settle the design in a discussion linking `p-yiowsownsw`, `p-vyzy7isj3z`, and speed phase 17 (`261207-1357-branch-land-gates-outside-merge-slot`). **Status:** Needs settled discussion/plan verification.

### p-52fegurlvx — verdict: open

Finished `RemoteFetch` and `RemotePush` journal chains are never compacted, so every git journal scan grows (`plans/backlog/p-52fegurlvx-finished-remotefetch-and-remotepush-journal-chains-are-never-compacted-so-every-git-journal-scan-grows-33-650-retained-chains-fgos-git-status-near-its-60-s-verb-limit.md`, P1, `git`).

**Why:** 23,827 of 33,650 finished chains on fg-server2 were `RemoteFetch`/`RemotePush` not drained by `fgos git compact`, driving `fgos git status` to 36–59 s near the 60 s verb timeout. **Done when:** Finished transfer chains leave the scanned journal through `fgos git compact` or transfer settle (documented in git spec first), proven by a test draining finished chains while keeping interrupted-transfer recovery. **Status:** Open; not yet implemented.

### p-52uy2agwoq — verdict: open

Stabilize and clean the system before any new plan: component-authority first, no new Node unless truly needed, keep the node/rust/wasm router (`plans/backlog/p-52uy2agwoq-stabilize-and-clean-before-new-plans-component-authority-first.md`, P1, `supervision`).

**Why:** Owner standing order of 2026-11-23 prioritizing stability/cleanup and component-authority over feature plans until instability is under control. **Done when:** The supervisor orders stabilization/cleanup plans first, every new plan declares Node additions, and the owner explicitly lifts the hold. **Status:** Standing policy row; stays open until lifted by the owner.

### p-54zqhvv3rd — verdict: open

Component-authority: standardize one agent-harness tier, mapping the nine harness components onto the existing layers and tiers (`plans/backlog/p-54zqhvv3rd-component-authority-standardize-one-agent-harness-tier-mapping-the-nine-harness-components-onto-the-existing-layers-and-tiers.md`, P1, `component-authority`).

**Why:** Determine whether `packages/component-authority/model/layers.yaml` needs a new harness tier or whether existing layers/tiers already house all nine harness components (especially context manager, planning, guardrails). **Done when:** A settled shaper discussion maps all nine or names one new tier/layer, with model/check changes planned if needed. **Status:** Waiting on shaper discussion after Step 1b (`plans/standing-orders.md`).

### p-56oslt7ejt — verdict: open

The lead skill does not say how a lead picks the worker that fits each task (`plans/backlog/p-56oslt7ejt-the-lead-skill-does-not-say-how-a-lead-picks.md`, P2, `unplaced`).

**Why:** `core/skills/fgos-lead/SKILL.md` gives no rule for picking `--provider` and `--capability` per phase (tier, family, task kind), leaving it to guess, and frames the lead as running steps itself. **Done when:** The lead skill specifies per-phase worker selection via existing capacity selection and keeps the lead out of implementing, backed by a test or live run. **Status:** Open; note `plans/261208-1033-full-gate-green-under-load/phase-08-lead-close-step.md` edits `fgos-lead` only for close/land steps, not worker selection.

### p-5d2e1c9a — verdict: open

18 tests fail on a clean main on a machine whose umask is 002 (`plans/backlog/p-5d2e1c9a-18-tests-fail-on-a-clean-main-on-a-machine.md`, P3, `packaging-distribution`).

**Why:** 17 `fgctl-init-download-sources.test.mjs` and `fgctl-upgrade.test.mjs` tests inherit umask 002 (`0775` rejected by Git driver) and `test/runner/dispatch.test.mjs` reads machine config (`pool-unusable`). **Done when:** Fixtures set explicit modes so the suite passes under both umask 002 and 022, and the dispatch test reads no machine config. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-06-fgctl-fixtures.md`; unlanded at `base`.

### p-5iq6tnsjdl — verdict: open

When a running plan's footprint widens onto another active plan's paths, the system orders the two itself (`plans/backlog/p-5iq6tnsjdl-a-running-plan-whose-footprint-widens-onto-another-active-plan-s-paths-is-ordered-by-the-system.md`, P2, `supervision`).

**Why:** `core/skills/_shared/plan-contract.md` only warns on overlap; when a running plan widens onto another plan's hot logic file (distinguishing append-only/generated files from logic files), the widened phase should wait and rebase without asking the owner. **Done when:** Automated wait-and-rebase ordering on widened overlap with one-line logging and a lowest-layer test. **Status:** Open; split out of `ds-mzyircswox`.

### p-5t2dc4k7va — verdict: open

A new component-authority model field cannot land in one step (`plans/backlog/p-5t2dc4k7va-a-new-component-authority-model-field-cannot-land-in-one-step.md`, P2, `component-authority`).

**Why:** Pre-commit and `land.regenerate` run `fgos internal context-engine check` on the activated host, whose parser rejects unknown `components.yaml` fields in the worktree until a release with the new parser is activated (hit by `261201-1206` phase 10). **Done when:** Either a branch adding a model field and editing a rule unit lands in one step without intermediate release activation, or the two-step procedure is documented in the component-authority spec. **Status:** Open.

### p-5tpnkvzorq — verdict: open

Stop the `herdr-transport` crate root from calling the config crate (`plans/backlog/p-5tpnkvzorq-stop-the-herdr-transport-crate-root-from-calling-the-config-crate.md`, P3, `herdr-transport`).

**Why:** `packages/herdr-fgos-common/rust/src/lib.rs` held a stack T2-workspace exception from `261127-1247-component-authority-layerings`. **Done when:** The crate root no longer needs its stack T2-workspace exception and checks show no `herdr-transport` violation. **Status:** Row notes state the code split ran in `261202-1059`, while the crate-root T2 exception remains for the optional `fgos-git` Cargo edge (`q-o3phawkaug`); requires owner/model judgment to close.

### p-5zmej72z2l — verdict: open

A plan-done land flips every source backlog row to done, even rows its closing report keeps open as named debt (`plans/backlog/p-5zmej72z2l-a-plan-done-land-flips-every-source-backlog-row-to-done-even-rows-its-closing-report-keeps-open-as-named-debt-supervision-priority-medium.md`, P2, `supervision`).

**Why:** Plan `261205-1653` commit `31c7af96bd` flipped 9 source rows to `done` despite its closing report keeping them open as debt (`p-sejldapfcy`, `p-wwegrs5c6e`, etc.), forcing manual restoration. **Done when:** Closing a plan marks a source row `done` only when the plan or closing report says so, keeping named debt open, with one proof. **Status:** Open.

### p-68be2ae3 — verdict: open

`fgos doctor --fix` is all-or-nothing and can disturb working configs (`plans/backlog/p-68be2ae3-fgos-doctor-fix-is-all-or-nothing-and-can.md`, P3, `packaging-distribution`).

**Why:** `doctor --fix` runs all fixes at once with no single-fix flag, no `--dry-run`, no backup, and rewrites whole JSON files via `JSON.stringify` (agent-hooks moved from `src/setup/agent-hooks.mjs` to `packages/distribution/rust/src/agent_hooks.rs`). **Done when:** `fgos doctor --fix <check-id>`, `--dry-run`, minimal key-level edits with backups, syntax error line/column reporting, and per-fix time limits are implemented and tested. **Status:** Open.

### p-6ectcp6jyg — verdict: open

The skill assembly render (`src/setup/skill-wrappers.mjs`) moves to Rust, so the door row `skill-generated-stamp` has an owner (`plans/backlog/p-6ectcp6jyg-the-skill-render-moves-to-rust.md`, P1, `packaging-distribution`).

**Why:** Stamp and owned-name rules live in both `packages/distribution/rust/src/skill_stamp.rs` and `src/setup/skill-wrappers.mjs`, tied only by `skill-stamp.v1.json`. **Done when:** The render moves to Rust over `skill_stamp.rs`, the Node twin is deleted, and `skill-generated-stamp` is retired. **Status:** Open; needs a discussion or planner.

### p-6ock5utzfd — verdict: open

A shaper can write its files, land its own discussion branch, answer questions, and talk directly to Miu and the supervisor (`plans/backlog/p-6ock5utzfd-a-shaper-can-write-answer-questions-and-talk-to-miu-and-the-supervisor.md`, P1, `session-host`).

**Why:** Shapers lacked grants/paths to land new discussion branches (`discussion-not-found`, `bad-args` on `--footprint`), submit owner answers typed into shaper panes, and raise/mail without unconfined workarounds. **Done when:** Shapers can land discussion branches, record owner answers for their discussions, mail Miu/supervisor, and prove each in a confined live probe. **Status:** Open; builds on `p-nnaksnxtwu` / `src/session-host/head-grants.mjs`.

### p-6rkfzc5n6i — verdict: open

Rerun the live head-mail suite when every head is idle (`plans/backlog/p-6rkfzc5n6i-rerun-the-live-head-mail-suite-when-every-head-is-idle.md`, P2, `agent-mailbox`).

**Why:** Plan `261125-2313` phase 7 (`036aa75d1`) ran while heads were busy, leaving all four send paths, per-persona wake bounds, half-typed composer gate, remote case, and writable-HOME `npm test` unproven (`plans/261125-2313-head-communication-agent-to-agent/reports/integration.md`). **Done when:** `FGOS_LIVE_HEADS=1 node --test test/live/mailbox-heads.live.mjs` (plus `FGOS_LIVE_HEADS_REMOTE_PEER`) and `npm test` on writable HOME pass with idle heads. **Status:** Open; requires idle heads and remote peer.

### p-6rrwwlke77 — verdict: open

A lead's paths land through the request route is refused `land-outside-footprint` for paths that `supervisor widen` added to its plan on main (`plans/backlog/p-6rrwwlke77-a-lead-s-paths-land-through-the-request-route-is-refused-land-outside-footprint-for-paths-that-supervisor-widen-added-to-its-plan-on-main.md`, P1, `supervision`).

**Why:** Plan `261205-0611` widened phase 6 on main, yet the `--footprint` sent by the request route lacked the widened paths and refused closing lands (plus `plan-not-found` after plan close). **Done when:** Request-route footprints include widened paths from main and closing lands after plan-done are not refused, proven by a test. **Status:** Open.

### p-6tmbvyt2zx — verdict: open

`codex` and `agy` sessions opened by hand get no start context: their `SessionStart` rows only register the session (`plans/backlog/p-6tmbvyt2zx-codex-and-agy-sessions-opened-by-hand-get-no-start-context.md`, P3, `agent-start-context`).

**Why:** Only Claude's `SessionStart` hook in `packages/distribution/contracts/agent-hooks.v1.json` prints composed start context; codex/agy output shapes are unconfirmed. **Done when:** Output shapes are confirmed, both CLIs print composed context with `agentCli` set, and `agent-hooks` tests/vectors cover them. **Status:** Open; deferred from `261122-1946` phase 10.

### p-724nd5ouro — verdict: open

`fgos doctor` eats about 16 GB of RAM and is OOM-killed (exit 137), so `fgctl upgrade` fails at `doctor --json` (`plans/backlog/p-724nd5ouro-fgos-doctor-eats-about-16-gb-of-ram-and-is-oom-killed-exit-137-so-fgctl-upgrade-fails-at-its-last-step-which-calls-doctor-json.md`, P1, `packaging-distribution`).

**Why:** On both rc.13 and newer builds, `fgos doctor --json` consumes ~16 GB and OOM-kills under a 4 GB cap, blocking manual releases. **Done when:** `fgos doctor` and `fgos doctor --json` complete within 4 GB RAM on the owner's machine, naming the offending check and bounding its memory with a test. **Status:** Open.

### p-7eb9e65b — verdict: open

fgOS and AgentKit (`ak`) overwrite each other's registrations (`plans/backlog/p-7eb9e65b-fgos-and-agentkit-ak-overwrite-each-other-s.md`, P3, `packaging-distribution`).

**Why:** Both installers write overlapping rules and hooks into `.claude/settings.json`, `.claude/rules/`, and `AGENTS.md` (causing ~35 KB duplicate rule text and duplicate hooks). **Done when:** A written ownership contract separates fgOS vs kit files/blocks, `fgos doctor` detects duplicates via `instruction-audit.mjs` logic and `--fix` removes only fgOS duplicates, `docs/platform/coexistence/spec.md` is updated, and tests verify idempotence. **Status:** Open; relates to `p-pwk2jfpvqv`.

### p-7lbid77g4g — verdict: open

`fgctl init` cannot activate a fresh clone of a repository that already uses fgOS (`plans/backlog/p-7lbid77g4g-fgctl-init-cannot-activate-a-fresh-clone-of-a.md`, P3, `packaging-distribution`).

**Why:** While `--override-pin` closed `pin-mismatch` (`492d4ee59`), `git-addon-missing` has no recovery path (`packages/distribution/rust/src/verify.rs`) and `test/rust-host/fgctl-init.test.mjs` does not test `clone -> init -> setup`. **Done when:** Fresh clones activate with/without `--from`, `fgos setup` passes without hand-made files, and an owning test covers `clone -> init -> setup`. **Status:** Open.

### p-7pkr6ojufv — verdict: open

Acquire may proceed before a dead holder's declared gate is gone: `predecessor_gate_is_killed_before_the_next_holder_proceeds` round 13 (`plans/backlog/p-7pkr6ojufv-acquire-may-proceed-before-a-dead-holder-s-declared-gate-is-gone-predecessor-gate-is-killed-before-the-next-holder-proceeds-round-13.md`, P1, `holder-lock`).

**Why:** `packages/holder-lock/rust/tests/multiprocess.rs:166` failed under full-gate load with `round 13: acquired while the gate <pid> was still alive`. **Done when:** The kill-then-proceed or dying-process observation cause is proven and fixed so the test passes 20 consecutive runs under parallel load. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-02-holder-lock-under-load.md`; unlanded at `base`.

### p-7pld4d5ka5 — verdict: open

Ping the TEST lane when the per-CLI release check (H13) is confirmed (`plans/backlog/p-7pld4d5ka5-ping-the-test-lane-when-the-per-cli-release.md`, P3, `unplaced`).

**Why:** H13 finished partially (`plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`), and H3 requires notifying the TEST lane once confirmed. **Done when:** TEST lane receives H13's final state in one line and ledger rows H3 and H13 close. **Status:** Open administrative/handoff row.

### p-7ww4jlg745 — verdict: open

A read-only `git inspect` call under host load says which step waited and for how long (`plans/backlog/p-7ww4jlg745-git-inspect-reads-time-out-under-host-load.md`, P2, `git`).

**Why:** Release landings timed out with `git-timeout` (30 s deadline) during `fgos internal source-payload` / `inspect.rs` under load 10–23, leaving partial staging directories. **Done when:** `git-timeout` reports per-step durations, the measured slow step is fixed (not masked by blind retries/deadlines), and failed staging leaves no blocking dir. **Status:** Row notes report `261203-0800` phase 11 (`fa735620e1`) added per-step timings; the load-only timeout cause remains unmeasured and open.

### p-7y75kf54rh — verdict: open

Delete the legacy ledger reader once no ledger entry on disk still needs it (`plans/backlog/p-7y75kf54rh-delete-the-legacy-ledger-reader-once-no-ledger.md`, P2, `workflow`).

**Why:** `src/workflow/legacy-ledger-read.mjs` and `isRerunnable` fallback in `store.mjs` remain for pre-`infrastructure` `unit.complete` entries in historical case ledgers. **Done when:** Every machine's case ledgers have no legacy entries (or cases are closed/pruned), and the reader, fallback, manifest row, and tests are deleted (L10). **Status:** Open; gated on cross-machine ledger scan.

### p-8da4b370 — verdict: open

Command values in a pulled project config run without anyone approving them (`plans/backlog/p-8da4b370-command-values-in-a-pulled-project-config-run.md`, P2, `config`).

**Why:** `worktreeSetup.commands` and `invariantChecks.commands` execute from pulled project configs without machine-level digest approval (confinement lowering and executor commands were handled separately). **Done when:** Changed command values require per-machine digest approval, diffs touching command keys park for review, and tests cover both. **Status:** Open.

### p-99951b9e — verdict: open

YAML Document and Config foundation components (`plans/backlog/p-99951b9e-yaml-document-and-config-foundation-components.md`, P3, `config`).

**Why:** Tracking row for `docs/platform/yaml-document/spec.md` and `docs/platform/config/spec.md`; Node YAML/Config door cutovers and deletions (`src/config/shared-config-file.mjs`, `src/config/global-config.mjs`) landed in 2026-10. **Done when:** Windows load (gate G4) passes and every machine's global config file is converted (`config-format-legacy-json`). **Status:** Open for the remaining Windows gate G4 and machine conversions; requires checking machine states outside this repo.

### p-a4763bywbo — verdict: open

Doc edits for the DOC lane have no receiver (`plans/backlog/p-a4763bywbo-doc-edits-for-the-doc-lane-have-no-receiver.md`, P2, `unplaced`).

**Why:** Edits to `process/spec.md`, `component-boundary.md`, `holder-lock/spec.md`, `reading-map.md`, and three other docs (`plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`, H12) stalled when `forgentx-5f` stopped running. **Done when:** The supervisor assigns a lane and each listed edit is landed or dropped with H12 closed. **Status:** Open.

### p-a6uqmeqbvs — verdict: open

A shaper cannot record an owner question, and cannot ask Miu to record it (`plans/backlog/p-a6uqmeqbvs-shaper-cannot-record-or-hand-off-an-owner-question.md`, P1, `questions`).

**Why:** Shapers lacked a working path to record owner questions or delegate them to Miu, silently stalling discussions (related to `261130-0840` write doors for confined heads). **Done when:** Shapers record questions directly (or via Miu), failures raise visible incidents, and a confined-shaper test proves the path. **Status:** Open; requires verifying whether `261130-0840` closed all shaper failure modes or left gaps.

### p-ancvomg2vt — verdict: open

A unit run settles `pass` and commits a `.mjs` file that does not parse (`plans/backlog/p-ancvomg2vt-a-unit-run-settles-pass-and-commits-a-mjs-file-that-does-not-parse.md`, P2, `unplaced`).

**Why:** Unit `c-157260-1796516893846` committed `7d84ddadf3` with a `SyntaxError` in `src/session-host/head-start.mjs`; commit `d7e52470b7` fixed that one typo, not the settle gate. **Done when:** A writer unit cannot settle `pass` when committed `.mjs`/`.js` files fail `node --check`. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-07-unit-pass-syntax.md`; unlanded at `base`.

### p-at4duwbwe3 — verdict: open

Measure and bound the tree hashing `readCaseProjection` does for delivery milestones (`plans/backlog/p-at4duwbwe3-measure-and-bound-the-tree-hashing-readcaseprojection-does-for-delivery-milestones.md`, P3, `workflow`).

**Why:** Since `261204-0149` phase 2, `deliverySubjectDigests` in `src/workflow/case-projection.mjs` hashes the full write tree on every projection read. **Done when:** Hashing cost is measured on a large tree and kept bounded or moved off hot reads with unchanged staleness semantics. **Status:** Open.

### p-auqwzzpp4x — verdict: open

The legacy `.fgos/gate-bypass.json` is still read when effective `gateBypass.level` comes from the standard alone (`plans/backlog/p-auqwzzpp4x-the-legacy-fgos-gate-bypass-json-is-still-read.md`, P2, `config`).

**Why:** `src/state/gate-bypass.mjs` and the Rust work-state reader retain a fallback for `.fgos/gate-bypass.json`. **Done when:** All repositories are migrated to config, both fallbacks are deleted, and a test proves config alone decides. **Status:** Open; gated on migrating legacy repos.

### p-auypprszfz — verdict: open

A head that hits its account quota rotates onto another account of one pool shared by heads and workers (`plans/backlog/p-auypprszfz-a-head-that-hits-its-account-quota-rotates-onto-another-account.md`, P1, `session-host`).

**Why:** Heads do not rotate off a quota stop onto another account in a shared pool (waiting on `p-kghvlvmj6s` and `p-hzzcgzhrv6`). **Done when:** Heads quarantine quota-stopped accounts and rotate like workers, sharing one Claude pool with workers, proven by a fixture. **Status:** Open.

### p-b74au44z64 — verdict: open

A manual `fgctl upgrade --from` rewrites the tracked pin `.fgos/distribution.json` to an unpublished local digest (`plans/backlog/p-b74au44z64-a-manual-fgctl-upgrade-from-rewrites-the-tracked-pin-fgos-distribution-json-to-an-unpublished-local-digest-leaving-main-s-checkout-dirty-after-every-manual-release.md`, P2, `packaging-distribution`).

**Why:** Dirtying tracked `.fgos/distribution.json` blocks lands on main (`writes-to-main`); `dd43f091f2` fixed only plain `fgctl upgrade --from <path>`. **Done when:** All three paths (`fgctl upgrade --from`, `fgctl repair` at `packages/distribution/rust/src/init.rs:2185-2196`, and `file://` fetch at `packages/distribution/rust/src/fetch.rs:227-245`) leave `.fgos/distribution.json` clean. **Status:** Open for the remaining `repair` and `file://` paths.

### p-bazzipipk5 — verdict: open

The committed `.claude/agents/*.md` are stale against `scripts/project-agents.mjs` (`plans/backlog/p-bazzipipk5-the-committed-claude-agents-md-are-stale.md`, P2, `unplaced`).

**Why:** Four files were regenerated on 2026-11-17 as a stopgap, while the generator's `model` field decision and an automated drift check remain open (`p-slv7twfhtz` blocks running the script directly when unstamped files exist). **Done when:** Generator `model` field is decided and a drift check fails on mismatch. **Status:** Open.

### p-bck5j3zmu5 — verdict: open

`plan-contract-check` computes an optional phase wave from dependencies (`plans/backlog/p-bck5j3zmu5-plan-contract-check-computes-an-optional-phase-wave-from-dependencies.md`, P3, `unplaced`).

**Why:** `scripts/plan-contract-check.mjs` currently requires manual integer `wave` columns; an unlanded commit `66c320a1d` sits on local branch `orchestration-skeleton/p12`. **Done when:** Empty `wave` computes from dependencies, dependency cycles fail by name, `plan-contract.md` documents it, and tests pass (rebased onto main). **Status:** Open (unlanded branch).

### p-bjmoxexuwi — verdict: open

TEMPORARY (owner 2026-11-17): three kinds of provider taste are dropped in capability step 2 with no home (`plans/backlog/p-bjmoxexuwi-temporary-owner-2026-11-17-three-kinds-of.md`, P2, `runner`).

**Why:** S5 Q2=a dropped per-capability `prefer`, architecture `critique|synthesize` producer overrides, and domain-specific red-team orders (`tierFallback` and global `runner.roles` used instead). **Done when:** An owner-reviewed plan decides whether per-job/seat/domain taste gets one canonical home, measured against council/review outcomes. **Status:** Open policy/design debt.

### p-bjxsvxtrhk — verdict: open

Event store: rewrite or retire spec §23.2 items 6 and 7 now that migrate and the rollback export are gone (`plans/backlog/p-bjxsvxtrhk-event-store-rewrite-or-retire-spec-23-2-items-6-and-7-now-that-migrate-and-the-rollback-export-are-gone.md`, P3, `event-store`).

**Why:** Commit `b6927cce91` removed legacy import and rollback export, leaving `docs/platform/event-store/spec.md` §23.2 items 6–7 unrunnable blockers. **Done when:** Spec §23.2 defines replacement proofs or retires items 6–7 with a decision entry (may require owner sign-off under D-ADR0055). **Status:** Open.

### p-bmrmckasdn — verdict: open

Rename the supervision event queue to 'attention queue' and its events to 'attention items'; keep Event Store (`plans/backlog/p-bmrmckasdn-rename-the-supervision-event-queue-to-attention-queue.md`, P2, `supervision`).

**Why:** Owner decided on 2026-11-27 (`ds-64l3h22msc-gateway-cluster`) to eliminate confusion between Event Store and the supervision event queue. **Done when:** Specs, skills, CLI help, and output use "attention queue" / "attention items" with no stale term in maintained docs. **Status:** Open.

### p-bssnrehp7e — verdict: open

`ak update` for `claude-code` re-adds every AgentKit hook as a second registration in `.claude/settings.json` (`plans/backlog/p-bssnrehp7e-ak-update-for-claude-code-re-adds-every.md`, P2, `packaging-distribution`).

**Why:** `ak` 3.0.0 does not recognize the `P=…; [ -f "$P" ] || exit 0; exec node "$P"` wrapper (`036884908`) and duplicates 18 hooks. **Done when:** After `ak update --target claude-code --yes`, each `.claude/hooks/*.cjs` is registered once and missing-hook worktrees still succeed. **Status:** Open.

### p-bv4xcs2xdl — verdict: open

The `executor-skills-installed` message still says a worktree gets skills "only from worktreeSetup provisioning" (`plans/backlog/p-bv4xcs2xdl-the-executor-skills-installed-message-still.md`, P2, `packaging-distribution`).

**Why:** Worktree skill provisioning is now built into `provisionWorktree` (`provisionSkillRoots`), not `worktreeSetup`, while `executor-skills-installed` (moved from `src/setup/model-pool-checks.mjs` to `apps/fgos/src/wiring/doctor/execution.rs` / `packages/execution/rust/src/checks.rs`) kept stale wording. **Done when:** Message strings reflect worktree provisioning and tests assert the updated wording. **Status:** Open; needs checking the Rust check implementation in `packages/execution/rust/src/checks.rs`.

### p-c6au2dlxpt — verdict: open

Split `runner` by role when it is worth it (`plans/backlog/p-c6au2dlxpt-split-runner-by-role-when-worth-it.md`, P3, `runner`).

**Why:** `runner` mixes three orchestration-ring roles (`loop.mjs`, `operation-choice.mjs`, `work-dispatch.mjs`) via path exceptions (`ds-zfqskcns7j`). **Done when:** Path exceptions and cross-role imports are measured and either split into role components or kept with a recorded decision. **Status:** Open; measurement-gated.

### p-djznnfrbbe — verdict: open

A milestone can be accepted by an evaluator kind its guard does not name (`plans/backlog/p-djznnfrbbe-a-milestone-can-be-accepted-by-an-evaluator.md`, P3, `workflow`).

**Why:** Evaluator-kind rules must be enforced across `settle`, `step.complete`, and `gate.answer`, versioned per workflow snapshot, after auditing receiptless `step.complete` playbooks (`plans/261023-1619-collaboration-degree-spec/part-b-evidence-hardening.md` B1). **Done when:** Audit is recorded, non-matching evaluators and findings fail on guarded milestones under new snapshots, and older-snapshot replay preserves behavior. **Status:** Open; paired with `p-3ydqquajy2`.

### p-dtvtgigpcf — verdict: open

Live checks after `confinement-to-rust` lands (`plans/backlog/p-dtvtgigpcf-live-checks-after-confinement-to-rust-lands-heads-cargo-dirs-mailbox-friction-and-the-two-peer-spike-on-an-activated-release-that-contains-the-branch-supervision-p1-owner-2026-12-07.md`, P1, `supervision`).

**Why:** `261124-1853-confinement-to-rust` claims (`head-grant-probe.live.mjs`, writable per-head cargo dirs, confined friction/mailbox/questions verbs, two-peer spike) require verification on an activated release carrying the branch. **Done when:** All live checks pass on the activated release and results are written to the plan's reports. **Status:** Open; tracks post-release live verification alongside `p-mle4cta4rt`.

### p-du3gbevrs5 — verdict: open

The watcher's oldest-unhandled-event fallback wakes the supervisor even for kinds whose action is `none` (`plans/backlog/p-du3gbevrs5-the-watcher-s-unhandled-event-fallback-wakes-the-supervisor-for-kinds-whose-action-is-none.md`, P1, `supervision`).

**Why:** `packages/supervision/rust/src/watcher.rs:352-358` wakes the supervisor on the oldest unhandled event without checking `watcher.actions`, causing false `session-idle` wakes (~146/day). **Done when:** Fallback skips non-wake actions, covered by a watcher crate test and a 24 h measurement paired with `p-4uqiyjwrtd`. **Status:** Open.

### p-e2leza4slj — verdict: open

A live coding plan run writes m4/m5 records (`plans/backlog/p-e2leza4slj-a-live-coding-plan-run-writes-m4-m5-records-coding-domain-priority-p3-source-tier-7-domain-closing-named-debt-on-a-debt-ok-criterion.md`, P3, `coding-domain`).

**Why:** Coding domain declares `fgos.plan.scope.checked` and `fgos.plan.defect.found` (`94000bec41`), but no live plan has run on an activated release carrying them. **Done when:** `fgos metrics query --def domains/coding/observe/definitions` returns m4 and m5 rows from a real named plan run. **Status:** Open debt from `261204-0552-tier-7-domain`.

### p-ed6pdv7kgn — verdict: open

Write-once self record for the hot mutex (`plans/backlog/p-ed6pdv7kgn-write-once-self-record-for-the-hot-mutex-work.md`, P3, `work-state`).

**Why:** Work-layer idea (`plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`, H22) deferred while the Work layer is on hold. **Done when:** Considered when the Work layer resumes (T7 council). **Status:** Open; deferred.

### p-eiwz6yypdg — verdict: open

Some legacy calls still spawn the host or Git many times (`plans/backlog/p-eiwz6yypdg-some-legacy-calls-still-spawn-the-host-or-git.md`, P2, `host-surface`).

**Why:** Seat-binding doctor rows spawned the host 98/84 times, `fgos lock-status` took 349 ms, `getMainFgosDir` started 5 git processes, and `fgos doctor` ran ~15 s vs a 12 s target. **Done when:** Each call drops to one spawn per fact with before/after measurements and `fgos doctor` meets 12 s or owner sign-off. **Status:** Open; requires fresh measurement on current Rust doctor paths.

### p-em5ihsb2mq — verdict: open

`land --paths` commits untracked files under a named plan directory beyond the exact paths it was given (`plans/backlog/p-em5ihsb2mq-land-paths-commits-untracked-files-under-a-named-plan-directory-beyond-the-exact-paths-it-was-given.md`, P2, `git`).

**Why:** On 2026-12-08 `land --paths` with three named files committed untracked sibling reports (`068a7c1b80`) under `plans/261124-1853-confinement-to-rust/`. **Done when:** `land --paths` commits only exact argv paths (or an explicitly named directory) and a test proves untracked siblings stay untracked. **Status:** Open (filed 2026-12-08; relates to `p-xeq6vfva6j`).

### p-eoxnl7prii — verdict: open

Split infra work out of the `merge`, `state`, and `events` verbs so `host-surface` files rank honestly (`plans/backlog/p-eoxnl7prii-split-infra-work-out-of-the-merge-state-and-events-verbs-so-host-surface-files-rank-honestly.md`, P3, `host-surface`).

**Why:** `src/cli/verb-exit.mjs`, `src/verbs/events/context.mjs`, `src/verbs/merge/*.mjs`, and `src/verbs/state/*.mjs` mix logic and infra, keeping held hexagon exceptions (`plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md`). **Done when:** Those files carry honest hexagon values without held exceptions or violations. **Status:** Open.

### p-f367pplkhu — verdict: open

`fgos-cook` and `fgos workflow propose` never run the plan-contract check when fgOS takes over a foreign plan (`plans/backlog/p-f367pplkhu-fgos-cook-and-fgos-workflow-propose-never-run.md`, P2, `workflow`).

**Why:** `scripts/plan-contract-check.mjs` is not invoked during `propose`, so foreign plans fail with opaque errors instead of naming the broken contract rule. **Done when:** Takeover runs the single plan-contract check before slicing and a test proves `propose` reports contract violations clearly. **Status:** Open.

### p-f5cdjbk5lq — verdict: open

The door check does not scan `plugins/`, so plugin scripts are never held to a door row (`plans/backlog/p-f5cdjbk5lq-the-door-check-does-not-scan-plugins-so-plugin-scripts-are-never-held-to-a-door-row.md`, P3, `component-authority`).

**Why:** `test/architecture.test.mjs` omits `plugins/`, leaving `plugins/fgOS/skills/terminal/rename.sh:79` reading `FGOS_SESSION_ID` directly despite `writer-and-session-id-environment`. **Done when:** `plugins/` is checked (or enforced equivalently), `rename.sh` calls `fgos identity`, and all door checks pass. **Status:** Open debt from `261202-0538`.

### p-ffz65fjo6u — verdict: open

Windows runtime support (`plans/backlog/p-ffz65fjo6u-windows-runtime-support-windows-priority-high.md`, P1, `config`).

**Why:** Windows installs and activates, but `fgos doctor --json` reports ~50 failures across Config (`config-platform-unsupported`), Event Store/Work (`event-store-unsupported-platform`), confinement (`bwrap`), identity (`ssh-keygen` parsing), plus skipped Node/Rust tests. **Done when:** Config reads/writes on Windows, each failing doctor group passes or is marked N/A by the owner, and `fgos doctor` is ok. **Status:** Open; awaits owner platform-scope decisions and Windows fixes.

### p-fimvrao5qk — verdict: open

A confined session is recognised only by an environment marker (`FGOS_CONFINED`) the worker can remove (`plans/backlog/p-fimvrao5qk-a-confined-session-is-recognised-only-by-an.md`, P3, `identity`).

**Why:** Row notes report `261202-1059` phase 7 (`cc37ae81bb`) moved Rust and the Node facade to an OS-level confinement check, while `src/session-host/head-request.mjs:36` and `bin/fgos.mjs:3284` still read `FGOS_CONFINED` directly. **Done when:** One door replaces all marker reads and a real bwrap worker test proves unsetting `FGOS_CONFINED` stays classed confined. **Status:** Open for the remaining direct env reads.

### p-ftn2uvbz6i — verdict: open

The `scout-block` hook refuses any Bash command that contains the word `"target"` (`plans/backlog/p-ftn2uvbz6i-the-scout-block-hook-refuses-any-bash-command.md`, P3, `unplaced`).

**Why:** `.claude/settings.json` wires AgentKit's `scout-block.cjs`, blocking `CARGO_TARGET_DIR=` prefixes and `rg` patterns containing `target`. **Done when:** The hook blocks only reads into build output directories, letting `CARGO_TARGET_DIR=... cargo test` and `rg` commands pass. **Status:** Open (outside-tool hook behavior).

### p-fzuhplcgan — verdict: open

Split the config facade and the config crate root so `config` ranks without exceptions (`plans/backlog/p-fzuhplcgan-split-the-config-facade-and-the-config-crate-root-so-config-ranks-without-exceptions.md`, P3, `config`).

**Why:** `src/config/facade.mjs` and `packages/config/rust/src/lib.rs` held layering exceptions after `261127-1247-component-authority-layerings`. **Done when:** Both held exceptions are removed and reports show no violations in `config` paths. **Status:** Row notes state the code split ran in `261202-1059`, while the crate-root T2 exception remains for the optional `fgos-git` Cargo edge (`q-o3phawkaug`); requires owner/model judgment to close.

### p-g3btj3bpqc — verdict: open

`fgctl init` or `repair` in a scratch clone or fixture installs live per-project watcher and mailbox timers (`plans/backlog/p-g3btj3bpqc-fgctl-init-in-a-scratch-clone-installs-live-watcher-timers.md`, P1, `packaging-distribution`).

**Why:** Running `doctor --fix` in scratch clones/fixtures armed real systemd user timers (e.g., `/home/vantt/projects/doors-audit-fixture`), waking supervisor heads needlessly. **Done when:** Scratch/canary/fixture projects do not arm live timers unless asked, cleanup disarms timers, and `fgos doctor` flags armed timers for missing/scratch paths. **Status:** Open; relates to `p-mkhfs6wwbx`.

### p-g7yn3j7q4x — verdict: open

WORK and COOK: three leftovers of the skill and domain audit sit in their files (`plans/backlog/p-g7yn3j7q4x-work-and-cook-three-leftovers-of-the-skill-and.md`, P2, `domain-registry-loader`).

**Why:** (1) `workerContract`/`workerContractFor` in `src/state/domain-registry.mjs` has only a test caller; (2) `src/runner/work-compat.mjs:159-160` can form `.claude/skills/null/SKILL.md`; (3) cook skill id rename in runner config awaits callers/owner choice. **Done when:** Each owner decides/guards/renames the three items. **Status:** Open.

### p-gd3rm7rbvw — verdict: open

Runner items: fanout cannot run outside the checkout, step/discover/plan Unit templates move into composer units, and `fgos-runner` use is measured (`plans/backlog/p-gd3rm7rbvw-runner-items-fanout-outside-the-checkout-unit-templates-and-use-measure.md`, P1, `runner`).

**Why:** `fgos-fanout` runs `node src/runner/fanout-batch.mjs` (unavailable outside fgOS checkout), `buildPrompt` templates duplicate composer units, and `fgos-runner` usage is unmeasured (`ds-2d55ty37zz`). **Done when:** Fanout runs via `fgos workflow start --units`, templates move to composer units, and `fgos-runner` usage is measured for a retirement decision. **Status:** Open.

### p-gd4clo7tkn — verdict: open

Run the phase 7 and 11 global config cleanups on `fg-server` and `design-lap` (`plans/backlog/p-gd4clo7tkn-run-global-cleanups-on-other-machines.md`, P2, `unplaced`).

**Why:** Plan `261117-0833` ran the global config cleanup only on the originating machine (`plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md`). **Done when:** Both cleanups run on `fg-server` and `design-lap`. **Status:** Open; requires machine-local execution on those hosts.

### p-gjurdvd6a7 — verdict: open

Measure two release gates meeting on the new host and the warm `npm test` time after the gate-lane release is activated (`plans/backlog/p-gjurdvd6a7-measure-two-release-gates-meeting-on-the-new-host-and-the-warm-npm-test-time-after-the-gate-lane-release-is-activated.md`, P2, `unplaced`).

**Why:** Criterion 7 (`debt-ok`) of `261201-1157` was deferred because the active release predated `67539ec413` (gate lane, shared Cargo target, reaper). **Done when:** Two concurrent gates are observed (wait or `gate-lane-busy`, shared land target, no leftover checkout) and warm `npm test` time is recorded beside 1435 s. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-10-integrate-and-close.md`.

### p-gu5u2zrj35 — verdict: open

`pi` and `omp` heads have no version source, so `session type` refuses them as `unknown` (`plans/backlog/p-gu5u2zrj35-pi-and-omp-heads-have-no-version-source.md`, P2, `agent-mailbox`).

**Why:** Plan `261203-1159` landed `1fddd99e7e` (version source and typed nudges for `pi` and `omp`), while live-head verification was deferred because no live `pi`/`omp` head existed on the machine. **Done when:** A live `pi` or `omp` head is typed to or woken via `fgos mailbox --wake`. **Status:** Open pending live proof on a running `pi`/`omp` head.

### p-gyn72duyeg — verdict: open

When to split a subcomponent and when to use a path exception (`plans/backlog/p-gyn72duyeg-when-to-split-a-subcomponent-and-when-to-use-a-path-exception.md`, P2, `component-authority`).

**Why:** Without an explicit rule, similar splits vs path exceptions are modeled inconsistently. **Done when:** `docs/platform/component-authority/spec.md` defines the rule, `fgos authority declare` enforces it, and existing rows comply or carry named exceptions. **Status:** Open.

### p-h4iivn52op — verdict: open

A `pi` seat that gets HTTP 402 exits 0 with no report, and requests excessive `max_tokens` (`plans/backlog/p-h4iivn52op-a-pi-seat-that-gets-http-402-ends-the-fallback-walk.md`, P1, `run-result`).

**Why:** Plan `261201-1536-provider-stop-moves-the-walk-on` fixed the 402 fallback-walk stop; the remaining defect is `pi` requesting full-context `max_tokens` instead of bounding output tokens. **Done when:** `pi`'s `max_tokens` is bounded by output budget via launch flag or documented per-account `models.json` setting. **Status:** Open for the `max_tokens` bound remainder.

### p-hbpacxb3mw — verdict: open

Mess found around agent start and ambient context, outside the start-door scope (`plans/backlog/p-hbpacxb3mw-mess-found-around-agent-start-and-ambient-context.md`, P2, `unplaced`).

**Why:** Scan `ds-2d55ty37zz` row P9 listed 9 items (Codex 32 KiB truncation of `AGENTS.md`, stray `mdview:START`, `statusLine` path, unprojected `core/agents`, missing workflow personas, unreachable Node dispatch mirror, unused `core/prompt-templates/*`, unit `skills`, rotation handoff duplication). **Done when:** Each point is checked and fixed, retired, or split with evidence. **Status:** Open; requires auditing each of the 9 items against current main.

### p-hegep72cd2 — verdict: open

`fgos session type` answers `unknown` `nothing was typed` on every Claude head pane again (`plans/backlog/p-hegep72cd2-fgos-session-type-answers-unknown-nothing-was-typed-on-every-claude-head-pane-again-regression-of-p-ljatpf2sfr.md`, P1, `session-host`).

**Why:** On Claude CLI 2.1.337 (`claude-b7ye`, `claude-l55q`), `session type` failed with `unknown` `nothing was typed` and `mailbox --wake` reported `version-not-tested` (regression of `p-ljatpf2sfr`). **Done when:** `session type` submits on the installed Claude CLI version, unsupported versions return a named refusal instead of `unknown`, and owning proofs cover it. **Status:** Open.

### p-hmgeirtvfb — verdict: open

A `codex` seat hangs when its pane shows a `"codex update available"` banner, and nothing stops the one run (`plans/backlog/p-hmgeirtvfb-a-codex-seat-hangs-when-its-pane-shows-a-codex.md`, P1, `agent-protocol`).

**Why:** Update banner blocked prompt delivery, 600 s step timeout did not fire, and no verb stops a single run (`plans/261117-1435-solo-driving-trial/reports/measures-template.md`). **Done when:** Codex profile dismisses or fails `needs-setup` on the banner, step timeout enforces regardless of delivery, a stop verb settles a single run, and a live probe passes with the banner present. **Status:** Open.

### p-hp7nru5cwz — verdict: open

Committed `.fgos/config.yaml` lags `core/config-standard`, so regeneration dirties main and blocks lands (`plans/backlog/p-hp7nru5cwz-committed-fgos-config-yaml-lags-core-config-standard-so-a-regeneration-dirties-the-main-checkout-and-blocks-lands.md`, P2, `config`).

**Why:** `fgctl upgrade` / regeneration re-renders `@fgos:doc` lines in `.fgos/config.yaml`, dirtying main and blocking lands with `main-checkout-dirty-overlap`. **Done when:** Committed `.fgos/config.yaml` matches `core/config-standard` and a test/gate refuses `core/config-standard` edits without regenerating `.fgos/config.yaml`. **Status:** Open.

### p-hzs2roh4y3 — verdict: open

`plan-contract-check.mjs` cannot see an acked owner question (`plans/backlog/p-hzs2roh4y3-the-plan-contract-check-cannot-see-an-acked-owner-question-so-a-plan-citing-it-under-beyond-the-rule-cannot-go-ready-plan-contract-p2.md`, P2, `unplaced`).

**Why:** `QUESTIONS.read` in `scripts/plan-contract-check.mjs` passes invalid `--acked` to `fgos questions list` and swallows errors, rejecting plans citing acked questions. **Done when:** It queries via a supported flag (or `--all`), surfaces errors instead of swallowing them, and `test/scripts/plan-contract-check.test.mjs` proves acked questions count as answered. **Status:** Open.

### p-i33nf2avje — verdict: open

Restore the gateway, split it into components, and join gateways across machines into one coordination cluster (`plans/backlog/p-i33nf2avje-gateway-cluster-fast-coordination-across-machines.md`, P1, `fgos-gateway`).

**Why:** Gateway is down and cross-machine coordination (mailbox, events, plan/task admission) is slow and overlapping. **Done when:** `plans/discussions/ds-64l3h22msc-gateway-cluster/DISCUSSION.md` settles and its plan completes. **Status:** Open.

### p-i3wtdpfeyk — verdict: open

A confined `fgos session stop` drops `--wake-at`, `--plan`, and `--phase` when forwarding to the host (`plans/backlog/p-i3wtdpfeyk-confined-session-stop-drops-wake-at-plan-and-phase.md`, P2, `session-host`).

**Why:** `apps/fgos/src/routing.rs:781` forwards confined `session stop` without `--wake-at`, `--plan`, and `--phase`, dropping Keeper sleep bindings. **Done when:** Confined `session stop` forwards every unconfined flag with a wiring proof. **Status:** Open.

### p-ibsx7yqgzw — verdict: open

RUL ids collide across specs (`RUL1`, `RUL2`, `RUL3`, `RUL10`, `RUL24`, `RUL101` carry different meanings) (`plans/backlog/p-ibsx7yqgzw-rul-ids-collide-across-specs-rul1-several.md`, P2, `unplaced`).

**Why:** Component-authority scan (`ds-zfqskcns7j` §3 row 4c) found colliding RUL IDs outside the component model (`plans/backlog/p-ibsx7yqgzw-rul-ids-collide-across-specs-rul1-several.md` has placeholder `M` in `# Done when`). **Done when:** Colliding IDs are inventoried, disambiguated/renamed, and all references moved in one change (L10). **Status:** Open; relates to `p-esa3lau6kd` and needs cleanup/renaming work.

### p-inh62ci72t — verdict: open

Root disk fills to 100% with dead land candidates, release-check checkouts, test leaks, and delivered worktrees (`plans/backlog/p-inh62ci72t-the-root-disk-fills-to-100-with-dead-land-candidates-release-check-checkouts-test-leaks-and-delivered-worktrees-and-nothing-refuses-or-sweeps-host-priority-high.md`, P1, `host-runtime`).

**Why:** Root hit 100% twice (12-07/08), killing lands and gates due to 19 GB dead candidates, stale release checkouts, 8 GB `/tmp/mbx-confined-*` leaks, 139 GB delivered worktrees, and 11 GB staged releases. **Done when:** Land/gate refuse below a free-space floor, a periodic sweep cleans candidates/checkouts/leaks, and delivered worktrees are removed at plan close. **Status:** Open (separate planner `head:planner-p-inh62ci72t`; explicit non-goal of `261208-1033-full-gate-green-under-load`).

### p-irt4weqipe — verdict: open

Mailbox is re-tested without the Node agent hook table (`src/setup/agent-hooks.mjs`) and fixed if unstable (`plans/backlog/p-irt4weqipe-mailbox-lane-re-measurement-has-no-owner.md`, P2, `agent-mailbox`).

**Why:** Frozen mailbox experiments (`test/scripts/mailbox-behaviour-v7*.test.mjs`) hashed `src/setup/agent-hooks.mjs`, which is now deleted in favor of `packages/distribution/rust/src/agent_hooks.rs`. **Done when:** Mailbox behavior experiments re-run and re-record against the Rust hook table, opening a fix if unstable. **Status:** Open.

### p-ivmvh7y2hf — verdict: open

Plans split the switch to a new path from deleting the old one, and a deletion estimate counts retired tests (`plans/backlog/p-ivmvh7y2hf-plans-split-the-switch-to-a-new-path-from-deleting-the-old-one.md`, P2, `unplaced`).

**Why:** Plan `261118-1341-s6a-execution-tier-rust` phase 21 underestimated deletion cost by missing ~170 test files importing deleted modules (`p-24xw2cwdvo`). **Done when:** `core/skills/fgos-coding-planning` and `plan-contract.md` enforce separate switch/deletion phases and test-retirement counting, skills are rebuilt, and a check catches combined phases. **Status:** Open.

### p-ixrbglli5o — verdict: open

A core write door adds evidence to the unit that already carries a claim; the retrospective writer is its first caller (`plans/backlog/p-ixrbglli5o-the-retrospective-writer-opens-a-new-topic-for.md`, P2, `write-door`).

**Why:** `fgos-coding-knowledge` opened 479 topics for 479 docs; owner decided (`docs/platform/documentation/spec.md` §4 step 2) to build a general core write door using `fgos doc locate`, filing admission requests instead of new files. **Done when:** Core write door, `fgos-coding-knowledge` cutover, cleanup-gate support for material-only items, always-loaded pointer, and before/after topic counts land (`plans/261127-1003-h2-step2-core-write-door/plan.md`). **Status:** Open; tracks `261127-1003` completion/measurement.

### p-j3hk6ybfvs — verdict: open

`fgos-run-supervisor` does not compile on macOS: `Command::pre_exec` used without the unix `CommandExt` import (`plans/backlog/p-j3hk6ybfvs-fgos-run-supervisor-does-not-compile-on-macos-command-pre-exec-used-without-the-unix-commandext-import.md`, P2, `run-supervisor`).

**Why:** `packages/run-supervisor/rust/src/head_request.rs` gates `CommandExt` under `linux` while calling `pre_exec` under `unix`, breaking `macos-latest` CI runs `47191507438` and `47245279507`. **Done when:** `cargo test -p fgos-run-supervisor` compiles and passes on `macos-latest` in both workflows. **Status:** Open.

### p-j6xjp7vyzm — verdict: open

Entry persona: a user who opens a session in an fgOS project always lands on one predefined agent, by default Miu (`plans/backlog/p-j6xjp7vyzm-entry-persona-a-new-session-lands-on-one-predefined-agent.md`, P2, `unplaced`).

**Why:** Owner decided (`ds-2d55ty37zz` P13) that opening a session fronts/starts Miu in her confined head rather than a plain `claude`. **Done when:** A shaped discussion defines the entry command, how it starts/fronts Miu, and behavior in small projects. **Status:** Open.

### p-jeiiqpugwc — verdict: open

`fgos session read` of a lead shows a supervisor seat's output mixed into the lead's screen (`plans/backlog/p-jeiiqpugwc-fgos-session-read-of-a-lead-shows-a-supervisor-seat-s-output-wake-report-writes-mixed-into-the-lead-s-screen-so-on-site-reads-of-that-lead-cannot-be-trusted.md`, P1, `supervision`).

**Why:** On 2026-12-08, `fgos session read` on `claude-4lok@fg-server2` showed `Created plans/reports/supervisor-261208-0150-wake-drain.md` from a separate supervisor seat session, risking misjudging live leads. **Done when:** `fgos session read <role>` returns only the resolved pane's screen (or cross-pane seat output is prevented), proven by a two-pane test. **Status:** Open (filed 2026-12-08).

### p-jfa2jsuhil — verdict: open

The standing order to finish November work first is part of the always-loaded product priority rule (`plans/backlog/p-jfa2jsuhil-standing-order-finish-november-first-in-priority-rule.md`, P1, `unplaced`).

**Why:** The order sits only in `plans/standing-orders.md`, not in `core/instructions/product-priority-order.md` / `AGENTS.md`. **Done when:** The rule carries the order and exceptions with a decision narrative, rendered instructions are regenerated, and `standing-orders.md` points to it. **Status:** Open.

### p-jiiyn2oteu — verdict: open

CI runs macOS and Windows as a separate, non-blocking stage after Linux (`plans/backlog/p-jiiyn2oteu-ci-runs-macos-and-windows-as-a-separate-non-blocking-stage-after-linux-so-feature-lanes-keep-moving-on-linux-while-platform-compatibility-is-fixed-ci-priority-high-owner-2026-12-04.md`, P1, `unplaced`).

**Why:** `.github/workflows/ci.yml` added non-blocking `cross-os-macos` and `cross-os-windows` (`be14cec3c3`), while Linux jobs failed in the initial run and macOS/Windows compile errors (`p-j3hk6ybfvs`, `p-255ethjzzt`, `p-uaodratg6d`) remain unfixed. **Done when:** Non-blocking behavior is proven on a green Linux run and the owner sets the promotion rule once legs pass. **Status:** Open.

### p-jjusaqtge3 — verdict: open

On macOS the Git driver fails to start Git with `git-spawn-failed` in identity mint tests and init's Git WAL step (`plans/backlog/p-jjusaqtge3-on-macos-the-git-driver-fails-to-start-git-with.md`, P2, `git`).

**Why:** `packages/identity/rust/tests/mint.rs` carries a macOS `#[ignore]` (`fa735620e1`) because `macos-latest` CI failed earlier on `pkm-core` fetch (`47038174214`), leaving the spawn failure unproven. **Done when:** Root cause is proven on macOS and fixed (or confirmed in `#[ignore]` reason). **Status:** Open.

### p-jue66ckosx — verdict: open

The door ledger and the contract ledger match the code (`plans/backlog/p-jue66ckosx-door-and-contract-ledgers-match-the-code.md`, P2, `component-authority`).

**Why:** Hand-written door and contract ledgers can declare doors/consumers with no backing import, crate edge, or contract reference. **Done when:** A check reports unbacked doors/consumers, existing mismatches are fixed or excepted, and the check gates alongside other model checks. **Status:** Open; relates to `261127-1247-component-authority-layerings` and `ds-zfqskcns7j`.

### p-k264v7n6an — verdict: open

The periodic review unit cannot read or raise on the supervision queue: confined review runs have no request socket (`plans/backlog/p-k264v7n6an-the-periodic-review-unit-cannot-read-or-raise-on-the-supervision-queue-confined-review-runs-have-no-request-socket.md`, P1, `supervision`).

**Why:** Confined review units fail with `request-socket-unavailable` on `supervisor` verbs, fail opening `event-append.lock` on read-only mounts, and fail Claude permission checks (`projects[<root>].hasTrustDialogAccepted` missing in composed `.claude.json`). **Done when:** Periodic review units read `supervisor plans/queue`, raise findings, run read-only event-store verbs, and trust the project root in Claude homes. **Status:** Open; follows `p-vxklimatrs`.

### p-k4tf5aerpc — verdict: open

The `holder-lock` gc upgrade test fails the full gate when any other process on the machine is unreadable during its process scan (`plans/backlog/p-k4tf5aerpc-the-holder-lock-gc-upgrade-test-fails-the-full-gate-when-any-other-process-on-the-machine-is-unreadable-during-its-process-scan.md`, P2, `holder-lock`).

**Why:** `test/rust-host/fgctl-upgrade.test.mjs:716` scans real `/proc` while other confined workers run; `b1f2a1e4ee` narrowed `could_hold` to hidden argvs/fgOS argvs, leaving the isolated test proof open (`q-hpop5mji6y`). **Done when:** The test runs its gate in an owned PID namespace (or isolated process table) without failing on unrelated processes. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-06-fgctl-fixtures.md`; unlanded at `base`.

### p-kit7zjkw55 — verdict: open

`node scripts/project-agents.mjs` exits 1 before writing (`plans/backlog/p-kit7zjkw55-node-scripts-project-agents-mjs-exits-1-before.md`, P3, `unplaced`).

**Why:** It aborts when AgentKit's unstamped `.claude/agents/code-reviewer.md` is present, preventing normal agent projection on this repo. **Done when:** It skips/reports non-owned files without failing and regenerating produces an empty diff. **Status:** Open; pairs with `p-slv7twfhtz`.

### p-kkkgpg6dzc — verdict: open

The head-session and rotation use cases landed in Node and should move to Rust (`plans/backlog/p-kkkgpg6dzc-the-head-session-and-rotation-use-cases-landed.md`, P2, `session-rotation`).

**Why:** `src/session-host/head-start.mjs`, `head-request.mjs`, `head-request-client.mjs`, `head-grants.mjs`, `src/session-rotation/rotate.mjs`, and `handoff-store.mjs` remain in Node (note `src/runner/dispatch/session-attempt.mjs` is gone). **Done when:** Once the seat door is callable from Rust, these move into `fgos-session-host`, Node files/tests retire in one change, and `fgos head start|rotate` route natively. **Status:** Open.

### p-kyen4k2k7z — verdict: open

Three kept-worktree lists over one door (`plans/backlog/p-kyen4k2k7z-three-kept-worktree-lists-over-one-door.md`, P2, `git`).

**Why:** `apps/fgos/src/wiring/supervision.rs` (`worktreesKept`), `src/workflow/unit-handoff.mjs` (`cleanupWorkflowWorktree`), and `src/runner/loop.mjs` (`listLeftovers`) each track kept worktrees separately (`ds-6psli4i4xl`). **Done when:** A check decides whether one report belongs in the door and consolidates consumers if so. **Status:** Open.

### p-l5qm6qo5zu — verdict: open

Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (`plans/backlog/p-l5qm6qo5zu-retire-the-v1-observation-and-observationsource.md`, P3, `observe`).

**Why:** `packages/observe/rust/src/contract.rs` still retains `observe.observation.v1` / `ObservationSource` for `WorkSource` and older `metrics` readers alongside v2 `RecordSource`. **Done when:** `WorkSource` and v1 readers project v2 records via `RecordSource` and v1 types/contracts/tests are deleted (L10). **Status:** Open; waits on Work layer resumption.

### p-lavb757dgw — verdict: open

Run the live proof that a planner binds to a backlog row once a release carries `claim-planner --row` (`plans/backlog/p-lavb757dgw-run-the-live-proof-that-a-planner-binds-to-a-backlog-row-once-a-release-carries-claim-planner-row.md`, P2, `supervision`).

**Why:** Code landed in `62c6635e1a` (`261205-2203-planner-binds-to-backlog-row`), but active release at close predated it so live `session start planner --name p-<id>` proof could not run. **Done when:** On a release containing `62c6635e1a`, supervisor starts a planner on a proposed row, verifies `# Task` and origin row metadata, stops it, and logs the report. **Status:** Open pending live post-release verification.

### p-ldv3buicjb — verdict: open

Move Work's unrelated stores out of `src/state` before `work-state` becomes the `work-item` record (`plans/backlog/p-ldv3buicjb-move-work-s-unrelated-stores-out-of-src-state-before-work-state-becomes-the-work-item-record.md`, P2, `component-authority`).

**Why:** `src/state/` still holds `knowledge-registry.mjs`, `porting.mjs`, `porting-store.mjs`, `graph-metrics.mjs`, and `hot-lock.mjs` unrelated to `work-item` (`ds-3in4yb5thk` row 44). **Done when:** Each module has a fitting owning component, callers move and old paths delete (L10), and `work-item` owns only the item record. **Status:** Open; prerequisite for `ds-3in4yb5thk` set A.

### p-lfvyehvvx7 — verdict: open

Rename the upper supervisor layer to `orchestration` and clear the name clashes: two supervisor components and three gates (`plans/backlog/p-lfvyehvvx7-rename-the-upper-supervisor-layer-to-orchestration-and-clear-the-name-clashes-two-supervisor-components-and-three-gates.md`, P2, `supervision`).

**Why:** `supervision` vs `run-supervisor`, three meanings of `gate` (launch, land, release), and `component-boundary.md` lane-pool misattribution collide (`ds-sk6z2kthec` round 5). **Done when:** Upper layer becomes `orchestration`, each term has one meaning, `component-boundary.md` matches `lanes.rs`, and old names retire (with event-history role-id decision). **Status:** Open; needs shaper discussion before planning.

### p-lkankv25yz — verdict: open

Full-gate tests fail only under parallel host load (`questions_head` lock timeout, `run-tests` real-run, canary) (`plans/backlog/p-lkankv25yz-full-gate-tests-fail-only-under-parallel-host-load-questions-head-lock-timeout-run-tests-real-run-canary.md`, P2, `event-store`).

**Why:** Tier-2 release checks failed under load ~34 on `apps/fgos/tests/questions_head.rs:983`, `test/scripts/run-test-canary.test.mjs:363`, `run-tests.test.mjs`, a driver-loop scout test, and `git_wal_activation_gate.rs:349`. **Done when:** Each test passes consecutively under full-gate load or has a proven fix. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/plan.md` (phases 1 and 3); unlanded at `base`.

### p-lkbkcthzmi — verdict: open

The secretary session rotates every one to two hours and no owner-visible threshold explains it (`plans/backlog/p-lkbkcthzmi-the-secretary-rotates-every-one-to-two-hours-and-no-owner-visible-threshold-explains-it.md`, P2, `session-rotation`).

**Why:** Secretary sessions rotated 8 times in one day without logging context levels or exposing threshold config in `.fgos/config.yaml`. **Done when:** Rotation logs record reason and context level, threshold lives in `session-host` spec and `core/config-standard`, token cost of one rotation is measured, and owner decides threshold. **Status:** Open; measurement-first.

### p-lkzx3oygy4 — verdict: open

Integration phase and dormant switch in the plan contract (`plans/backlog/p-lkzx3oygy4-integration-phase-and-dormant-switch-in-the.md`, P2, `unplaced`).

**Why:** `core/skills/_shared/plan-contract.md` requires an integration phase retiring dormant switches, and `plan-contract-check` / close checks enforce it, needing dedicated tests. **Done when:** `plan-contract-check` tests and a close-check test prove dormant-switch refusal. **Status:** Open.

### p-llul5d2tzw — verdict: open

The full gate is never green in one run: tests that pass alone fail under full-suite load, and each run costs 35 minutes (`plans/backlog/p-llul5d2tzw-the-full-gate-is-never-green-in-one-run-tests-that-pass-alone-fail-under-full-suite-load-and-each-run-costs-35-minutes-tests-priority-high.md`, P1, `unplaced`).

**Why:** Multiple tests flake under full-suite load (npm 1513, 2497, 3893, `an_interrupt_of_the_host_ends_the_bridge_child`, `mailbox_*` `ssh-keygen-missing`, temp-dir leak). **Done when:** Full gate on an idle machine passes twice in a row with every flaky test fixed or bounded with evidence. **Status:** Bound by `plans/261208-1033-full-gate-green-under-load/plan.md` (this active plan); unlanded at `base`.

### p-lndtbwbjjl — verdict: open

Upgrading a third machine (`design-lap`) to rc.10 surfaced five setup/runtime faults (`plans/backlog/p-lndtbwbjjl-upgrading-a-third-machine-design-lap-to-rc-10.md`, P2, `config`).

**Why:** Five distinct faults: (a) `cargo run` outside worktree ignoring `rust-toolchain.toml`, (b) global `executors.<id>.invocations` replacing rather than merging, (c) `executor-family-unique` failing on legacy `pi` openai executor, (d) `refresh-ahead` noise (`p-d3vxsgz6to`), (e) default `fgos run` picking `agy-herdr` failing `infra-exec-failed`. **Done when:** Each of (a)–(e) has a proven cause and fix or decision. **Status:** Open.

### p-ltwb2h3k6s — verdict: open

The admission gate cannot refuse a catalogued operation (`plans/backlog/p-ltwb2h3k6s-the-admission-gate-cannot-refuse-a-catalogued.md`, P3, `host-runtime`).

**Why:** `authority_gate.rs` `allow_catalog_policies` checks policies against the catalog it was built from; fixing it requires an external allow-list (deliberately deferred by owner on 2026-11-18, `plans/261118-1818-harden-t9-leftovers` phase 3 unscheduled). **Done when:** External allow-list or owner decision resolves it. **Status:** Open; deferred.

### p-lwdpukgwhd — verdict: open

The owner's chosen assessor seat (option (a)) exists only as advice, with no defined provenance or independence proof (`plans/backlog/p-lwdpukgwhd-the-owner-s-chosen-assessor-seat-option-a-one.md`, P3, `workflow`).

**Why:** Role `assessor`, provenance definition, input-layer author-independence check, and milestone binding remain unbuilt (`plans/261023-1619-collaboration-degree-spec/part-b-evidence-hardening.md` B7). **Done when:** Area spec defines provenance, input-layer test proves independence check, and read-only out-of-process assessor verdict binds to a milestone. **Status:** Open; depends on `p-djznnfrbbe`.

### p-mkhfs6wwbx — verdict: open

A bench test project installed a real watcher timer into systemd user, and it failed 166 times after its release was cleaned up (`plans/backlog/p-mkhfs6wwbx-a-bench-test-project-installed-a-real-watcher-timer-into-systemd-user-and-it-failed-166-times-after-its-release-was-cleaned-up.md`, P2, `runner`).

**Why:** Bench projects `/var/tmp/r/cli-bench-2` and `cli-bench-3` installed real user systemd timers that kept failing after release removal. **Done when:** Scratch/bench projects cannot install real user timers or cleanup removes them, with one proof. **Status:** Open; relates to `p-g3btj3bpqc`.

### p-mle4cta4rt — verdict: open

Run the confinement live after-table on a release containing `180703e57d` (`plans/backlog/p-mle4cta4rt-run-the-confinement-live-after-table-declared-verify-commands-friction-record-mail-send-and-questions-answer-inside-confined-heads-on-a-release-containing-180703e57d.md`, P1, `agent-confinement`).

**Why:** Plan `261124-1853-confinement-to-rust` closed with criterion 4's live after-table deferred because it needs an activated release containing `180703e57d` and live confined heads. **Done when:** Declared verify commands, friction record, mail send, questions answer, and `head-grant-probe.live.mjs` pass in confined heads and fill `plans/261124-1853-confinement-to-rust/reports/integration.md`. **Status:** Open; waits on next rc release.

### p-mqxnwwhnf4 — verdict: open

A plan takes days to deliver and nothing measures where the time goes (`plans/backlog/p-mqxnwwhnf4-a-plan-takes-days-to-deliver-and-nothing-measures-where-the-time-goes.md`, P1, `observe`).

**Why:** Plans can take 16–40 hours without per-phase time breakdown across unit runs, reviews, owner waits, refused lands, seat/account waits, and machine stalls. **Done when:** Per-plan/phase report breaks down wait minutes from system records (with leads able to record waits via friction, `p-dbh2oykqk5`) and diagnoses the top cause on the last 5 plans. **Status:** Open.

### p-nnbfsrxcss — verdict: open

TEMPORARY (owner 2026-11-17): the coding capability rows stay as named debt until S7 (`plans/backlog/p-nnbfsrxcss-temporary-owner-2026-11-17-the-coding.md`, P1, `runner`).

**Why:** `fgos-coding-implement`, `code:implement|review|debug|test|refactor`, `docs:write`, and `coding:*` remain as `doors` debt (`retiredBy: S7`) carrying prefer pools, confinement, bwrap pins, red-team keys, and tiers. **Done when:** An owner-reviewed plan places each behavior in its proper generic owner and deletes all coding capability rows. **Status:** Open; scheduled for S7 Work step or earlier.

### p-nncz5kvdtl — verdict: open

`fgos release run` fails `trunk-unreadable` because git refuses `git-floor-unsupported` on a machine with git 2.53.0 (`plans/backlog/p-nncz5kvdtl-fgos-release-run-fails-trunk-unreadable-because-git-refuses-git-floor-unsupported-on-a-machine-with-git-2-53-0.md`, P1, `git`).

**Why:** A full root disk caused floor probes to fail and `driver.rs` `record_floor` persisted `supported=false` into `~/.local/state/fgos/git-floor-verdict.json`, poisoning subsequent runs; supervisor cleared the poisoned entry, leaving the code bug and end-to-end release-run proof open. **Done when:** `fgos release run` succeeds, write/I/O probe errors are never cached persistently (proven by test), and floor verdict is verified. **Status:** Open.

### p-nqftk5hypy — verdict: open

Landing gates run branch code unconfined as the owner (`plans/backlog/p-nqftk5hypy-landing-gates-run-branch-code-unconfined-as-the.md`, P2, `supervision`).

**Why:** `fgos land` runs `land.gates` via `sh -c` in the candidate worktree outside any sandbox (`261118-1045` PS-19 option b). **Done when:** Land gates run inside a sandbox capable of running Node tests and Cargo so unreviewed branch code cannot execute unconfined as owner. **Status:** Open.

### p-nr4c6h5oz2 — verdict: open

A plan's last phase can land its code, row closes, and plan close together (`plans/backlog/p-nr4c6h5oz2-a-plan-s-last-phase-can-land-its-code-row-closes-and-plan-close-together-today-rows-done-while-the-plan-runs-are-refused-and-closing-the-plan-first-shuts-the-lead-s-doors-and-strands-its-branch.md`, P1, `supervision`).

**Why:** Backlog index check (`apps/fgos/src/wiring/portfolio.rs`) refuses closing source rows while the plan is `running`, yet closing the plan first causes `plan-not-found` and strands the final phase branch (`261204-2320` phase 11). **Done when:** A lead can land final phase, closed source rows, and plan `done` cleanly without hand lands or owner questions, proven by a test. **Status:** Open.

### p-nxr47yacrc — verdict: open

Show the sender's role in the mailbox frame (`plans/backlog/p-nxr47yacrc-show-the-sender-s-role-in-the-mailbox-frame.md`, P2, `agent-mailbox`).

**Why:** Record and resolver already carry sender role (`261118-0947` phase 7e), but `packages/mailbox/contracts/frame.v1.txt` is frozen by `test/live/mailbox-behaviour.v7n-addendum.json` until re-measured. **Done when:** Frame displays role and is re-measured. **Status:** Open.

### p-ob4tkazsbg — verdict: open

Design principles say new code is Rust, Node is only a thin caller into Rust, and every new `.mjs` names its reason (`plans/backlog/p-ob4tkazsbg-design-principle-new-code-is-rust.md`, P1, `unplaced`).

**Why:** Design principle 4 covers foundations only; the owner rule of 2026-11-18 lives only in supervisor briefs (split from `p-2a3mlt6ufk`). **Done when:** Design principles document the rule with owner-approved wording. **Status:** Open.

### p-oisgk74z6a — verdict: open

Measure the real effect of the Agent Context Engine and start-context after release (`plans/backlog/p-oisgk74z6a-measure-the-effect-of-the-agent-context-engine-and-start-context-after-release.md`, P1, `unplaced`).

**Why:** `261125-1631-agent-context-engine` and `261122-1946-agent-start-context` shipped without live post-release token/refusal/missing-context measurements (`start-token-table.md` had byte estimates only). **Done when:** Post-release live token counts, ACE refusal counts/accuracy over 1 week, and missing-context questions before/after are recorded in `plans/reports/` with keep/tune/revert verdicts. **Status:** Open; waits on release and `261127-1224-release-checks-clean-tip`.

### p-oltzcvhioi — verdict: open

A supervisor release run and a lead `release check --worktree` share the one gate seat; the loser waits 30 min and fails `gate-lane-busy` (`plans/backlog/p-oltzcvhioi-a-supervisor-release-run-and-a-lead-release-check-worktree-share-the-one-gate-seat-the-loser-waits-30-min-and-fails-gate-lane-busy-supervision-priority-medium.md`, P2, `supervision`).

**Why:** Gate seat contention returns `gate-lane-busy` after 1800 s without naming the holder or letting queued lead checks precede a release run. **Done when:** Wait/refusal names the holder and expected free time, and release runs do not jump queued lead checks, with a proof. **Status:** Holder-naming part is assigned to `plans/261208-1033-full-gate-green-under-load/phase-04-gate-env-and-seat.md`; unlanded at `base`, and queue priority remains open.

### p-ond3qatb7k — verdict: open

Spike: compare Zenoh and iroh-gossip for the event bus and cross-machine connector (`plans/backlog/p-ond3qatb7k-spike-zenoh-vs-iroh-gossip-for-event-bus-and-connector.md`, P1, `fgos-gateway`).

**Why:** Gateway cluster design (`ds-64l3h22msc`) needs a measured comparison between `fg-server` and `fg-server2` over Tailscale before selecting a transport. **Done when:** A report under `plans/reports/` compares both libraries on the shaper's brief and recommends one for `ds-64l3h22msc`. **Status:** Open; waits on brief from shaper (`task-spike-bus-connector`).

### p-opi2umm5iy — verdict: open

`fgos friction --check` that names bad lines with `file:line` (`plans/backlog/p-opi2umm5iy-fgos-friction-check-that-names-bad-lines-with.md`, P3, `observe`).

**Why:** Corrupt friction shards have no diagnostic check command listing invalid lines (unlike eval store). **Done when:** An operator can locate and repair bad friction lines by `file:line`. **Status:** Open.

### p-oqs75qwyco — verdict: open

A peers-granted head keeps its pid namespace (`plans/backlog/p-oqs75qwyco-a-peers-granted-head-keeps-its-pid-namespace.md`, P2, `agent-confinement`).

**Why:** Dropping `--unshare-pid` and mounting `peer-sessions` read-write for `secretary` exposes the host process table, `kill(2)` on same-user processes, and other sessions' sockets/keys (`docs/platform/agent-confinement/spec.md` §9.1). **Done when:** Peers-granted heads run with `--unshare-pid`, liveness/messaging routes via supervisor request socket, and tests prove host/peer isolation. **Status:** Open.

### p-peokivdmox — verdict: open

`fgos authority locate` finds a component row by meaning with `pkm` (`plans/backlog/p-peokivdmox-authority-locate-finds-a-row-by-meaning-with-pkm.md`, P1, `component-authority`).

**Why:** `packages/component-authority/rust/src/lib.rs` matches only names/aliases/word overlap instead of hybrid BM25 + embedding search like `fgos doc locate` (`docs/platform/component-authority/spec.md:145`). **Done when:** `authority locate` uses the shared hybrid search and shaper settles scope/layering/relation to `261124-0837`. **Status:** Open; needs shaper discussion.

### p-pjc36yau3r — verdict: open

Windows clippy is not clean and nothing gates it (`plans/backlog/p-pjc36yau3r-windows-clippy-is-not-clean-and-nothing-gates.md`, P3, `process`).

**Why:** Windows clippy failed on `packages/process/rust/src` (`windows_spawn.rs` etc.) and `packages/distribution/rust/src/fetch.rs:316`, and `261202-0538` closed with it as named debt because CI failed cloning private `pkm-core`. **Done when:** Windows clippy is clean and gated in CI (or non-gating decision recorded). **Status:** Open.

### p-ppwz4ticiu — verdict: open

Native door: separate the addon loading from the port callers rely on (`plans/backlog/p-ppwz4ticiu-native-door-separate-the-addon-loading-from-the-port-callers-rely-on.md`, P3, `process`).

**Why:** `src/native/door.mjs` mixes disk addon loading and the in-process caller port, keeping a held hexagon exception (`q-rvwbfgqkyh`). **Done when:** `src/native/door.mjs` carries its true hexagon value without held exceptions or hexagon edges. **Status:** Open.

### p-pwk2jfpvqv — verdict: open

One general way to hold the instruction text that outside tools write into `AGENTS.md` or `.claude/rules` and load it by persona and context (`plans/backlog/p-pwk2jfpvqv-one-general-way-to-hold-the-instruction-text-that-outside-tools-write-into-agents-md-and-load-it-by-context.md`, P1, `agent-context-engine`).

**Why:** Outside tools (AgentKit ~17 KB × 3, GitNexus ~2.9 KB, MDView ~0.8 KB) inflate `AGENTS.md` past Codex's 32 KiB limit and duplicate instructions. **Done when:** Outside tool text is stored as data, selected by persona/context without editing content, drift-checked by digest, deduplicated per session, and measured in the start token table (`ds-2la64d7syu`). **Status:** Open; note `261201-1234-outside-tool-instructions-held-and-selected` exists — requires verifying whether that plan delivered all CoS before closing.

### p-qdjkc4ltoe — verdict: open

Cage drops its writable `mailbox.lock` and `runtime/mailbox` binds once plan `261124-1853` is done (`plans/backlog/p-qdjkc4ltoe-drop-writable-mailbox-binds-after-plan-1853.md`, P1, `agent-confinement`).

**Why:** Plan `261130-0840-confined-heads-use-write-doors` kept writable `mailbox.lock` and `runtime/mailbox` binds in the cage as criterion 9 debt until `261124-1853-confinement-to-rust` landed. **Done when:** Cage drops both writable binds and heads still send mail through the request socket. **Status:** Open; unblocked once `261124-1853` lands and is activated.

### p-qlvkwmdpql — verdict: open

The verification and eval engine gets a separate plan for its phase 5: the judge and its calibration (`plans/backlog/p-qlvkwmdpql-the-verification-and-eval-engine-gets-a-separate-plan-for-its-phase-5-the-judge-and-its-calibration-split-out-of-plan-261201-2353-and-opened-again-after-the-architecture-gate-has-landed.md`, P2, `unplaced`).

**Why:** Split out of `261201-2353-verification-eval-engine` so the Rust rewrite (phases 4 and 6) and architecture gate land before judge calibration. **Done when:** A separate plan exists post-architecture-gate answering quota ledger accounting, Observe `pass^k`, and agent/instruction versioning. **Status:** Open; waits on architecture gate and Rust rewrite.

### p-qu6inz54uz — verdict: open

Rename overloaded `kind` fields by subject (`workType`, `sessionType`, `agentLifecycle`, `agentFamily`, `agentCli`) (`plans/backlog/p-qu6inz54uz-rename-overloaded-kind-fields-by-subject-worktype-agentrole-agentlifecycle.md`, P1, `agent-context-engine`).

**Why:** `kind` is overloaded across 136 contract files; `workType` shipped for ACE in `261126-1851-ace-when-keys-v2`, while Work item `kind -> workType` (with replay migration) and ACE start `kind` split + `core/agents/*.yaml` `role:` rename remain open (`ds-que32ftgg6`, `ds-3in4yb5thk`). **Done when:** Work item `kind` renames to `workType` with migration, and remaining ACE/agent fields settle and move all callers (L10). **Status:** Open.

### p-r3qqgwtcai — verdict: open

Merge queue with independent review (`plans/backlog/p-r3qqgwtcai-merge-queue-with-independent-review-supervisor.md`, P2, `supervision`).

**Why:** `fgos land` needs a code-driven merge queue with SHA-bound review verdicts for every branch, retiring `land-branch.sh` (L10; pairs with `p-sdwybf7yre`). **Done when:** `cargo test -p fgos-supervision` proves queue and verdict binding and a live shaper branch merges through it. **Status:** Open.

### p-r6xet7742u — verdict: open

`land --test` accepts a path the test runner cannot run and loses a whole land cycle (`plans/backlog/p-r6xet7742u-land-test-accepts-a-path-the-test-runner-cannot-run-and-loses-a-whole-land-cycle-land-priority-high.md`, P1, `unplaced`).

**Why:** `packages/supervision/rust/src/land.rs` substitutes `{tests}` unchecked, feeding `.rs` paths to `node` (`ERR_UNKNOWN_FILE_EXTENSION`) after a full land cycle. **Done when:** `fgos land` refuses an unrunnable `--test` path by name before any gate runs. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-05-land-test-path.md`; unlanded at `base`.

### p-rk25cfw4ct — verdict: open

`landRunnerItem` (`src/runner/merge.mjs:870`) still lands through its own path instead of the landing use case (`plans/backlog/p-rk25cfw4ct-landrunneritem-src-runner-merge-mjs-870-still.md`, P2, `runner`).

**Why:** `fgos land` lives in `packages/supervision/rust/src/land.rs` while the runner keeps a second Work-item merge path (`261118-1045` L10 debt). **Done when:** `landRunnerItem` delegates to the landing use case and its own path is deleted with all callers moved. **Status:** Open.

### p-rnruofhvvi — verdict: open

The host lists retired flags in its unknown-flag text; Node leaves them out (`plans/backlog/p-rnruofhvvi-the-host-lists-retired-flags-in-its-unknown.md`, P3, `host-surface`).

**Why:** `scripts/export-command-selectors.mjs` includes `retiredFlags` in `acceptedFlags`, whereas `src/cli/flag-check.mjs:49` omits them from "Valid flags". **Done when:** Generated selectors separate/omit `retiredFlags` from printed valid flags while still accepting them, matching Node byte-for-byte with a test. **Status:** Open; must land before Work verbs port.

### p-s2x6ejt575 — verdict: open

Land the two unlanded mailbox commits of `mail/live-confined-zombie` (`plans/backlog/p-s2x6ejt575-land-the-two-unlanded-mailbox-commits-of-mail.md`, P2, `agent-mailbox`).

**Why:** Commits `27b40f563` and `063ec3059` (skipping `Z`/`X` zombie processes in `processesOfRun` in `scripts/lib/mailbox-live-confined.mjs`) were reviewed MERGE on 2026-11-14 but never landed on main. **Done when:** Patches are rebased, adapted, landed via `fgos land` with an owning zombie-child test, and recorded. **Status:** Open; relates to `plans/261208-1033-full-gate-green-under-load/phase-03-confined-mailbox-interrupt.md`.

### p-sdwybf7yre — verdict: open

Failure ladder and caps (`plans/backlog/p-sdwybf7yre-failure-ladder-and-caps-supervisor-priority.md`, P2, `supervision`).

**Why:** Define L0 self-heal, L1 attempt cap `N`, L2 events (`cap`, `gone`, `cross-plan`, red trunk freeze, stuck `X`), and L3 supervisor questions (`supervisor-review` §7 T4; pairs with `p-r3qqgwtcai`). **Done when:** `N`, `X`, and fixer session are decided and each ladder transition has an owning test. **Status:** Open.

### p-sejldapfcy — verdict: open

A plan's land gate skips `cargo test`, so a Rust test can break main unseen until the full release check (`plans/backlog/p-sejldapfcy-a-plan-s-land-gate-skips-cargo-test-so-a-rust-test-can-break-main-unseen-until-the-full-release-check.md`, P2, `supervision`).

**Why:** Tier-3 commit `290f267ae3` broke `apps/fgos/tests/cli_tests.rs:3208` because its land gates ran no Rust tests (`261203-0800` closing report). **Done when:** A land touching Rust sources runs the owning crate's `cargo test` (or explicitly records which Rust proof was skipped and why). **Status:** Open.

### p-shtdt7wpfh — verdict: open

The closed guard catalog has no primitive for a reviewer's verdict, and a solo activity whose workflow requires a verify receipt can still pass with no verify command (`plans/backlog/p-shtdt7wpfh-the-closed-guard-catalog-has-no-primitive-for-a.md`, P3, `workflow`).

**Why:** Part B6 of `plans/261023-1619-collaboration-degree-spec/part-b-evidence-hardening.md` requires a `reviewer-verdict` guard primitive (`verdict-seat-required`), `verify-command-required` check, and superseding decisions for `RUL-WF-7`, `N10`, and `RUL-WF-19`. **Done when:** Both admission refusals work with tests and the decisions are superseded by minted IDs. **Status:** Open; depends on `p-djznnfrbbe`.

### p-siwamt2owf — verdict: open

A head renamed mid-flight cannot ack or cancel the owner questions it asked under its old role (`plans/backlog/p-siwamt2owf-a-head-renamed-mid-flight-cannot-ack-or-cancel-the-owner-questions-it-asked-under-its-old-role.md`, P2, `supervision`).

**Why:** `Asker` in `packages/questions/rust/src/record.rs:59-75` freezes role at ask time and no head-rename alias record exists; `261204-2320` phase 10 closed `debt-ok` pending owner choice among options A/B/C in `plans/261204-2320-stabilize-land-heads-units/reports/phase-10-renamed-head-closes-its-questions.md` (RUL104). **Done when:** Owner picks A/B/C and, if code is chosen, `packages/questions/rust/tests/store_usecases.rs` proves renamed ack/cancel/successor. **Status:** Open awaiting owner decision (`499be8ffba6336ef`).

### p-slv7twfhtz — verdict: open

`node scripts/project-agents.mjs` refuses the whole run when one unstamped file sits in its output directory (`plans/backlog/p-slv7twfhtz-node-scripts-project-agents-mjs-refuses-the.md`, P3, `unplaced`).

**Why:** `projectAll` aborts whenever AgentKit's unstamped `.claude/agents/code-reviewer.md` exists, blocking automated projection. **Done when:** It regenerates owned files, skips and names unstamped files, and a test proves it. **Status:** Open; pairs with `p-kit7zjkw55`.

### p-sozeraj6zq — verdict: open

The seat binding picked a gemini seat for the secretary head (Miu) when the owner wants claude sonnet (`plans/backlog/p-sozeraj6zq-the-seat-binding-picked-a-gemini-seat-for-the.md`, P2, `seat-binding`).

**Why:** On first start of Miu, binding selected `gemini`; root cause in config/prefer order/fallback/probe has not been documented and pinned via config. **Done when:** Cause is proven from config/code and config (not code branching) defaults `fgos head start secretary` to claude sonnet. **Status:** Open.

### p-sr2f5prpnl — verdict: open

Main CI is red on Linux: `shell-lint`, `cargo clippy` in `fgos-observe`, and `herdr-dashboard` `Cargo.lock` under `--locked` (`plans/backlog/p-sr2f5prpnl-main-ci-is-red-on-linux-shell-lint-cargo-clippy-in-fgos-observe-and-herdr-dashboard-cargo-lock-under-locked.md`, P1, `platform-foundations`).

**Why:** Main CI runs `47496882529` and `47496135175` failed on Linux (`shell-lint`, `fgos-observe` clippy, `herdr-dashboard` `--locked`), masking regressions across lanes. **Done when:** Main CI passes `shell-lint`, `cargo (workspace)`, and `herdr-dashboard` `--locked` on Linux. **Status:** Open (requires checking `261204-1306` phase 6 overlap for `shell-lint` and fixing remaining Linux CI failures).

### p-sted27obso — verdict: open

Each head's own cargo directory has no space budget: one cold build is about 46 GB, so the cage in `confinement-to-rust` can fill the disk (`plans/backlog/p-sted27obso-each-head-s-own-cargo-directory-has-no-space-budget-one-cold-build-is-about-46-gb-so-the-cage-in-confinement-to-rust-can-fill-the-disk-runner-p1-owner-2026-12-07.md`, P1, `runner`).

**Why:** Confinement-to-rust isolates per-head `head-<role>` cargo dirs without a space cap or automatic trim. **Done when:** Each head's cargo dir has an automated space budget/trim keeping disk above an owner-accepted floor, with before/after size measurements. **Status:** Open; relates to `p-owuhoifa2p` and `261207-1719` M0.

### p-sx2aps3heh — verdict: open

Money and price tables (`plans/backlog/p-sx2aps3heh-money-and-price-tables-observe-priority-low.md`, P3, `observe`).

**Why:** Tokens are tracked per model/provider/account/plan/phase, while pricing/CLI-reported cost (`total_cost_usd`, `cost.total`) is unprojected (deferred by owner 2026-11-18). **Done when:** Owner defines the desired money metric and a versioned price table projects over existing token records. **Status:** Open; deferred.

### p-tnxbnqboeb — verdict: open

The gateway's caller record is not durable for most verbs (`plans/backlog/p-tnxbnqboeb-the-gateway-s-caller-record-is-not-durable-for.md`, P2, `host-surface`).

**Why:** Only `ask`, `answer`, and `decision` accept `--source` in `bin/fgos.mjs`; `submit`, `move`, `approve`, `reject`, `take`, `return`, `edit`, and session verbs drop gateway caller identity. **Done when:** Every state-changing verb accepts the optional caller field from the gateway, proven in the Work verb suite (waits on Work batch, decision 78). **Status:** Open; deferred with Work layer.

### p-tqbcrown4m — verdict: open

Consent for a milestone has no defined writer, subject, or digest rule (`plans/backlog/p-tqbcrown4m-consent-for-a-milestone-has-no-defined-writer.md`, P3, `workflow`).

**Why:** Consent writer/drain must require `human-consent` rows, owner-door-only writes, writer-computed digests, and re-approval without `gate.park`, reconciled with `src/workflow/runner.mjs:448-457` (`part-b-evidence-hardening.md` B4). **Done when:** All refusals, digest enforcement, re-approval without `gate.park`, and `runner.mjs` proof pass tests. **Status:** Open; depends on `p-3ydqquajy2`.

### p-tvwy24txpj — verdict: open

One `spawn.rs` extension: caller-owned containment, an output cap, and descriptor closing (`plans/backlog/p-tvwy24txpj-one-spawn-rs-extension-caller-owned-containment-output-cap-descriptor-closing.md`, P3, `process`).

**Why:** `packages/git/rust/src/driver.rs`, `packages/mailbox/rust/store/src/nudge.rs`, and `packages/run-supervisor/rust/src/steps.rs` remain `run-bounded-child` debt because `spawn.rs` lacks those three capabilities (`plans/261121-2110-component-authority-doors/reports/unit-261124-1035-p12b-bounded-child-stop.md`, deferred under RUL104). **Done when:** Owner decides whether to build it; if yes, all three move and `run-bounded-child` retires. **Status:** Open awaiting owner decision / next spawn touch.

### p-u45wrvmnre — verdict: open

Urgent yield: an urgent item is never given to a busy lead (`plans/backlog/p-u45wrvmnre-urgent-yield-never-give-urgent-item-to-busy-lead.md`, P2, `supervision`).

**Why:** Plan `261129-0719` phase 6 closed `debt-ok` with skill text only (`967d6f6067`), keeping code enforcement unlanded (`stop-wake-never-fire/p06` `27f1659314`). **Done when:** Code enforces skipping busy leads for urgent items. **Status:** Open.

### p-u4gmg3dqfx — verdict: open

Old plans fail `plan-contract-check --all`: 89 plan directories are unreadable to the supervisor (`plans/backlog/p-u4gmg3dqfx-old-plans-fail-plan-contract-check-all-89-plan.md`, P2, `supervision`).

**Why:** Legacy plan directories lack frontmatter or use non-`plan-v1` statuses (`complete`, `completed`, `pending`), exempt from `work-data-model` criterion 7 (`# Done when` has placeholder `M`). **Done when:** Unreadable plans are inventoried, repaired to `plan-v1` or retired, and `plan-contract-check --all` exits 0. **Status:** Open.

### p-uaodratg6d — verdict: open

`fgos-git` does not compile on Windows (`plans/backlog/p-uaodratg6d-fgos-git-does-not-compile-on-windows.md`, P2, `git`).

**Why:** `wal.rs` `same_entry` uses `std::os::unix::fs::MetadataExt` and `driver.rs:1771` uses `libc::EACCES`/`libc::EROFS` without `cfg` gates (also recorded in `p-255ethjzzt`; `p-jiiyn2oteu` notes this was opened as a duplicate of `p-255ethjzzt`). **Done when:** `windows-latest` CI compiles `fgos-git`. **Status:** Open (duplicate/companion of `p-255ethjzzt`).

### p-uasaspfcmd — verdict: open

The gate environment has traps that turn a worktree gate red falsely (`plans/backlog/p-uasaspfcmd-the-gate-environment-has-traps-that-turn-a-worktree-gate-red-falsely-tests-priority-high.md`, P1, `unplaced`).

**Why:** `fgos worktree create` sets skip-worktree and strips tracked `.fgos` files, and gate children inherit `CLAUDE_CONFIG_DIR` from the calling session. **Done when:** Gates run in a clean environment with tracked `.fgos` files present and agent-session env vars scrubbed. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-04-gate-env-and-seat.md`; unlanded at `base`.

### p-ucnc6j52qk — verdict: open

`fgos session start shaper --name <topic>` refuses a new topic with `discussion-not-found`; the shaper start must create the discussion stub instead (`plans/backlog/p-ucnc6j52qk-fgos-session-start-shaper-name-topic-refuses-a.md`, P2, `session-host`).

**Why:** Shaper start refuses unbound topics, forcing manual stubs under `plans/discussions` that also risk missing required frontmatter (`id`, `title`, `status`, `source`, `created`) at land time. **Done when:** Shaper start creates a valid `plans/discussions/<topic>/DISCUSSION.md` stub with minted id and frontmatter instead of refusing, proven in `head-start.test.mjs`, while planners/leads still refuse unbound names. **Status:** Open.

### p-ufct7fpugf — verdict: open

One decision component for fixed-option System One judgments: `decide(kind, options, state)` with pluggable adapters (`plans/backlog/p-ufct7fpugf-one-decision-component-for-fixed-option-system-one-judgments.md`, P2, `unplaced`).

**Why:** Four separate paths make fixed-option judgments today (`ds-2d55ty37zz` P12). **Done when:** A shaped discussion defines the `decide` contract, lists the four current paths, and chooses the first increment. **Status:** Open.

### p-ufgicxjfij — verdict: open

Probe leg for `agy` accounts so quota quarantine can be lifted, then one real `agy-cli-bwrap` writer run (`plans/backlog/p-ufgicxjfij-agy-account-probe-leg-and-real-writer-run.md`, P2, `execution-core`).

**Why:** Named debt from `plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md`: quarantined `agy` accounts lack a probe leg to lift quarantine. **Done when:** A probe leg lifts an `agy` quarantine and one live `agy-cli-bwrap` writer run succeeds. **Status:** Open.

### p-uknpx5rgp5 — verdict: open

An idle head never sees queued mail or an open event (`plans/backlog/p-uknpx5rgp5-an-idle-head-never-sees-queued-mail-or-an-open-event-supervision-priority-high.md`, P1, `supervision`).

**Why:** Mail delivers only on the next tool call, `session type` refuses `target-not-stuck` without a session event, and `watcher` `session-idle` was just re-enabled and remains unproven on a live idle lead. **Done when:** An idle head with queued mail or an open event wakes within the idle limit, proven on a real idle lead. **Status:** Open.

### p-umgnowaomw — verdict: open

Component status is checked against the code (`plans/backlog/p-umgnowaomw-component-status-is-checked-against-the-code.md`, P2, `component-authority`).

**Why:** Nothing compares a component's declared `status` (`live`, `designed`, `planned`, `retired`) with code paths/crates on disk (`ds-zfqskcns7j`). **Done when:** `fgos authority declare` or `check` refuses status/code contradictions, existing wrong rows are fixed, and tests prove each contradiction refusal. **Status:** Open.

### p-uz3hc7gz37 — verdict: open

The coding workflow lets a plan be called validated without a validation step, and its consent subject is documented wrongly (`plans/backlog/p-uz3hc7gz37-the-coding-workflow-lets-a-plan-be-called.md`, P3, `coding-domain`).

**Why:** `part-b-evidence-hardening.md` B8 requires splitting `plan-shaped`/`plan-validated`, `validate-plan` on `rfc`, verify receipt on `integrate`, binding light `review-item`, and fixing `workflow.md:428`. **Done when:** `domains/coding` workflow and decision history reflect the split and `integrate`/`rfc` gates with in-flight case test. **Status:** Open; depends on `p-djznnfrbbe`, `p-3ydqquajy2`, `p-tqbcrown4m`, `p-shtdt7wpfh`.

### p-v2x355vbgr — verdict: open

`dispatch decide` and the seat binding disagree about `gemini` (`plans/backlog/p-v2x355vbgr-dispatch-decide-and-seat-binding-disagree-about-gemini.md`, P2, `seat-binding`).

**Why:** `fgos dispatch decide` and head seat binding resolve different executors/CLIs for `gemini` (`plans/261128-0942-session-type-submits-enter/reports/closing.md`, debt 10). **Done when:** Side-by-side values are recorded and both agree on the same executor and CLI with one proof. **Status:** Open.

### p-vhbgs3rtva — verdict: open

Two rules for one token shape: a word after a switch (`plans/backlog/p-vhbgs3rtva-two-rules-for-one-token-shape-a-word-after-a.md`, P3, `unplaced`).

**Why:** `config set --global a v` rejects a value after `--global`, whereas `mailbox_verbs.rs` `switch()` and Observe verbs turn a switch's captured word back into a positional argument. **Done when:** Route projection declares switches so the shared parser handles them uniformly after owner/MAIL chooses the rule. **Status:** Open.

### p-vhofak3qik — verdict: open

Managed timer rendering is not host-independent (`plans/backlog/p-vhofak3qik-managed-timer-rendering-is-not-host-independent.md`, P3, `packaging-distribution`).

**Why:** `timer.rs` uses host `Path` operations for paths and unit label hashes, so five tests pass only on Unix hosts. **Done when:** Rendering uses target-platform path rules and all five tests pass on every host. **Status:** Open.

### p-vqwpkam4be — verdict: open

Flake: `"ending a confined run leaves no process, whether it ignores SIGTERM or forked a setsid child"` in `test/scripts/mailbox-live-confined.test.mjs` leaves a pid behind (`plans/backlog/p-vqwpkam4be-flake-ending-a-confined-run-leaves-no-process-whether-it-ignores-sigterm-or-forked-a-setsid-child-in-test-scripts-mailbox-live-confined-test-mjs-leaves-a-pid-behind-tests-priority-medium.md`, P2, `agent-mailbox`).

**Why:** `test/scripts/mailbox-live-confined.test.mjs:292` failed under release load (`expected [] got [1183728]`). **Done when:** Passes 20 consecutive runs under load or has a proven fix with no weakened proof. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-03-confined-mailbox-interrupt.md`; unlanded at `base`.

### p-vukyn5cg3p — verdict: open

The secretary cannot read a scratchpad draft that the shaper she started can read (`plans/backlog/p-vukyn5cg3p-secretary-cannot-read-a-scratchpad-draft-that-the-shaper-can-read.md`, P2, `agent-confinement`).

**Why:** Miu could not read a `/tmp/claude-1000/.../scratchpad/` file that the shaper could read; cause across persona confinements is unverified. **Done when:** Cause is named from persona confinement configs, owner decides visibility/copy rule, confinement spec records it, and secretary skill states fallback. **Status:** Open.

### p-vyzy7isj3z — verdict: open

Landing and releasing stop rebuilding the same code on every machine (`plans/backlog/p-vyzy7isj3z-landing-and-releasing-stop-rebuilding-the-same-code-on-every-machine.md`, P1, `packaging-distribution`).

**Why:** Fresh candidate worktrees rebuilt from scratch, `sccache` stalled parallel builds, and every machine rebuilt releases locally (`cargo build --release --workspace`) rather than downloading a checksum-verified CI release. **Done when:** Landings reuse compiled dependencies without stalls/timeouts, machines download prebuilt releases, and design settles via owner brainstorm after measurements. **Status:** Open (shared land Cargo target landed separately in `261201-1157`; full release-download/build-reuse design remains open).

### p-w26qcthj37 — verdict: open

The Git one-door census scan cannot run inside the seat sandbox (`plans/backlog/p-w26qcthj37-the-git-one-door-census-scan-cannot-run-inside.md`, P2, `git`).

**Why:** Plan `261203-0800` tier-2 phase 8 (`27116c1baa`) fixed the floor verdict key for read-only state roots, while `scripts/git-one-door-scan.mjs --write-census` still fails inside a read-only seat sandbox on addon staging (`.fgos/runtime/git-addon`). **Done when:** Census scan and seed check complete inside a seat sandbox, proven by a live seat run or test. **Status:** Open for the addon-staging remainder.

### p-w7xxmhttze — verdict: open

Move the eval journal onto the record contract (`plans/backlog/p-w7xxmhttze-move-the-eval-journal-onto-the-record-contract.md`, P3, `observe`).

**Why:** `fgos metrics eval record|list` writes `observe.eval.v1` to `.fgos/observe/evals/` outside the v2 record door, preventing joins in `fgos metrics query`. **Done when:** Eval scores write through the record door, old shards migrate, `metrics eval list` reads records, and old writer/contract delete (L10). **Status:** Open L10 debt from `ops-metrics`.

### p-welrqxgcsc — verdict: open

Node `detectTrunk` calls the Git trunk door (`plans/backlog/p-welrqxgcsc-node-detecttrunk-calls-the-git-trunk-door.md`, P3, `git`).

**Why:** `src/runner/worktree.mjs` `detectTrunk` keeps its own branch-priority rule alongside the Git component's `resolve_trunk`. **Done when:** `detectTrunk` and callers read `resolveTrunk` through the Git addon door and the Node rule is deleted (S6/S7 runner migration). **Status:** Open.

### p-wgbzcazoak — verdict: open

Fold `fgos ask`, Workflow gates, and the five-part checker into the owner-question store (`plans/backlog/p-wgbzcazoak-fold-fgos-ask-workflow-gates-and-the-five-part.md`, P2, `questions`).

**Why:** `fgos ask` (`bin/fgos.mjs:1631`), Workflow gates (`src/workflow/case-projection.mjs:283`), and `src/state/decision-question.mjs` remain outside `fgos questions` while the Work layer is on hold. **Done when:** `fgos ask` and Workflow gates write/answer through `fgos questions`, `decision-question.mjs` and `work-questions` delete (L10), and tests pass. **Status:** Open; waits on Work layer resumption.

### p-whvn2fgyep — verdict: open

Measure and fix mailbox delivery latency and reliability (`plans/backlog/p-whvn2fgyep-measure-and-fix-mailbox-delivery-latency-and.md`, P2, `agent-mailbox`).

**Why:** Owner observed delivery delays and unreliability; Observe evidence per delivery mechanism has not been analyzed yet. **Done when:** Latency and loss per delivery means are measured from Observe data, causes proven, fix backed by an owning proof, and post-fix metrics reported. **Status:** Open.

### p-wrohrsasnp — verdict: open

Verification and eval system for the fgOS harness (`plans/backlog/p-wrohrsasnp-verification-and-eval-system-for-the-fgos-harness-discuss-how-to-apply-it-and-where-it-fits-owner-request-2026-12-01.md`, P2, `unplaced`).

**Why:** Owner requested a shaper discussion on applying verification/eval to harness behavior (heads, routing, land, release, skills, rules). **Done when:** A settled discussion defines what is evaluated, at which layer, with what proof/measure, and hands off acceptance criteria (`261201-2353-verification-eval-engine` exists as draft). **Status:** Open; tracks `261201-2353`.

### p-wwegrs5c6e — verdict: open

Flake: `"two heads in two sandboxes share one record"` in `test/scripts/mailbox-live-confined.test.mjs` (`plans/backlog/p-wwegrs5c6e-flake-two-heads-in-two-sandboxes-share-one.md`, P2, `agent-mailbox`).

**Why:** Failed in CI PR run `43736170525` (`actual null`) in a frozen V7n measurement file. **Done when:** Cause is proven, fix aligns with V7n re-measure, and test passes repeatedly under CI load. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-03-confined-mailbox-interrupt.md`; unlanded at `base`.

### p-wyxefmikmt — verdict: open

Ingest OpenTelemetry (OTLP) from agent CLIs (`plans/backlog/p-wyxefmikmt-ingest-opentelemetry-otlp-from-agent-clis.md`, P3, `observe`).

**Why:** Claude Code and Codex can export OTLP usage, whereas Observe currently reads interactive head usage only from transcripts. **Done when:** Survey identifies exports, a fail-open ingestion path maps `gen_ai.*` metrics/events through the write door without linking an OTel SDK/collector. **Status:** Open.

### p-x27xexadzk — verdict: open

When a lane frees, the supervisor does not open the next step's planner from the standing order by itself (`plans/backlog/p-x27xexadzk-when-a-lane-frees-the-supervisor-does-not-open-the-next-step-s-planner-from-the-standing-order-by-itself.md`, P1, `supervision`).

**Why:** Nothing reads `plans/standing-orders.md` on `plan-done` / lane-free to launch the next step's planner automatically. **Done when:** On plan-done/lane-free, supervisor reads the newest standing order and starts the next unplanned planner (up to two lanes) without human push. **Status:** Open.

### p-x4qeqdvfl5 — verdict: open

A confined worker still reaches abstract unix sockets and localhost services (`plans/backlog/p-x4qeqdvfl5-a-confined-worker-still-reaches-abstract-unix.md`, P2, `agent-confinement`).

**Why:** `bwrap` shares the host network namespace, allowing confined workers to reach `@/tmp/.X11-unix/*`, localhost services (`mdview`, `skillstation`), and open egress (`council-261104-1854-harden-t5-arbitration.md` A6). **Done when:** Policies without arbitrary egress run in an isolated network namespace allowing only provider endpoints, proven by a bwrap worker test. **Status:** Open.

### p-xd3yfovkgm — verdict: open

Agents often fail with `Error: No such tool available: bash. Tool names are case-sensitive: call Bash instead.` (`plans/backlog/p-xd3yfovkgm-agents-often-fail-with-error-no-such-tool.md`, P2, `unplaced`).

**Why:** Sessions invoke lowercase `bash`, wasting turns; offending model/seat/prompt/skill source and frequency are unmeasured. **Done when:** Cause is proven from logs, source spelling or single-door mapping is fixed, and before/after error rates are measured. **Status:** Open.

### p-xdgjxoqluw — verdict: open

Small corrections to the supervisor design (`plans/backlog/p-xdgjxoqluw-small-corrections-to-the-supervisor-design.md`, P2, `supervision`).

**Why:** Five tracked fixes from `supervisor-review` §7 T0: F1 (`land-conflict-aborted` merge vs rebase), F2 (`core/agents/supervisor.yaml`), F3 (spec header/status), F4 (`event-store-end-trigger` fault on success), G7 (enabling watcher waking supervisor). **Done when:** F1–F4 and G7 are fixed and tested. **Status:** Open; requires verifying each of F1–F4 and G7 against current main.

### p-xnycgqbmkn — verdict: open

Triage the 298 open frozen Work items through the new item store (reopens `p-jxwb7vi6a3`) (`plans/backlog/p-xnycgqbmkn-triage-the-298-open-frozen-work-items-through-the-new-item-store-reopens-p-jxwb7vi6a3.md`, P2, `work-state`).

**Why:** `p-jxwb7vi6a3` closed in a batch without meeting its Done-when; 298 open frozen Work items (`todo` 166, `blocked` 114, `doing` 10, `awaiting-approval` 4, other 4) remain untriaged (`ds-3in4yb5thk`). **Done when:** Frozen open items are imported into the new item store as parked, triaged, and uncertain items resolved by the owner. **Status:** Open; depends on the new item store from `ds-3in4yb5thk`.

### p-xpc327btjz — verdict: open

The Work arms and the Work REST and MCP argv still hold their own logic in `bin/fgos.mjs` (`plans/backlog/p-xpc327btjz-the-work-arms-and-the-work-rest-and-mcp-argv.md`, P3, `host-surface`).

**Why:** Work verbs (`return`, `take`, `pick`, `add`/`submit`, `ask`/`answer`, `cleanup`, `goal`) decide inline in `bin/fgos.mjs`, and `src/verbs/state/edit.mjs:41,48` holds a node hint (T9 close debt, decision 78). **Done when:** Each Work verb calls a single use-case function with unit proofs (`return` unified). **Status:** Open; deferred with Work layer.

### p-xtgvunuvxy — verdict: open

Clean `architecture-map.md` and `component-boundary.md` (`plans/backlog/p-xtgvunuvxy-clean-architecture-map-and-component-boundary-by-cas-d26.md`, P2, `component-authority`).

**Why:** `docs/platform/component-boundary.md` (~1249 lines, 79 incoming links) duplicates content owned by component/contract ledgers, and `architecture-map.md` needs the `ds-zfqskcns7j` layout and one-line `summary` fields. **Done when:** Both docs reflect the new layout/deduplication, every row has `summary`, and all 79 links resolve. **Status:** Open; depends on `summary` field from `261127-1247-component-authority-layerings`.

### p-xwlnza4fsz — verdict: open

277 backlog items are not reconciled, so the backlog reconciliation check stays red on main (`plans/backlog/p-xwlnza4fsz-277-backlog-items-are-not-reconciled-and-keep-main-red.md`, P1, `supervision`).

**Why:** `scripts/check-backlog-reconciliation.mjs` failed on main (`226` problems at `base`: `211` unreconciled `proposed` rows + `15` closed/dropped rows still carrying active `###` headings), and owner answer `q-tvhmli3fns` kept the rule unweakened. **Done when:** Every `proposed` row is reconciled under the existing rule and `node scripts/check-backlog-reconciliation.mjs` exits 0 on main. **Status:** Being reconciled in `plans/261208-1033-full-gate-green-under-load/phase-09-backlog-reconciliation.md`; stays `proposed` until phase 10 / plan completion lands it on main.

### p-xz3rns7o52 — verdict: open

Backlog-to-ready pipeline as an independent, domain-agnostic workflow (`plans/backlog/p-xz3rns7o52-backlog-to-ready-pipeline-as-a-domain-agnostic-workflow.md`, P1, `workflow`).

**Why:** Portfolio backlog rows without discussions/plans never advance on their own; Work's clarify/discover/plan/triage stages should be extracted into a domain-agnostic workflow (`ds-ipvis4jkpc` §3 row 3). **Done when:** A settled discussion for this pipeline is handed to a planner. **Status:** Open.

### p-xzc4voe4zh — verdict: open

`test/runner/loop.test.mjs` runs 490 s of its 600 s file limit even alone (`plans/backlog/p-xzc4voe4zh-test-runner-loop-test-mjs-runs-490-s-of-its-600.md`, P2, `runner`).

**Why:** Reopened 2026-12-08 after `261205-1653` closed only the toolchain half: `loop.test.mjs` still timed out / was SIGKILLed at 603 s under release concurrency 6 (`c-3840904-1796662049165`). **Done when:** `loop.test.mjs` is split/cut so each file runs alone well under half the 600 s limit with no weakened proof. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-01-loop-test-split.md`; unlanded at `base`.

### p-yb3bs5bfdc — verdict: open

fgOS hooks fail open in `agy` when the account wrapper sets `HOME`: the shim looks for the active release under the account home (`plans/backlog/p-yb3bs5bfdc-fgos-hooks-fail-open-in-agy-when-the-account-wrapper-sets-home-the-shim-looks-for-the-active-release-under-the-account-home.md`, P1, `packaging-distribution`).

**Why:** `packages/distribution/rust/src/shim.rs` and `src/util/host-bin-path.mjs` look under `$HOME/.local/state/fgos/releases/`, failing open when the `agy` account wrapper overrides `HOME`. **Done when:** Release resolution works independently of `HOME` when project activation names the release, proven by an owning test and live `agy` PreToolUse hook check. **Status:** Open.

### p-ychq22hffn — verdict: open

Event store: prove the non-Linux platforms for spec §23.2 items 9 and 10 (`windows-x64` addon, APFS, NTFS, WSL2 power loss) (`plans/backlog/p-ychq22hffn-event-store-prove-the-non-linux-platforms-for-spec-23-2-items-9-and-10-windows-x64-addon-apfs-ntfs-wsl2-power-loss.md`, P3, `event-store`).

**Why:** `docs/platform/event-store/spec.md` §23.2 item 9 lacks a `windows-x64` addon build and item 10 has `power-loss.sh` results only on ext4, while owner confirmed macOS and Windows are in scope (`p-jiiyn2oteu`). **Done when:** Results are recorded for `windows-x64` addon and APFS/NTFS/WSL2 power-loss and cited in §23.2. **Status:** Open; waits on non-Linux hosts/CI legs.

### p-yd5xulzrqm — verdict: open

Main checkout housekeeping: move `permissions.allow` out of tracked `.claude/settings.json` into `settings.local.json`, then restore `.fgos/distribution.json` (`plans/backlog/p-yd5xulzrqm-main-checkout-settings-and-pin-housekeeping.md`, P2, `unplaced`).

**Why:** Dirty tracked files in the main checkout block lands (`writes-to-main`); requires shell execution in the main checkout once the active release catches up (`261129-0800-landing-load-dirty-main`; undone repeatedly by `p-b74au44z64`). **Done when:** `permissions.allow` lives in `.claude/settings.local.json` and `git restore` leaves both tracked files clean in main. **Status:** Open owner shell housekeeping.

### p-yiowsownsw — verdict: open

`fgos git recover`, a planner's discussion claim, and `backlog add` wait for the merge slot instead of refusing `merge-slot-busy` within seconds (`plans/backlog/p-yiowsownsw-fgos-git-recover-a-planner-s-discussion-claim-and-backlog-add-wait-for-the-merge-slot-instead-of-refusing-merge-slot-busy-within-seconds.md`, P1, `git`).

**Why:** `fgos land` waits up to `BUSY_CEILING_MS`, whereas `git recover`, discussion claims, and `backlog add` fail within seconds under back-to-back landings. **Done when:** All three wait up to the same busy ceiling and each has an owning test proving execution after slot release. **Status:** Open.

### p-yold5al67r — verdict: open

The same plan can run on two machines at once and produce two divergent implementations (`plans/backlog/p-yold5al67r-the-same-plan-can-run-on-two-machines-at-once-and-produce-two-divergent-implementations-supervision-priority-high.md`, P1, `supervision`).

**Why:** Plan `261205-1709` ran concurrently on `fg-server2` and `fg-server`, producing divergent branches (`a3` vs `w1`). **Done when:** Starting a plan fails naming the other machine when its branch or lead already exists on `origin`. **Status:** Open (explicit non-goal of `261208-1033-full-gate-green-under-load`).

### p-yrhsr6wf7v — verdict: open

Render the fixed part of each agent start context to a digest-named file and inject it at start; long situational rules load by path (`plans/backlog/p-yrhsr6wf7v-render-the-fixed-part-of-each-agent-start-context-to-a-file-and-inject-it.md`, P1, `agent-start-context`).

**Why:** Each head start re-runs `fgos internal start-context compose` (~14–15 KB) with rarely used rules inline (`p-oisgk74z6a`). **Done when:** Discussion measures compose time, tokens, cache hits, and rule usage; chosen design keeps inline safety/authority rules inline and digest-checks rendered files from `core/instructions/`. **Status:** Open; needs shaper discussion.

### p-z5cxep5x6h — verdict: open

The `session type` confirm proof runs on a static fake screen (`plans/backlog/p-z5cxep5x6h-session-type-confirm-proof-on-a-live-screen-change.md`, P3, `unplaced`).

**Why:** `supervision_verbs` wiring proof checks a static fake screen (`brief_echoed`) rather than observing a draft-to-submitted screen transition (`plans/261128-0942-session-type-submits-enter/reports/closing.md`, debt 6). **Done when:** An automated test watches a live screen transition from draft to submitted. **Status:** Open.

### p-ze62ygxmgw — verdict: open

Three branches hold finished documents that never reached main, and 88 branches count as unmerged although most are not (`plans/backlog/p-ze62ygxmgw-three-branches-hold-finished-documents-that.md`, P2, `unplaced`).

**Why:** `research/rust-verb-migration`, `research/three-layer-vision-gap`, and `mail/frame-reword-remeasure-plan` hold unlanded docs, and 88 `git branch --no-merged` branches need per-branch verdicts before owner-approved cleanup. **Done when:** Three docs land on main, all unmerged branches are classified in a table, and only owner-approved groups are deleted. **Status:** Open.

### p-zeudjtunww — verdict: open

A branch built on one machine reaches land not ready: it needs merge main, census regeneration, and `cargo fmt` (`plans/backlog/p-zeudjtunww-a-branch-built-on-one-machine-reaches-land-not-ready-it-needs-merge-main-census-regeneration-and-cargo-fmt-land-priority-high.md`, P1, `unplaced`).

**Why:** Branches from `fg-server` repeatedly conflicted on `mutation-census.v1.json` or failed `cargo fmt --all --check` at land time. **Done when:** The lead's close step runs `cargo fmt`, census/regeneration, merge main, and land gates locally before pushing. **Status:** Assigned to `plans/261208-1033-full-gate-green-under-load/phase-08-lead-close-step.md`; unlanded at `base`.

### p-zhjqb4sxfk — verdict: open

Where `"a team under a lead per task type"` was settled is not found; today a lead leads one plan, not one task type (`plans/backlog/p-zhjqb4sxfk-where-a-team-under-a-lead-per-task-type-was.md`, P2, `workflow`).

**Why:** Workflow specs settle persona/skills/workflow and per-plan leads (`core/agents/lead.yaml`), with no record for per-task-type teams. **Done when:** Either the prior decision is located and cited, or the owner settles it into the workflow spec's decision history (no code built here). **Status:** Open.

### p-zoy4wbg5xx — verdict: open

`fgos init --dir $HOME`, or a `HOME` that is itself a Git repository, creates `$HOME/.fgos` (`plans/backlog/p-zoy4wbg5xx-fgos-init-dir-home-or-a-home-that-is-itself-a.md`, P3, `packaging-distribution`).

**Why:** `fgos uninstall` refuses `/`, `$HOME`, and ancestors, whereas `fgos init` still permits `$HOME` and creates `$HOME/.fgos`. **Done when:** Owner decides whether `fgos init` refuses `/` and `$HOME` (exit 2) or documents/tests it as intended. **Status:** Open awaiting owner decision.

### p-zsy3fmbcpd — verdict: open

Work and the Event Store refuse on macOS (`plans/backlog/p-zsy3fmbcpd-work-and-the-event-store-refuse-on-macos.md`, P2, `event-store`).

**Why:** `src/event-store/native.mjs` and the Event Store guard refuse macOS (`event-store-unsupported-platform`); enabling it requires `F_FULLFSYNC`, darwin lock semantics, `macos-latest` CI, and a real-Mac power-loss proof. **Done when:** macOS Event Store and Work verbs run, CI tests pass on `macos-latest`, and real-Mac power-loss proof is recorded. **Status:** Open.

### p-zyxiffe2kh — verdict: open

The login-copies fix strands copies of a renamed or disabled account (`plans/backlog/p-zyxiffe2kh-the-login-copies-fix-strands-copies-of-a.md`, P3, `execution-core`).

**Why:** `fgos doctor --fix` (`credential-copies-retained`) checked retained copies only against current account inventory, stranding pending copies under renamed providers (`openai-codex`). **Done when:** The fix cleans copies for absent/disabled providers/accounts, proven by a provider-rename test. **Status:** Open.

### wf-coding-cutover — verdict: open

Coding cutover của Workflow case (`plans/backlog/wf-coding-cutover-coding-cutover-c-a-workflow-case-spec-workflow.md`, P2, `workflow`).

**Why:** Spec `workflow.md` R2/N12 requires coding Work units to name case + activity, gating at `validateApprove`, and deleting the Work step FSM, lifecycle section of `domains/coding/workflows/feature.yaml`, `fgos workflow operations --step`, and `work-step-vocabulary` in one change (L10). **Done when:** Coding runs on the case ledger with a single source of progress truth and the FSM/operations door removed. **Status:** Open.

### wf-nested-frame-refund — verdict: open

Trả phần frame chưa dùng của case con về case cha khi case con đóng (`plans/backlog/wf-nested-frame-refund-tr-ph-n-frame-ch-a-d-ng-c-a-case-con-v-case-cha.md`, P2, `workflow`).

**Why:** `reserveParentFrame` (`src/workflow/case-frame.mjs`) reserves the child's entire frame up front and only refunds on open failure (`refundParentFrame`), losing unused frame budget when a child closes cleanly (deferred by owner 2026-10-20 until a real nested case hits frame exhaustion). **Done when:** On `case.closed`, unused frame budget refunds idempotently to the parent case ledger under `advance`. **Status:** Open; deferred.

### wf-physical-rename — verdict: open

F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã land (`plans/backlog/wf-physical-rename-f13-i-t-n-v-t-l-theo-m-t-b-c-l10-ri-ng-fgos.md`, P2, `runner`).

**Why:** Per D-ADR0073, physical ids and directories (`wf-run-…`→`case-…`, `.fgos/workflow-runs/`→`.fgos/cases/`, `unit-run-…`→`unit-…`, `attempt`→`run` in Run Supervisor, plus `fgos-runner`/`src/runner/**`) must be renamed in one L10 pass with ledger/record migration without changing CLI verbs. **Done when:** "runner" is unambiguous and all callers/records migrate in one sweep. **Status:** Open.

### wf-reopen-watch-measurements — verdict: open

Đo các tín hiệu mở lại ở `workflow.md` mục 14 chưa có số (`plans/backlog/wf-reopen-watch-measurements-o-c-c-t-n-hi-u-m-l-i-workflow-md-m-c-14-ch-a-c.md`, P2, `workflow`).

**Why:** Counts from real runs are missing for `playbook-case-admits-via-proposer-only` (N17), `nested-write-from-confined-worker` (R1/F16), `consent-stale`, and `seat-launch-ceiling`. **Done when:** Real-run counts are recorded so the owner can decide whether to keep or reopen Shape C and relay F16. **Status:** Open.

## What this leaves for a person

1. **From 2026-08-08 (`tsk-3vv`)**: 3 retained rows (`STR70a`, `p-810b034e`, `p-73d99989`) have `verdict: resolved` while still marked `status: proposed` under `plans/backlog/`, and 2 retained rows (`p-09351985`, `p-2a39f940`) are `partial` with a clear remaining half.
2. **From 2026-12-08 (`p-xwlnza4fsz`)**: `p-3s3x2sjk7e` is `stale` (`test/direct/merge-gate.test.mjs:375` updated in `fa5fe80ec3`, pending confirmation/close in `plans/261208-1033-full-gate-green-under-load/phase-10-integrate-and-close.md`). The remaining 210 newly reconciled rows are `open` (including rows bound to `plans/261208-1033-full-gate-green-under-load`, deferred/cross-OS rows, and rows with partial commits whose full Done-when requires code/live verification or owner judgment).
3. **Rule constraint**: `scripts/check-backlog-reconciliation.mjs` requires any `resolved` or `partial` verdict to cite both a `tsk-*` fgOS item id and a `path:line` with extension `.mjs/.js/.cjs/.ts/.md/.json/.sh/.yml/.yaml`. Post-`tsk` backlog rows completed via `plans/` without a `tsk-*` item therefore remain `open` here until their `plans/backlog/*.md` status is closed by the owning plan/land.
