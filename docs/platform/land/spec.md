# Land Component Specification

```txt
Document type: BA-grade area specification
Audience: Owner, maintainer, implementation agent
Purpose: One authority for committing an accepted change to the trunk: a branch or exact main-checkout paths, merged cleanly onto the current trunk tip, refused when the trunk changed the same paths since the branch's base, and pushed, published and recovered under the merge slot
Design status: Settled by the owner (brainstorm plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md, 2026-12-15) and decided inside that frame by plan 261215-1220-land-trunk-transaction-only
Implementation: crate fgos-land at packages/land/rust, host wiring apps/fgos/src/wiring/land.rs (plan 261215-1220-land-trunk-transaction-only). The legacy door in packages/supervision/rust/src/land.rs, which ran gates and work-item steps, is deleted; its work-item steps are gone from the land path: work-item facts are written to the record, and `fgos backlog print` (apps/fgos/src/wiring/backlog_print.rs) is an ordinary client of this door.
Canonical: Yes for the scope below
Owner: Land component
Source: packages/land/rust (crate fgos-land), apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/land/
Contracts: packages/land/rust/observe-kinds.json (fgos.land.attempt); the verb's flags in apps/fgos/contracts/command-manifest.json and command-routes.json
Provenance: plans/261215-1220-land-trunk-transaction-only/plan.md (2026-12-15); split out of docs/platform/supervision/spec.md
Writer type: Agent draft writer
Canonical for: The land door (`fgos land`), its transaction, the base-overlap refusal, its refusal contract and the land attempt record
Use this when: Changing what `fgos land` checks, commits, pushes or refuses
Do not use this for: When a plan lands and the reaction to a refusal (Supervision), what is verified before a land (the producing domain's doctrine, domains/coding/AGENTS.md for code), what the backlog print writes and checks (Work item, `fgos backlog print`), Git mutation primitives and the merge-slot lock (Git, Holder-lock), the head land frame (Run supervisor)
Last reviewed: 2026-12-16
Related:
- docs/platform/supervision/spec.md
- docs/platform/git/spec.md
- docs/platform/holder-lock/spec.md
- docs/platform/work-state/spec.md
- docs/platform/run-supervisor/spec.md
- docs/platform/write-scope/spec.md
- docs/platform/human-gate/spec.md
- plans/261215-1220-land-trunk-transaction-only/plan.md
```

## 1. Overview and boundaries

`fgos land` does one thing: it commits an accepted change to the trunk safely, in seconds, whatever the change's size.
For a branch it (a) checks that the branch merges cleanly onto the current trunk tip, (b) refuses when commits that
entered the trunk since the branch's base changed a path the branch also changed, to different bytes
(`land-base-overlap`), and (c) under the merge slot pushes, publishes and recovers. For `--paths` it commits exactly
the named main-checkout paths under the merge slot and pushes them. It runs no shell command, reads no backlog,
discussion or rendered file, and writes no work-item record. The one plan it reads is at its consent step: the plan
files the branch changes (the plan-file guard, section 5) and, for a branch that serves a running plan, that plan's
claim and its `plan.md` at the claim base (merge consent, below). For a branch that serves a plan it also reads, on
the remote, the list of branches and the tips of the other branches of that plan (the sibling check, section 3).

Verification (tests, format, regenerate, the plan contract, authority and citation checks) happens before a land, in
the branch's own worktree, by the producing domain's doctrine (for code: `domains/coding/AGENTS.md`, "Pre-land
verification"); the release certifies the trunk. A land trusts its caller's verification and adds the one check
only the trunk can answer: did the trunk move under the same paths.

### Owns
- The land door: commits an accepted change to the trunk through the git and lock ports.
- The base-overlap refusal.
- The land attempt record (`fgos.land.attempt`).

### Must not own
- Work item records and their printed files (owned by Work item: `fgos backlog print` writes them on its own branch and
  lands it through this door as a client, with its own consent, below).
- Plan, backlog and discussion files. The plan-file guards (footprint, host, contract marker, claim lines) are
  supervision's (`fgos_supervision::plan_guard`), asked by the head land frame (`fgos_run_supervisor::head_relay::land`)
  and by this door's consent step for a branch land. Which files are plans is not the door's either: each domain pack
  declares its plan model in its `pack.yaml` (`planModel`: the file glob and the `contract:` id), and a file no shipped
  pack's model covers is not checked at all. The envelope keys the guards read (`status`, `footprint`, `host`, the
  claim lines `lead`, `planner`, `host`, `base`) are the platform's, fixed in `plan_guard`, never a pack's.
