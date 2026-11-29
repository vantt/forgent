---
id: ds-ikrebviq4h
title: "Landing load and a dirty main checkout"
status: settled
source:
  - p-oq4hnkqyai
  - p-6sd4fslxv7
  - p-l57a7tjhu7
  - p-l54vuzupa5
created: 2026-11-28
---

discussion: settled

## Hand-off {#handoff}

**To:** a planner, as one new plan (owner answer A, 2026-11-28). Source: this discussion; backlog rows p-oq4hnkqyai,
p-l54vuzupa5, and the new row for local edits to tracked main-checkout files (O2, opened by the secretary).

**Outcome.** Lands no longer stall on leftovers of earlier lands and no host session has to step in: the land door
settles, rolls back or frees its own leftovers on its normal path; catch-up refuses before main's ref moves, never
after; the main checkout needs no local edit to tracked files; the test helper keeps one mutation checkout.
`fgos git recover` remains only for a case still ambiguous after the door has looked (remote unreachable).

**Constraints.** No new verb, door or doctor repair (L10, RUL104, install-setup-doctor gate: repair on the
component's own path). Reuse existing proofs: a read of the remote target ref (never a re-push; git spec "no blind
re-effect"), Identity's `session_proven_dead` as `recover` uses it, the worktree door for removal. A live writer's
chain is never touched. A follow-on land never fails because a best-effort free failed. One owning proof per
behaviour at the lowest layer (design principle 8). Items 1-4 share `packages/git/rust/src/land.rs` and
`packages/supervision/rust/src/land.rs`: do not run them as parallel phases on those files; items 5-6 are disjoint.
The `upgrade --from` change updates `docs/platform/packaging-distribution/spec.md` (line ~755) in the same change.

**Non-goals.** Commit volume on main (done: plan 261128-0105, rule writes-to-main); untracked files in the main
checkout; reaping cargo targets outside worktrees (p-ces4w7vbsi); build-once land gates (ds-e6j4mqobei); the
machine-specific `statusLine` path in tracked `.claude/settings.json`; squash lands keeping their worktree.

**Acceptance criteria** (marks approved by the owner, answer A):

1. **[core]** A branch land and a paths land whose push answers unknown each settle as delivered when the remote
   holds the candidate, and roll back (abandon + settle; `undo_commit`) when it does not; only an unreachable remote
   leaves `fgos git recover`. (§7 `#task-unknown-push-settles`, D1)
2. **[core]** Catch-up, holding the merge slot, settles a pending Land chain whose writer Identity proves dead and
   then lands; a live writer's pending chain still refuses with its code. (`#task-dead-writer-pending-settled`, D2)
3. **[core]** First, an unconfined `fgos git status --json` read classifies why the 15 retained chains in
   `.fgos/runtime/git-candidates` were kept (F18). Then a delivered land whose candidate free was deferred is freed
   by a later land on its normal path; a fixture shows the retained count back to zero after the next land.
   (`#task-deferred-frees-retried`, D3)
4. **[core]** A locally edited tracked `.fgos/` file (e.g. `.fgos/config.yaml`) that incoming commits change refuses
   `main-checkout-dirty-overlap` with main's ref unmoved; untracked store bytes under `.fgos/` still never refuse.
   F11 is reproduced in the owning test before the fix. (`#task-gate-tracked-fgos`, D4)
5. **[core]** `fgctl upgrade --from <local build>` leaves `.fgos/distribution.json` unchanged and records the local
   release in activation, as `--override-pin` does; an upgrade without `--from` still writes the pin.
   (`#task-no-local-tracked-edits`, D5)
6. **[debt-ok]** After two full runs from two worktrees there is one mutation checkout, outside every worktree's
   cargo target (or none, removed at run end). (`#task-one-mutation-checkout`, D6)

**Host steps (not code, for the plan's Unattended run section).** Move the local `permissions.allow` block of the
main checkout's `.claude/settings.json` into the ignored `.claude/settings.local.json`, and restore or land the
digest-only pin in `.fgos/distribution.json` once criterion 5 lands. The planner names the executor via `fgos can-i`.

**Portfolio actions for the secretary (O2).** Close p-6sd4fslxv7 (fixed by `49c4081c54`) and p-l57a7tjhu7 (fixed by
`9d8e1c2412`, `27ca79a371`) as done; open one row "no local edit to tracked main-checkout files" pointing here.

**Open points.** None block the plan. F11 (inferred) and F18 (cause of retention) are the first steps of criteria 4
and 3.

## Why open

Owner order (2026-11-28 16:30, priority report `plans/reports/secretary-261128-1630-priority-order-autonomy-and-landing.md`, wave 2): this item is blocked because a planner head binds only to an existing discussion. Shape it to a settled hand-off (outcome, constraints, non-goals, acceptance criteria marked core or debt-ok), then raise it settled. Facts are in the source backlog rows.

Three roots named by the seed: the land door leaves a commit and a pending Land when push fails (p-oq4hnkqyai); the main checkout carries local config edits and about 200 untracked files that make fast-forward refuse (keep local config out of tracked paths; no backlog row yet, open one from this discussion); disk growth from worktrees, land chains and mutation checkouts (p-6sd4fslxv7, p-l57a7tjhu7, p-l54vuzupa5).

## 1. Trạng thái hiện tại

Round 1 (2026-11-28, shaper head): scouted all three roots against current main `44f472f352`. The picture is
different from the seed in four places (details in §3):

- **Push failure** is half fixed. A clean push rejection and a refusal before sending are now undone by themselves;
  an *unknown* push outcome, a failed publish, or a writer killed mid-land still leave a commit or a pending Land
  for `fgos git recover`, by design.
- **Dirty main** refuses for a narrower reason than "dirty files": the catch-up gate skips every `.fgos/` path, so a
  locally edited tracked `.fgos/` file that incoming commits also change passes the gate and then fails `read-tree`
  as `checkout-recovery-required` *after* main's ref has moved (inferred from code, not reproduced). Untracked files
  and dirty files the move does not touch never refuse.
- **Disk:** two of the three rows are already fixed in code but still say `proposed` (landed-worktree removal
  `49c4081c54`; dead-writer chain freeing `9d8e1c2412`, `27ca79a371`). Yet `.fgos/runtime/git-candidates` holds
  35G in 15 new chains (2026-11-25..28): a delivered land frees its candidate only best-effort, and a deferred free
  waits for a manual `recover` nobody runs. The mutation checkout row is still true (13G, one copy today).
- **Landing load from commit volume** is already handled by plan 261128-0105 (backlog index generated, done) and
  rule writes-to-main; it is a non-goal here.

Round 2 (2026-11-28, owner in the shaper session): owner answered **A** to q-hwp7c4zlxo: approve the shape and the
§7 marks as proposed, and hand off to a planner. The shape held from round 1 to round 2 unrevised, so D1-D6 are
minted (§4). **Settled**; hand-off block at the top. q-hwp7c4zlxo was cancelled in the store because the answer came
in chat (reason recorded there).

## 2. Mục tiêu & đề bài

Lands on main must stop stalling on leftovers of earlier lands, and the main checkout must stop refusing fast-forward
because of local edits, so that heads land without a host session stepping in (product priority 1 ship faster, 2
release humans; secretary wave 2). Today three kinds of leftover stop or slow lands: a land that cannot tell whether
its push reached the remote leaves a pending Land or an unpushed commit, and every later land refuses until a host
session runs `fgos git recover`; a tracked file in the main checkout edited locally (today `.claude/settings.json`,
`.fgos/distribution.json`; often `.fgos/config.yaml`) can make catch-up fail half-way; and disk fills from land
candidates that are never freed and from a 7-13G mutation checkout per cargo target, which on 2026-11-22 ended in
ENOSPC lands. The outcome is a land door that settles, rolls back or frees its own leftovers using proofs the git
component already has (remote query, Identity's dead-writer proof), a catch-up gate that refuses *before* moving the
ref, a main checkout that needs no local edit to tracked files, and a test helper that keeps one mutation checkout.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|-------|-------|-----------------|
| F1 | Branch land order: gates → `push_candidate` → `publish_land` (fast-forward local main) | clear | `packages/supervision/rust/src/land.rs:1403-1544`, `:2140-2165` |
| F2 | Clean push rejection: attempt abandoned and settled by itself | clear (fixed) | land.rs `:1365-1377`; `abandon()` `:1249` |
| F3 | Unknown push outcome or failed publish: `unsettled()` drops the session unsettled, `retryable=false`, "run `fgos git recover`" | clear (still open) | land.rs `:1383-1399`, `:1509`, `:1524`; refusal `land-remote-outcome-unknown` `:2160-2163` |
| F4 | Any push answer the door cannot classify, incl. 300 s timeout, becomes `RemoteOutcomeUnknown` | clear | `packages/git/rust/src/publication.rs:207,223,1083,1793` |
| F5 | Paths land: commit on local main then push; refused push is undone (`undo_commit`); unknown outcome keeps the commit | clear | land.rs `:2753-2814`, `:2787-2795`; commit `5e6a5cac4b` (11-27) |
| F6 | Catch-up pushes local-ahead commits only when all came from the main checkout's own retained ScopedCommit chain and the caller holds the merge slot; else `land-target-ahead` | clear | land.rs `:732-857`; `0b9e46f346`, `37e4ee7197`; git spec `docs/platform/git/spec.md:198` |
| F7 | `recover` already settles a dead writer's pending chains and frees its finished chains, on Identity's `session_proven_dead` proof; a live writer's chain is kept | clear | `27ca79a371`, `9d8e1c2412`; `packages/git/rust/src/incidents.rs:481-627`; tests `packages/git/rust/tests/incidents.rs:262,275,288` |
| F8 | The 2026-11-23 incidents' likely cause is an OOM-killed writer (unproven) | provisional | `plans/reports/supervisor-261123-1050-land-stranded-local-main-recovered.md` (main checkout) |
| F9 | Catch-up dirty gate: refuses `main-checkout-dirty-overlap` only for a dirty path the move changes (or the footprint); **skips every `.fgos/` path** (`is_store_path`) | clear | `packages/git/rust/src/land.rs:340-366`; `scoped_commit.rs:371` |
| F10 | `checkout-recovery-required` is raised when `read-tree -m -u` fails after the ref compare-and-swap moved main | clear | git land.rs `:1400-1431`; stat-dirty case fixed by `update-index --refresh` `09953b9496` (11-27) |
| F11 | A dirty tracked `.fgos/` file changed upstream → passes gate → read-tree refuses → main moved, checkout behind | inferred, not reproduced | F9 + F10; `.fgos/config.yaml` changes upstream often (`21acb9ee18`, 11-28) |
| F12 | Main checkout today: dirty `.claude/settings.json` (+22 lines `permissions.allow`), `.fgos/distribution.json` (digest-only pin, `releaseVersion: null`); 226 untracked (202 under `plans/reports/`) | clear | `git -C /home/vantt/projects/forgent status` 2026-11-28 |
| F13 | The pin edit is what `fgctl upgrade --from <local build>` writes; `--override-pin` already records in `activation.json` without touching the pin | clear | `packages/distribution/rust/src/init.rs:1632-1647,1800`; `docs/platform/packaging-distribution/spec.md:755-756` |
| F14 | No fgos code writes `permissions.allow` into `.claude/settings.json`; `.claude/settings.local.json` is already gitignored | clear (writer inferred: a person or a skill) | `.gitignore` `/.claude/*` with `!/.claude/settings.json` |
| F15 | Landed-branch worktree is removed by the land door through the worktree door; kept ones named with a code | clear (fixed; row still `proposed`) | `49c4081c54`; supervision land.rs `:1175`, `:1195`; wiring `apps/fgos/src/wiring/supervision.rs:2811-2845` |
| F16 | A delivered land frees its candidate best-effort (`let _ = acknowledge_land`); a deferred free stays for `recover` | clear | supervision land.rs `:1234-1246` |
| F17 | `git-candidates` = 35G, 15 `land-*` chains dated 11-25..28 | clear (measured) | `du -sh /home/vantt/projects/forgent/.fgos/runtime/git-candidates`, 2026-11-28 |
| F18 | Why those 15 are retained (deferred free vs unsettled vs live) | **open — first plan step** | `fgos git status` refused in the confined scout (EROFS); needs an unconfined read |
| F19 | Mutation checkout lives at `$CARGO_TARGET_DIR/mutation-checkout`, "kept warm", never removed; one copy per target dir | clear (still true) | `scripts/test-select-mutate.mjs:165-171`; 13G at `/home/vantt/projects/forgent/target/mutation-checkout` |
| F20 | Root disk 92% (36G free); worktrees 172G in 101 entries | clear (measured) | `df -h /`, 2026-11-28 |
| F21 | Commit volume on main (backlog row per commit) | done elsewhere | plan 261128-0105 (done), rule writes-to-main |
| O1 | Owner approval of the shape (§6) and of the core/debt-ok marks (§7) | **settled — A (D1-D6)** | Marks are the owner's per rule ready-plan-runs-unattended |
| O2 | Backlog bookkeeping: close p-6sd4fslxv7 and p-l57a7tjhu7 as done (cite F15, F7); open a row for "no local edit to tracked main-checkout files" | for the secretary (in hand-off) | A shaper never writes `plans/backlog.md` |

## 4. Quyết định đã chốt

| D-ID | Decision | Rounds held | Source |
|------|----------|-------------|--------|
| D1 | An unknown push outcome is settled by one read of the remote target ref: delivered if it holds the candidate, rolled back if not; only an unreachable remote leaves `recover` | 1-2 | §6.1; owner A |
| D2 | Catch-up settles a dead writer's pending Land with `recover`'s Identity proof; a live writer's chain still refuses | 1-2 | §6.2; owner A |
| D3 | A later land retries deferred candidate frees (own or proven-dead writer), best-effort; the cause of today's 15 retained chains is classified first | 1-2 | §6.3; owner A |
| D4 | The catch-up dirty gate checks tracked `.fgos/` files the move changes and refuses before the ref moves; untracked store bytes stay skipped | 1-2 | §6.4; owner A |
| D5 | `fgctl upgrade --from <local>` records the release in activation and leaves the tracked pin unchanged; local Claude permissions live in the ignored `settings.local.json` | 1-2 | §6.5; owner A (pin item core, not debt-ok) |
| D6 | One mutation checkout outside every worktree target; criterion marked debt-ok | 1-2 | §6.6; owner A |

## 5. Q&A log

- 2026-11-28 ~19:30 — Round 1, shaper. Seed read from the main checkout (untracked there; copied into this
  worktree). Two read-only scouts (land/dirty-main, disk) plus own spot checks of `packages/git/rust/src/land.rs:340-366,1400-1431`,
  `packages/supervision/rust/src/land.rs:1234-1270,1383-1399`, `scripts/test-select-mutate.mjs:165-171`,
  `git-candidates` listing. Findings F1-F21. `fgos authority locate` returned only weak meaning matches; owners
  taken from the area specs: git (`docs/platform/git/spec.md`), supervision (`docs/platform/supervision/spec.md`),
  packaging-distribution (`docs/platform/packaging-distribution/spec.md`). No new component or decision kind.
  Asked q-hwp7c4zlxo (approve shape + marks; A/B/C, recommended A).
- 2026-11-28 — Round 2, owner (in the shaper session): "A, go ahead and hand off to planner". Recorded as D1-D6;
  q-hwp7c4zlxo cancelled in the store with that reason; discussion settled.

## 6. Thiết kế đã chốt {#design}

*Settled 2026-11-28 (owner answer A; D1-D6).*

**One idea:** the land door finishes or undoes its own leftovers on its normal path, using proofs the git
component already owns; `fgos git recover` remains for what is still ambiguous after the door has looked. No new
verb, no new door, no doctor repair (L10, RUL104, install-setup-doctor gate: repair on the component's own path).

1. **Unknown push outcome → ask the remote, then settle.** After `RemoteOutcomeUnknown` (or a publish failure after
   a push), the door reads the remote target ref once (a read, not a re-push; git spec "no blind re-effect" holds).
   Remote holds the candidate → treat as delivered: publish locally, settle, free. Remote does not → roll back:
   branch land abandons and settles (as F2); paths land runs `undo_commit` (as F5). Remote unreachable → today's
   `unsettled()` refusal, unchanged.
2. **Dead writer's pending Land → settled by the next land.** Catch-up, holding the merge slot, runs the same
   dead-writer settle `recover` runs (F7) on pending chains whose writer Identity proves dead, then continues. A live
   writer's chain still refuses with its code. This covers the crash/OOM case (F8).
3. **Deferred candidate frees → retried by the next land.** After its own land, the door also frees finished chains
   that a previous land deferred (own writer, or a writer proven dead), best-effort, never failing the land. First
   confirm F18 (why the 15 chains are retained) so the fix hits the real cause.
4. **Catch-up gate refuses before the ref moves.** The dirty check skips only untracked store bytes under `.fgos/`,
   not tracked `.fgos/` files the move changes; such a file refuses `main-checkout-dirty-overlap` before the
   compare-and-swap, never `checkout-recovery-required` after. Reproduce F11 first in the owning test.
5. **No local edit to tracked files in the main checkout.** `fgctl upgrade --from <local build>` records the local
   release in `activation.json`, as `--override-pin` already does, and leaves the tracked pin unchanged; a project
   `upgrade` without `--from` still writes the pin. Project-local Claude permissions live in the ignored
   `.claude/settings.local.json`; moving today's block there is a one-time host step, not code.
6. **One mutation checkout.** `scripts/test-select-mutate.mjs` keeps one copy outside every worktree's target
   (or removes it at run end); a second full run reuses it.

```mermaid
flowchart TD
  L[land] --> C[catch-up]
  C -->|pending chain, writer dead| S2[settle it - 2]
  C -->|tracked dirty file the move changes, incl .fgos| R4[refuse before ref moves - 4]
  C --> P[push candidate]
  P -->|rejected| AB[abandon + settle]
  P -->|unknown| Q[read remote ref - 1]
  Q -->|has candidate| PUB
  Q -->|has not| AB
  Q -->|unreachable| REC[unsettled: fgos git recover]
  P -->|ok| PUB[publish local main]
  PUB --> F[free own candidate + retry deferred frees - 3]
  F --> W[remove landed worktree - done 49c4081c54]
```

## 7. Danh mục hạng mục / task {#tasks}

Marks approved by the owner (answer A). Files 1-4 share `packages/git/rust/src/land.rs` and
`packages/supervision/rust/src/land.rs`, so the planner should not run them as parallel phases on those files;
5 and 6 are disjoint and can run beside them.

### Unknown push outcome settles by reading the remote {#task-unknown-push-settles}
- Goal: §6.1. Rows F3-F5, F8.
- Mark: **[core]**.
- Acceptance: a branch land and a paths land whose push answers unknown each settle as delivered when the remote holds
  the candidate and roll back when it does not; only an unreachable remote leaves `fgos git recover`.
- Draft verify: `cargo test -p fgos-supervision --test land` and `cargo test -p fgos-git --test land_crash_matrix`
  (fixture: push transport that answers unknown after / without updating the remote).

### Next land settles a dead writer's pending Land {#task-dead-writer-pending-settled}
- Goal: §6.2. Rows F6-F8. Reuses `recover`'s settle and Identity's `session_proven_dead`.
- Mark: **[core]**.
- Acceptance: catch-up settles a pending chain of a writer proven dead and lands; a live writer's pending chain still
  refuses with its code.
- Draft verify: `cargo test -p fgos-git --test incidents`, `cargo test -p fgos-supervision --test land`.

### Deferred candidate frees retried; git-candidates stops growing {#task-deferred-frees-retried}
- Goal: §6.3. Rows F16-F18. First step: an unconfined `fgos git status --json` read to classify the 15 chains.
- Mark: **[core]**.
- Acceptance: a delivered land whose candidate free was deferred is freed by a later land on its normal path; a
  fixture shows the retained count back to zero after the next land.
- Draft verify: `cargo test -p fgos-supervision --test land`.

### Catch-up gate checks tracked `.fgos/` files {#task-gate-tracked-fgos}
- Goal: §6.4. Rows F9-F11.
- Mark: **[core]**.
- Acceptance: a locally edited tracked `.fgos/config.yaml` that incoming commits change refuses
  `main-checkout-dirty-overlap` with main's ref unmoved; untracked store bytes under `.fgos/` still never refuse.
- Draft verify: `cargo test -p fgos-supervision --test land` (new case beside
  `a_git_refusal_passes_through_with_its_own_code`, `packages/supervision/rust/tests/land.rs:791`) or
  `cargo test -p fgos-git --test land_push_catch_up`, whichever owns the catch-up gate.

### No local edit to tracked main-checkout files {#task-no-local-tracked-edits}
- Goal: §6.5. Rows F12-F14. Needs a new backlog row (O2).
- Mark: **[core]** for the pin behaviour; the settings.json move is a host step.
- Acceptance: `fgctl upgrade --from <local>` leaves `.fgos/distribution.json` unchanged and records the release in
  activation; the packaging-distribution spec line 755 is updated in the same change.
- Draft verify: `cargo test -p fgos-distribution --test pin_drift` (or the init/upgrade unit tests in `init.rs`).

### One mutation checkout {#task-one-mutation-checkout}
- Goal: §6.6. Row F19 (p-l54vuzupa5).
- Mark: **[debt-ok]** (13G, one copy today; not a land blocker).
- Acceptance: after two full runs from two worktrees there is one mutation checkout, outside every worktree target.
- Draft verify: `node --test test/scripts/test-select-mutate.test.mjs`.

### Non-goals
Commit volume on main (F21, done); untracked files in the main checkout (never refuse, F9); reaping cargo target
directories outside any worktree (p-ces4w7vbsi, P2); build-once land gates (ds-e6j4mqobei); the machine-specific
`statusLine` path in tracked `.claude/settings.json`; squash lands keeping their worktree (by design).
