---
contract: plan-v1
title: "Live proof on the activated release: ready refuses a plan that breaks the plan contract"
status: draft
blockedBy: []
base: b5c1b7df951ab6803cf7339f2be8390b1d39b7e1
footprint:
  - plans/261226-1019-ready-refuses-broken-plan-live-proof/**
source:
  - plans/discussions/ds-2267oujkhe-discover-p-wqbu2peb7d/DISCUSSION.md
  - p-wqbu2peb7d
created: 2026-12-26
---

# Live proof on the activated release: ready refuses a plan that breaks the plan contract

Mode: tiny (0 flags: no code, contract, config or permission changes).

## Outcome

It is shown, on a release people really use, that a plan which breaks the plan contract cannot be set `ready`, and that a
plan which keeps it can. The evidence is on the backlog row, and the follow-up left open by plan
`261217-2108-plan-contract-one-coding-verb` closes.

## Acceptance criteria

1. [core] On an activated release whose source revision contains `28d303d2ed`,
   `fgos backlog set plan:scratch-live-proof-broken --status ready` is refused `plan-contract-failed` and the refusal
   names the broken rule (`blockedBy`). Proof: `reports/live-proof.txt`, sections Release and The broken plan is refused.
2. [core] On the same release and in the same run, `fgos backlog set plan:scratch-live-proof-valid --status ready` is
   accepted, and the answer carries no `planCheck` key (`not-shipped` would mean nothing was checked). Proof:
   `reports/live-proof.txt`, section The valid plan goes ready, and its last line `RESULT: proven`.
3. [core] The evidence is noted on row `p-wqbu2peb7d`. Proof: a line that starts with
   `Live proof <date>:` and names `reports/live-proof.txt`; the exact `grep` is in the Verify of the phase file. (The
   row's title also starts with "Live proof", so a looser search proves nothing.)
4. [core] Nothing of the scratch plans is left on disk or on main, and the accepted one is `withdrawn`. Proof: the
   `withdrawn:` line of `reports/live-proof.txt`; `ls -d plans/scratch-live-proof-*` and
   `git ls-tree --name-only origin/main plans/ | grep scratch-live-proof` both find nothing.

## Non-goals

- Any change to the check, the door, their tests or their documents. If the proof fails, that is a finding, not a fix.
- The refusal of a planner or shaper without approval (`end-state-not-approved`), which is another check (D2).

## Approach

One script, [proof/run-live-proof.sh](proof/run-live-proof.sh), does the whole run in a few seconds, so no scratch plan
stays `ready` between two commands of an agent. The secretary runs it from the main checkout (D1, D2).

- **The pair differs in one line.** The broken plan is [proof/valid-plan.md](proof/valid-plan.md) without `blockedBy`.
  So the refusal can only come from that rule, and it names it (D3).
- **The valid plan is checked first** with `fgos coding plan check <dir> --as ready` (D4).
- **The release is checked first**: the activation record, the source revision of its manifest, and that it contains the
  commit (D6).
- **Cleanup runs on every exit.** The scratch directories go first, then a plan that was sent to the door is set
  `withdrawn`, unless the door said it refused before writing (D5). So a timeout or a signal during the call is covered.

| Alternative | Why not |
|---|---|
| The one-line verify command of the discussion | It proves only the refused half |
| A broken plan with nothing but frontmatter | It breaks a dozen rules; the refusal names five and `blockedBy` could be cut off |
| Running it now, in this planning session | A planner is refused before the contract check (D2) |

**Risk map**

| Component | Risk | Proof |
|---|---|---|
| The machine starts a lead on the scratch plan | none: admission reads the plans of the trunk tip, and the scratch plans are untracked | `HostPortfolio::read_with_refusals`, `apps/fgos/src/wiring/supervision.rs`; besides, the valid plan is `blockedBy` this running plan |
| A `backlog checkpoint` lands a scratch plan during the run | low, but real: it commits any uncommitted `plan.md` of the main checkout, from the moment the file exists | the files exist only while the script runs; the secretary starts no checkpoint meanwhile; the script looks at the history when it ends and criterion 4 looks at main before the plan closes |
| The run dies halfway | low | cleanup on exit, INT and TERM; after a hard kill the phase file says what to undo |

impact-analysis: not needed, no code changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|

No new thing: the script and the scratch text are evidence of this plan, used once.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Run the proof and note the evidence](phase-01-run-the-proof.md) | - | plans/261226-1019-ready-refuses-broken-plan-live-proof/** | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| ask the secretary to run the proof | fgos mailbox send --wake --to <secretary role> <message> | lead |
| the refused half (inside the script) | fgos backlog set plan:scratch-live-proof-broken --status ready | secretary |
| the accepted half (inside the script) | fgos backlog set plan:scratch-live-proof-valid --status ready | secretary |
| withdraw the accepted scratch plan (inside the script) | fgos backlog set plan:scratch-live-proof-valid --status withdrawn | secretary |
| note the evidence on the row | fgos session write plans/backlog/<row file> --line <text> --at bottom | secretary |
| land the evidence | fgos land --paths plans/261226-1019-ready-refuses-broken-plan-live-proof/** | lead |
| close the phase | fgos backlog set plan:261226-1019-ready-refuses-broken-plan-live-proof#phase-1 --status done | lead |
| close the plan | fgos backlog set plan:261226-1019-ready-refuses-broken-plan-live-proof --status done | lead |

The pre-land verify, `fgos coding verify`, is not run: it judges a branch in its worktree, and this plan has neither. It
changes no code, test, config or document outside its own directory, so there is nothing it could turn red.
`fgos coding plan check` on this plan replaces it.

### Cleanup
The script removes the two scratch directories and withdraws the accepted scratch plan. The rest is the standing rule.

### Beyond the rule
None. The accepted write leaves two status events of a throwaway plan name in the append-only record; the row's own
"Done when" asks for that write, and the approval question says so.

### Split
One phase, one run: the two halves prove something only together, on the same release.

## Owner questions

The approval question of this plan.

## Reality check

Reader: a fresh agent that did not write the plan, by reading the plan, its sources, the permission table and the code, 2026-12-26.
Worst case: a checkpoint lands the valid scratch plan on main while it is `ready` and the withdrawal is also lost; once this plan is `done`, a lead could start on a throwaway plan. One withdrawal and one land undo it; criterion 4 is checked before `done`. There is no formula or threshold.
Not checked: neither `ready` call was made, so the real refusal and the real acceptance are unseen; the real sandboxes of the secretary and the lead (read from the table and the code); whether a secretary is live; whether another machine reacts to the `ready` event before the withdrawal reaches it.

| finding | disposition |
|---|---|
| The report could not be written: `reports/` does not exist | accepted: step 3 makes it |
| The proof of criterion 3 matched the title of the row | accepted: it matches only the added line |
| A signal or timeout during a `ready` call skipped the withdrawal | accepted: the script withdraws unless the door refused before writing |
| A checkpoint takes any uncommitted `plan.md`, not only one the record holds | accepted: risk reworded, no checkpoint during the run, the script checks the history |
| The approval question needs the run frame | accepted: the question carries it |
| The closing steps left out the phase status and who closes the row | accepted: step 6 and Host steps |
| The verify could read an old `origin/main` and did not check who ran the proof | accepted: verify again after the land; the script and the verify both require the secretary |

After the reading, the planner tested the changed script with a stand-in for `fgos` in a throwaway clone. The reader did
not see the changes.

## Risks and rollback

- **The proof fails.** The plan does not become `done`. The lead keeps the output, opens a bug row with it, and reports.
  The cause is not fixed here.
- **A new release is activated before the run.** Nothing changes: the script reads whatever is active and requires that
  it contains the commit.
- Rollback: `git revert` of the land commit removes the evidence. The two events stay and affect nothing: no plan
  directory carries that name.

## Facts

- 2026-12-26, activated release `sha256:36f25a4d...`, source revision `299d3754b5`: it contains `28d303d2ed`
  (`git merge-base --is-ancestor`).
- The broken text, judged with that release's `fgos coding plan check --as ready`, gives exactly one error: "blockedBy
  must be a list of plan directory names". The record was not touched.
- The release activated later that day, `sha256:77447add...`, source revision `912cb2c710`, also contains `28d303d2ed` and
  gives the same single error on the broken text.
- The behaviour has its source proof in `apps/fgos/tests/pack_release.rs`; this plan adds none.
- `fgos can-i` answers `allow` for `backlog set`; the row is in the head persona every persona inherits
  (`packages/session-host/contracts/head-permissions.v1.json`). The secretary may write under `plans`.