- Verification: tests, gates, regenerate, plan contract (owned by the producing domain, coding-domain for code).
- Git mutation primitives and the merge-slot lock (owned by Git and Holder-lock).
- When to land and the reaction to a refusal (owned by Supervision and the lead's doctrine).

## 2. Shared entities

| Entity | Shape | Meaning |
|---|---|---|
| `LandCommand` | `{ branch, paths, footprint, derived, target, message, squash, leave_local_behind }` | One land. `branch` or `paths`, never both. `leave_local_behind` (off by default; only the backlog print sets it, and `fgos land` has no flag for it): a branch land never moves the local target or the main checkout (a local target behind origin refuses `land-target-behind` instead of being fast-forwarded); it ends once origin holds the candidate, releases its session with no publish attempted and answers delivered with the local target behind, so a land killed at any point leaves nothing only its own writer may recover; the next catch-up brings the local side. `footprint`: caller-supplied globs the branch diff must stay inside (no plan is read). `derived`: globs of generated files the caller regenerates, filled by the host from the config key each shipped domain pack names in its manifest (`generatedFiles`; the coding pack names `verify.regenerate.files`), read from the trusted main checkout without starting the pack; a derived path both sides changed does not count as an overlap. No shipped pack or no verified release means no derived file, which only makes the overlap check stricter; an invalid pack manifest refuses the land with the pack's code. |
| `LandPorts` | `{ git, repo, remote, writer, operation_id, writer_is_dead, wait_ms, slot_wait_ms, load_1m, capacity, consent, sibling }` | What the host lends the door. No command runner, no log directory, no backlog index. `consent` is the human gate's in-process `require`, filled by the host for a guarded change (Q8 of the plan; the crate does not depend on the human gate). `sibling` answers whether a branch name serves the same work as the landing branch; the host fills it from `land_plan` for a branch land that serves a plan, and the crate knows no plan. |
| `LandOutcome` | the landed commit, the target, `nothing_to_land`, the attempt's `outsideSteps` (only `sync`, `slot-wait`) and `tailSteps`, the branch deleted or kept, `checkoutWarning`, timings | What one land did. `nothing_to_land` marks a paths land with nothing to commit: the commit is then the target commit that already holds the named files and no path is landed; `fgos land` answers it as `landed: false` with `mainSha` and an empty `landedPaths` (`landed: true` otherwise), exit 0, and records the attempt as `nothing-to-land`. It names transaction steps only: no gate, regenerate, door-file, candidate or target-wait step. `checkoutWarning` means the land is delivered (origin holds the commit) but the local side is behind: the main checkout did not end equal to the commit, or the local target could not be moved or read. It is never a failure of the land, and the attempt record then says `landed-checkout-warning`. |
| `LandRefusal` | `{ code, detail, cleanup_note, retryable, step, at, timed_out }` | Why a land did not commit. `step` is the land step it arose in (`sync`, `prepare`, `commit`, `push`, `publish`; none outside every step), `at` the sub-step of the Git call (`fetch`, `fast-forward main`, ...), `timed_out` the Git command that ran out of time with its prepare, spawn and run times (subcommand and flags, never a value), also appended to `detail`. |
| `LandProgress` | `Fn(phase, attempt)` | Progress callback for the ticket. |
| Land attempt | `fgos.land.attempt` | One record per attempt, with `slotHeldMs`. |

## 3. Flow

Before anything else a land sets aside, through the Git worktree door, the registration a dead writer's
`git worktree add` left half made (still locked `initializing`), without touching its checkout; any other such
registration is refused as before.

**Branch land.** `sync` the target -> resolve the branch -> caller footprint check (caller globs only) -> early
refusals (a dirty main-checkout path written by the branch's own diff that does not already hold the branch's content)
-> **sibling check** (first attempt only, before consent) -> merge the branch onto the tip it read (any conflict
refuses `land-conflict-aborted`) -> **overlap check** -> take the target's merge slot (rank 20) -> prepare (refuses
`land-target-changed` when the tip moved; the attempt restarts from `sync`; refuses `main-checkout-dirty-overlap`,
before the push, when a dirty main-checkout path is one the built candidate writes and does not already hold its content) -> consent (guarded change only) -> push ->
publish -> release the slot -> delete the merged branch (kept, and named, while a worktree has it checked out; a land
removes no worktree, [supervision/spec.md](../supervision/spec.md) "Cleanup at the end of a role"). A lost race loops
to `sync` inside the 15-minute retry budget.

