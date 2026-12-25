---
contract: plan-v1
title: "A paths land with nothing to change answers a clean no-op, without holding up other lands"
status: running
lead: head:lead-forgent-261224-1020-paths-dd1bd
host: fg-server2-jdp2bv
base: 4d213ad7cc3964c41cf258721eeda94ed149caeb
blockedBy: []
footprint:
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - packages/git/contracts/mutation-census.v1.json
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/land/refusal.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/item_discovery.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/land/spec.md
  - changelog.d/261224-1020-paths-land-clean-no-op.md
  - plans/261224-1020-paths-land-clean-no-op/**
source:
  - p-v7p5np5gsa
created: 2026-12-24
---

# A paths land with nothing to change answers a clean no-op, without holding up other lands

Mode: small (2 flags: public contract, existing covered behaviour).

## Outcome

`fgos land --paths` commits the named files of the main checkout to main. When those files already are what main holds,
it today takes the merge slot (the lock that lets one land run at a time), fetches, finds nothing, and answers a
failure, `land-paths-empty`. The failure is recorded as an instability. The two latest cases took 13.6 s and 13.8 s
(2026-12-18, 2026-12-24).

After this plan the same call succeeds and says there was nothing to land. When local main is level with
origin's main, it does so without taking the slot; files under `.fgos/` always go through the slot. A call that names a file main does not hold, such as a mistyped path,
is still refused, so a typo is never answered as delivered.

## Acceptance criteria

1. [core] A paths land whose named files are all tracked and unchanged succeeds while another process holds the merge
   slot, also right after a paths land, when the tracking ref still lags behind. It commits, fetches and pushes nothing, does no closing work, and its answer carries the main commit that holds
   the files. An entry under `.fgos/` never gets this early answer: with the slot held elsewhere it refuses
   `merge-slot-busy`, shown for an edited file, for the same file spelled `./.fgos/...`, and for a directory with a new
   untracked file. Proof:
   `a_paths_land_of_files_the_trunk_already_holds_answers_nothing_to_land_without_the_merge_slot` in
   `packages/land/rust/tests/land.rs`.
2. [core] When local main is not origin's main, the land takes the slot, catches up as today and then gives the
   same answer. Proof: `a_paths_land_that_finds_nothing_after_its_catch_up_answers_nothing_to_land` in the same file.
3. [core] When there is nothing to commit and a named entry matches no tracked file, the land refuses
   `land-paths-empty` and names each such entry. An empty list is refused too. Proof: `an_empty_paths_set_is_refused` in
   the same file, extended with a path that does not exist, a glob that matches nothing and an ignored file.
4. [core] `fgos land --paths` on unchanged files exits 0 with `"landed": false`, an empty `landedPaths` and the main
   commit in `mainSha`; the text answer says there was nothing to land. It writes one `fgos.land.attempt` record with
   outcome `nothing-to-land`, no `fgos.land.refusal` record and no friction. A land that commits answers
   `"landed": true`. Proof: `a_paths_land_of_unchanged_files_exits_0_and_records_no_refusal` in
   `apps/fgos/tests/supervision_verbs.rs`.
5. [core] `fgos backlog checkpoint` and the discovery worker no longer look for the code `land-paths-empty`; both use
   the door's success answer. A checkpoint whose rendered files all equal main still answers `landed: false` with no
   paths, and still settles its record. Proof:
   `a_checkpoint_whose_files_all_equal_the_trunk_lands_nothing_and_still_settles` in
   `apps/fgos/tests/backlog_checkpoint.rs`, starting from a pending file whose bytes equal main. The discovery worker's
   removed arm has no test of its own today: criterion 4 proves the success answer it now gets, and `rg -n "land-paths-empty" apps/fgos/src` finds only
   test code of `land/refusal.rs`, if anything.
6. [core] `docs/platform/land/spec.md` states the flow, the outcome field, the narrowed refusal and the decision; the
   `land` description in `command-manifest.json` states the no-op answer.

## Non-goals

- A land that has something to commit and also names a mistyped path: it commits the rest in silence, as today.
- Branch lands.
- The closing step of lands that took the slot, which frees earlier candidates. It stays as slow as it is: over 138
  paths lands since 2026-12-18 the time after the slot had a median of 3.1 s and a 90th percentile of 575 s.
- The friction records already written. The coach resolves them.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Answer a paths land that has nothing to commit as a success | `land` | at: packages/land/rust/src/land.rs |
| Read, without the merge slot, whether the named files are what the trunk holds | `land` | reuses `main_checkout_overlap` and `all_tracked_paths` of `git`; at: packages/land/rust/src/land.rs |

## Design

**What existed.** The refusal came with the first land door. The checkpoint (`backlog_checkpoint.rs:983`) and later the
discovery worker (`item_discovery.rs:1163`) each learned to read the code as success. The keeper's catch-up already
looks before it takes the slot (`catch_up_if_behind`). This plan moves the first two into the door and applies the
third's pattern.

**The look before the slot.** It holds when four reads agree: the local target is what origin holds; no named path is
dirty; every named entry matches a tracked file; the local target did not move meanwhile. Then the files are exactly
those of a commit origin has had. If any read fails or disagrees, the land goes on under the slot as today, so the look
can only answer the no-op; it never refuses. An entry under `.fgos/` skips the look, because `main_checkout_overlap`
does not report untracked files there while the commit does take them.

**No closing work after the look.** The look made nothing, so the answer returns at once and does not free earlier
candidates. The next land that takes the slot does.

**How the look knows what origin holds.** A local target equal to its tracking ref needs no call. When they differ, the
look reads origin's tip once (`inspect_remote`, no lock) and goes on only if it equals the local target. This case is
common: a paths land pushes and leaves the tracking ref behind until the next fetch, seen when this plan landed.

**A stale tracking ref does no harm.** The host's claim check before every land stays, and reads origin when a path
belongs to a running plan. Origin may have moved since the last fetch. The slot path would then only fast-forward main and
find nothing, because the caller has no edit in those files. The answer names the commit it was read at. The one thing
lost is that side effect: the call no longer catches main up. `fgos land --catch-up` and the keeper do that.

**Where a mistyped path is judged.** Only in the plain paths land. A client that holds the slot itself (the checkpoint,
a head's write of a rendered file) builds its own path list, which can name a file it has just removed, so there
"nothing to commit" is always the no-op.

**Alternatives rejected.**
- Success for every empty land: a planner that mistypes its directory would read "delivered" for a plan that is not on
  main.
- Ask origin every time, as the keeper does: a network call that an equal tracking ref makes needless.
- Keep the refusal and only stop recording it: each caller would still need its own special case, and heads would still
  see a failed ticket.

impact-analysis: full (GitNexus present). Callers were also traced with `rg`: `run_land` has three (the verb, the
discovery worker, the fast lane) and `land_paths_held` two, both in `backlog_checkpoint.rs`. The fast lane writes new
files into a new directory, so it does not meet the no-op.

| Risk | Level | Proof |
|---|---|---|
| An edited file is taken for unchanged and the edit is reported as landed | medium | criterion 1: entries under `.fgos/` never get the early answer, and every other entry is judged in its canonical spelling |
| A caller reads `mainSha` as "my new commit" | low | the fast lane is the one reader in the host; `landed` tells the two apart |
| Another land moves main during the look | low | the target is read again at the end. Left open: another land that commits the same file, loses its push and undoes the commit, all within the look |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Answer the no-op in the land door](phase-01-answer-the-no-op-in-the-land-door.md) | - | packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, packages/git/contracts/mutation-census.v1.json, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/land/refusal.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/item_discovery.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/supervision_verbs.rs, packages/host-runtime/contracts/command-manifest.json, docs/platform/land/spec.md, changelog.d/261224-1020-paths-land-clean-no-op.md | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row asks for a no-op whenever the named paths have no change. A call naming a path that main does not hold is still refused `land-paths-empty`. That covers a mistyped path, an ignored file and a repeated land of a deletion that is already on main. | q-nlxc66m7xx, answered Approve on 2026-12-24 |

### Split
One phase and one land: the door's new answer and the callers that read the old code must change together.

## Owner questions

- `q-nlxc66m7xx`: approve the plan, with a named path that main does not hold still refused. Answered Approve on
  2026-12-24.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file. The changes below were
made after its reading and were not read again; nor was the look's one read of origin when the tracking ref lags.
Worst case: as first drafted, a new file in a named `.fgos/` directory would be reported as already on main and never
landed; those entries now go through the slot. What stays: a no-op that needs the slot (`.fgos/` files, or local main
behind) still runs the closing step, which took up to 2,428 s on 2026-12-18, after the slot was released.
Not checked: no test was built or run. The time saved is unmeasured, because a refused attempt records only its total.
It is unknown how many recorded refusals named a mistyped path and would still be refused.

| finding | disposition |
|---|---|
| The look misses an untracked file in a named `.fgos/` directory, and an edited `.fgos/` file in another spelling | accepted: entries under `.fgos/` skip the look, all others are canonical; criterion 1 covers the three cases |
| The tail time would be recorded as 0 while its steps hold real times | accepted: a no-op from the look returns before the closing step, so it has neither |
| "No call to origin" is not true of the whole verb, which reads the plan's claim there | accepted: the text names that read, and the look's own |
| The plan does not say how long a no-op can still take | accepted: no closing work after the look; the numbers are in Non-goals and here |
| The discovery worker's half of criterion 5 has no test | accepted: said in the criterion |

## Risks and rollback

- Two other plans change `packages/land/rust/src/land.rs` and its spec: `261224-0813-large-land-and-sync-fit-the-journal`
  (running) and `261224-0738-land-refuses-second-plan-branch` (draft). Both change the branch land, this one the paths
  land. Whichever lands second refreshes; the generated census is regenerated, never merged by hand.
- Rollback: `git revert` of the land commit. The change writes no new state outside the repository.