**Sibling check.** Only with the `sibling` port. The land lists the remote's branches in one read-only call, drops the
target and keeps the siblings and the landing branch's own name; with none left it goes on. It fetches the siblings'
tips into `refs/remotes/<remote>/<name>`. A commit is missing when it is a non-merge commit matched, by identity or by
equal patch, on neither the target tip nor the landing branch tip: each commit is judged by itself. The landing
branch's own name is never fetched, because its tracking ref is the lease of `fgos plan-branch-push`: a remote tip this
checkout does not hold is unlanded with its count unknown, a held one is judged like any sibling. Any missing commit
refuses `land-sibling-unlanded` before anything is merged or consent is asked. A list or a fetch that fails refuses with
Git's own code. A branch pushed after the check, or one whose name does not tie it to the plan, is not seen.

**The landing commit and its note.** A branch land always adds one commit to the target: a merge commit, or with
`--squash` a one-parent commit; it never fast-forwards the target to the branch tip, even when it could. Its message is
`land <branch>` (or `--message`), and with `--note <text>` a blank line and then the text, byte for byte, as the body.
The note is data: one argv value from the caller, through the head land frame as well, handed to `git commit-tree` on
stdin; nothing checks or runs it, and it is optional. A head's request socket refuses a note that starts with `--` (it
would read as a flag) and a note on a paths land. Read them with `git log --first-parent main`.

**Overlap check.** `base = merge_base(target, branch)`; when `base` is not the target tip, `moved = changed_paths(base,
target)` and `mine = changed_paths(base, branch)`. A path counts when a moved and a branch path overlap (the write-scope
door, literal prefixes), the blob at the target tip differs from the blob at the branch tip (a squash-landed parent or a
stacked branch carrying the same bytes is not refused), and the path is not covered by `derived`. Renames count as a
delete plus an add. Any counted path refuses `land-base-overlap`; the detail names the paths and up to 20 target commits
that touched them. The check runs on the tip the attempt read, before the slot, so the slot stays short.

**Paths land.** Take the merge slot -> catch the main checkout up to the remote tip -> commit exactly the named paths
(scoped commit, hook-contract check) -> push -> on a rejected push undo the commit and retry from a fresh sync. A client
that must hold the slot across its own work (the work-item checkpoint) uses `with_target_slot` and `land_paths_held`;
a plain paths land is the same two calls, one code path.

**Nothing to land.** A paths land whose named files the trunk already holds succeeds. A plain paths land first looks,
without the slot, and answers at once when all of these hold, read in this order so that a land with a real edit never
reads origin here: no named path is dirty; every named entry matches a tracked file; the local target is what origin
holds (equal to its tracking ref, or else to one read of origin's tip, which a previous paths land leaves necessary); the
local target did not move from before the first of these reads to after the last. It then commits, fetches and pushes
nothing and does no closing work, so earlier candidates wait for the next land that takes the slot. The look only answers
this no-op: any failed or disagreeing read goes on to the slot path, and an entry that is `.fgos` or under it always does,
because the overlap read does not report untracked files there while the commit takes them. The look does not fetch, so
it does not catch the main checkout up when origin moved since the last fetch (`fgos land --catch-up` and the keeper do).
On the slot path, a commit that selects nothing gives the same answer, except that a plain paths land still refuses
`land-paths-empty` when a named entry matches no tracked file. A client holding the slot (`land_paths_held`) is not
asked that: its list may name a file it has just removed. Unchanged means unchanged as Git reports it: a file marked
assume-unchanged or skip-worktree, or an ignored file inside a named directory, is not reported, so the answer can still
be nothing to land.

**Catch-up.** `catch_up` takes the target's merge slot and then fetches and fast-forwards the main checkout, so it waits
behind a land in flight; a head's `session write` and `fgos land --catch-up` rely on that wait. The keeper uses
`catch_up_if_behind`, which first reads origin's tip of the checked-out target and takes no slot when that tip equals both
the local branch and its tracking ref. An origin that cannot be read is refused without the slot; every other case is
`catch_up`, including pushing land-door commits the main checkout still holds unpushed.

**Push outcomes.** A push refused before anything was sent undoes the land's local commit and restores the caller's
bytes. A push whose outcome is unknown reads the remote target ref once and never pushes again: delivered settles the
land, provably not delivered undoes it and refuses retryable, unreadable keeps it for `fgos git recover`. Once origin
holds the commit (an acknowledged push, or the one read that finds it), a branch land answers delivered: a failed local
publish, or a failed read of the local target after it, is a `checkoutWarning`, never a refusal. Nothing is rolled back
or pushed again. After either failure the branch and its worktree stay; only a failed publish leaves the operation
open. A failed publish also fetches origin's target into its tracking ref (best effort), so that the look before the
merge slot (section 3, "Nothing to land") does not answer from a local target that is behind. The warning
names the cause and both repair steps: `fgos git recover` settles an operation left open, and the local target moves
with the next catch-up (`fgos land --catch-up`, the keeper, or the next land), because recovery alone does not move a
target that was never published.

## 4. Refusal contract

A refusal says the branch is stale or wrong; the land changes no branch. The caller refreshes its branch with plain git
in its own worktree, re-verifies as its domain doctrine says and lands again (for code: `domains/coding/AGENTS.md`,
"Pre-land verification", which owns the choice of rebase).

| Code | Meaning |
|---|---|
| `land-base-overlap` | The trunk changed, since the branch's base, a path the branch changed to different bytes. Nothing was pushed. Not retryable as is: bring the branch up to the target, re-verify, land again. |
| `land-conflict-aborted` | The branch does not merge cleanly onto the tip. For a `derived` path the detail names the repair: take the target's copy, regenerate, commit. |
| `claim-lost` | The branch serves a running plan whose claim ref on origin now names another machine, or a higher epoch than this machine recorded: the claim was taken over (work-state spec, "Claim ref"). Nothing is merged; the branch, its commits and its worktree are untouched and a coordination event names the new holder. Not retryable here: the new holder decides what to do with the branch. |
| `land-sibling-unlanded` | Another remote branch of the same plan, or the remote's copy of the landing branch, holds commits that are on neither the target nor the landing branch; the detail names each branch, its tip and its count. Nothing was merged. Refresh the landing branch against the target, merge the named branch into it (keeping the landing branch's content where the other work is superseded), verify, land again. For the landing branch's own name, push it when the remote tip is an older one of its own, else fetch and take the other writer's commits in. |
| `land-outside-footprint` | The branch changed a path outside the caller's footprint globs. |
| `main-checkout-dirty-overlap` | A dirty or untracked main-checkout path is written by the branch's own diff or by the built candidate and does not already hold the incoming content, or is named by a paths land. A file that already holds it is left as it is (the rule: [git/spec.md](../git/spec.md) section 9 step 4). |
| `land-paths-empty` | A paths land named no path, or has nothing to commit and a named entry matches no tracked file (a mistyped path, an ignored file, a repeated land of a deletion already on main); the detail names each such entry. Named files that are tracked and unchanged are not refused (section 3, "Nothing to land"). |
| `land-target-unknown` | No trusted trunk (no remote HEAD); run `git remote set-head origin -a` once. |
| `land-retries-exhausted` | The target kept moving for the whole retry budget. |
| `land-recovery-required` | A journalled land needs `fgos git recover`. A branch land whose commit origin already holds does not refuse with it for a failed local publish (section 3). |

**The refusal record.** Every refused `fgos land` leaves one `fgos.land.refusal` metric (attributes `code` and `step`)
and at most one friction per code per 30 minutes, written by the host where the land ends. The step is the land's own
`step`; only a refusal raised outside every step (before the land ran, or a code like `land-retries-exhausted`) is
read from its code, `prepare` when no step claims it. The friction detail names the step, the sub-step, the code, the
time, the branch and, for a Git deadline, the Git command and its times; never the refusal's own text. The
`fgos.land.refusal` kind is declared in the land crate's `observe-kinds.json`. The backlog print lands through the
same door.

Retired with this split: `land-gate-missing`, `land-gate-failed`, `land-regenerate-failed`, `land-test-unknown`,
`land-test-unrunnable`, `land-target-busy`, `land-target-unavailable` and every `land-backlog-*` and
`land-checkpoint-*` code. `footprint-change-refused`, `host-change-refused` and `plan-contract-marker-removed` are the
head land frame's. `fgos land --test` is a retired flag: the host refuses it with a hint.

## 5. Trust boundary

The land door runs no command, so there is no branch code run unconfined as the owner at land time. It reads the
repository through the Git port and the merge-slot lock through Holder-lock, and it writes only the trunk (scoped
commit, push, publish), the remote-tracking refs it fetches (the target's and, for the sibling check, those of the
other branches of the plan) with their Git journal entries, and its attempt record. A confined head reaches it only through the head land frame, which
checks the head's grant and the plan-file rules before any ticket. An unconfined `fgos land` of a branch is held to
the marker and claim rules at its consent step, under the plan models the shipped packs declare; the door reads those
models from the same one walk over the shipped packs that gives it the generated files, and starts no pack process.
A host with no verified release beside it (a bare `cargo build` binary) ships no pack, so it guards no plan file; an
installed or `npm run fgos:dev` host always runs from a verified release. A shipped pack whose manifest is invalid, or
two whose plan globs can name one file, refuse every land with the pack's own code (`pack-manifest-invalid`).

**Merge consent reads the served plan's admitted footprint.** At the consent step of a branch land the host resolves
the plan the branch serves through the one resolver the attempt record uses (`land_plan`): a `plans/<dir>/` path, a
plan directory name inside the branch, or a branch whose first segment is a plan slug (`<slug>/plan`, a lead's plan
branch), which serves the one running plan whose directory is `<YYMMDD-HHMM>-<slug>` (none or several: no plan). For
a plan the work-item record holds as `running` with a claim base, it reads `plans/<dir>/plan.md` at that base through
the Git door and hands its footprint to the human gate door as the merge's approved scope, source
`plan:<dir>@<base>` (`docs/platform/human-gate/spec.md` section 5). Widens recorded after admission are not read. A
branch that serves no running plan, a claim without a base, or a file that cannot be read or names no footprint gives
no scope, and the merge is decided on its diff alone. The plan is never named by a flag.

**The backlog print brings its own consent.** `fgos backlog print` (work-state spec) is a squash branch land whose
consent port runs a fixed check on the branch's real diff instead of the merge consent: the branch is under
`backlog-print/`; every path written or deleted is `plans/backlog.md`, a row file or an archived row file; and every
deleted file is an open row that reappears in the archive under its own name with the same id. Anything else is
refused. The command takes no path and no text, so a caller cannot choose what it lands.

## 6. Lịch sử quyết định

- 2027-01-01 — The backlog print lands with its own consent, and the checkpoint is removed (plan
  `261231-1228-backlog-view-off-main`, owner question `q-gjfphpzv3t`; no new D-ADR, no locked law changes). An archive
  move deletes a tracked file, which the merge consent would put to the owner at every print; the fixed diff check
  stands in its place. This replaces what earlier entries here say of `fgos backlog checkpoint`.

- 2026-12-26 — A dirty main-checkout file that already holds the incoming content no longer refuses a branch land or a
  catch-up (no new D-ADR, no locked law changes); the file is never written. A paths land still counts every dirty
  named path. Detail: [git/spec.md](../git/spec.md) section 20.

- 2026-12-25 — The prepare judges the dirty main-checkout rule on the built candidate (no new D-ADR, no locked law
  changes). A dirty path only the trunk changed since the branch's base no longer refuses the land, and a path only the
  candidate writes is refused before the push. The early refusal on the branch's own diff is unchanged. Detail:
  [git/spec.md](../git/spec.md) section 20.

- 2026-12-25 — A branch land takes an optional `--note` for the body of its commit (owner answer, 2026-12-25; no new
  D-ADR, no locked law changes). It stands where the owner approval of the integrated tree was: the owner reads why
  after the fact instead of approving before. **Rejected:** a required or checked note.
- 2026-12-24 — A branch land refuses `land-sibling-unlanded` while another origin branch of the same plan, or origin's
  copy of the landing branch, holds unlanded commits (plan `261224-0738-land-refuses-second-plan-branch`, row
  `p-z6zpggduby`, owner answer `q-2tmb4tsbdu`; no new D-ADR, no locked law changes). A branch is tied to a plan by its
  name only, through `land_plan`. **Rejected:** tying by content (every branch of origin would have to be fetched and
  throwaway branches would block a plan), judging from tracking refs alone (a branch another machine pushed and nobody
  fetched is the case the row is about), and a flag naming a superseded branch (a merge already records the same).

- 2026-12-24 — The capacity floor growth guard is recorded as removed for lands (same plan and row): a land has run no
  command since 2026-12-16, so nothing grows during one. Row `p-hpxdx4w2rf` holds the run-time guard for test runs and
  the release check.

- 2026-12-24 — A paths land with nothing to change is a success, not a refusal (plan `261224-1020-paths-land-clean-no-op`,
  row `p-v7p5np5gsa`, owner answer `q-nlxc66m7xx`; no new D-ADR, no locked law changes). It was refused
  `land-paths-empty` after taking the merge slot, recorded as an instability, and each caller learned to read the code as
  success. The door now answers it (section 3, "Nothing to land"), and the look before the slot follows the pattern of
  `catch_up_if_behind`. A named path main does not hold is still refused, so a typo is never answered as delivered.
  **Rejected:** success for every empty land (a mistyped plan directory would read as delivered); asking origin on every
  look (a network call an equal tracking ref makes needless); keeping the refusal and only not recording it (each caller
  would still need its own special case).
- 2026-12-24 — A pushed branch land answers delivered (owner approval `q-iefh2tz4y7`, discussion
  `ds-accws2xv53`, row `p-jratddrj7p`; no new D-ADR, no locked law changes). A failure of the local publish after
  origin took the commit used to answer as a refusal, so published work read as failed. It is now a delivered answer
  with a `checkoutWarning`, recorded as `landed-checkout-warning`. A push whose result is unknown and whose remote
  cannot be read still refuses. **Rejected:** settling the operation or moving the local target inside the same call;
  recovery and catch-up already do that.

- 2026-12-21 — A land of a branch serving a running plan is fenced by the claim epoch (discussion `ds-czb3fvckeo`: two-level fencing; plan `261221-1051-host-aware-claims` phase 03; no new D-ADR, no locked law changes): `claim-lost` before anything is merged. **Rejected:** deleting the lost machine's branch.

- 2026-12-16 — Land becomes a trunk transaction only (plan `261215-1220-land-trunk-transaction-only`, brainstorm
  `plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md`, owner 2026-12-15; no new D-ADR, no locked
  law changes). Gates, regenerate, the gate target pool and every work-item step leave the door: two heavy lands no
  longer block every other land through the pool, and a land is never refused by another plan's or item's rendered
  file. Verification moves to the producing domain's pre-land doctrine; `land.gates` is retired, `land.regenerate`
  moves to `verify.regenerate`; work item renders land through `fgos backlog checkpoint`. The base-overlap check is new
  and stands in for the gates' protection against a trunk that moved under the same paths; a change that breaks across
  disjoint paths stays the trunk verifier's (`p-ch3ylgdvwj`). Evidence that the landed tree is the verified tree is a
  follow-up (plan AC9). Backlog row `p-d6wynl7pgu` (reverse load scoped to the diff) is superseded: land runs no
  reverse load.
- 2026-12-17 — The land door names no domain's config key (plan `261217-2108-plan-contract-one-coding-verb`, row
  `p-swtkbr2abm`). The key that lists the generated files a branch regenerates is the coding domain's
  (`verify.regenerate.files`); the pack's manifest now names it (`generatedFiles`, an optional key of `domain-pack.v1`)
  and the door joins the lists of every shipped pack. A neutral config section was rejected: the config migration drops
  the retired `land` section, a new section needs a new protected path, and the key would have to change on every
  machine in step with its release; the manifest ships with the binary that reads it. Land still starts no process.
- 2026-12-18 — The plan-file guard reads its plan model from the domain pack that declares it (plan
  `261217-2113-land-plan-guard-reads-declared-plan-models`, row `p-kf4qq3kn5x`; owner answer to `q-dhuqnp3llv`,
  first "wait for a second domain", reversed on 2026-12-17 to "build it now"). A pack's `planModel` names its plan
  files (glob), their `contract:` id and its check verb; the guard no longer knows `plans/<name>/plan.md` or
  `plan-v1`, and the host's ready and widen checks run the covering model's verb instead of naming `coding plan check`.
  The glob, not the `contract:` value, decides what a plan is: the 113 plans with no marker keep the guard, and a new
  file cannot leave the marker out to escape the claim rule. A file no model covers is not checked (the owner's
  choice, over judging every markdown file). The envelope keys stay the platform's: a pack that renamed one would
  switch the guard off unseen. Two packs whose globs meet are refused rather than picked by pack order. The checkpoint,
  the portfolio and the observe sources still read `plans/<dir>/plan.md`; the first domain that needs another path
  brings that work.
- PS-3 of the supervision spec ("land merges and does not rebase") binds this door: it has no rebase port, by RUL104 (better not bigger: no new mechanism). It
  does not bind the agent, which refreshes its own branch with plain git in its worktree before calling land.
- Earlier decisions about the door (PS-2 merge slot, PS-6 paths land, the push outcomes, the landed worktree's removal)
  are recorded in the supervision spec's decision history, where the door lived until this split.
- 2026-12-24 — A land removes no worktree (row `p-td4njdavyc`, owner 2026-12-24): a worktree may hold something nobody
  copied, so it stays `cleanup.ttlDays` days and the keeper removes a delivered one.
- 2026-12-18 — Merge consent reads the served plan's admitted footprint (plan
  `261218-1049-merge-consent-plan-footprint`, row `p-i3g5mef3w7`, owner answer q-jzlvzktpfh option A). The consent
  step reads the running plan's claim and its `plan.md` at the claim base, so a land inside what admission showed is
  granted by policy instead of asking; section 1's "reads no plan" now names this read. The plan comes from the
  branch name through `land_plan`, extended to `<slug>/plan`, never from a flag, because a gate must not open for a
  typed flag. Land gains no step, no command and no Git primitive.
- 2026-12-18 — A refusal names the land step it arose in and the Git command that ran out of time (plan
  `261218-1529-land-git-timeout-traced-and-named`, row p-6zzm6c3fxc). Cause: every land `git-timeout` friction read
  "step prepare", because the host guessed the step from the code, and none named the Git command, although the Git
  driver records it with its times; a checkpoint answer had neither. Decided: the land stamps each refusal with its
  step and, from the driver's detail, the timed-out command and its times; the host records that step (the code-guess
  stays only for a refusal outside every step) and the command in the friction; the `fgos.land.refusal` kind moves
  from supervision's declaration to the land crate's. Proof: `packages/land/rust/tests/land.rs`
  (`a_git_call_out_of_time_in_the_sync_refuses_at_step_sync_naming_the_command_and_its_times`),
  `apps/fgos/src/wiring/land/refusal.rs`.
