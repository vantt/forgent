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
3. [core] The evidence is noted on row `p-wqbu2peb7d`. Proof: `grep -n "Live proof" plans/backlog/p-wqbu2peb7d-*.md`.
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
- **Cleanup runs on every exit.** The scratch directories go first, then the accepted plan is set `withdrawn` (D5).

| Alternative | Why not |
|---|---|
| The one-line verify command of the discussion | It proves only the refused half |
| A broken plan with nothing but frontmatter | It breaks a dozen rules; the refusal names five and `blockedBy` could be cut off |
| Running it now, in this planning session | A planner is refused before the contract check (D2) |

**Risk map**

| Component | Risk | Proof |
|---|---|---|
| The machine starts a lead on the scratch plan | none: admission reads the plans of the trunk tip, and the scratch plans are untracked | `HostPortfolio::read_with_refusals`, `apps/fgos/src/wiring/supervision.rs`; besides, the valid plan is `blockedBy` this running plan |
| A `backlog checkpoint` lands the scratch plan while it is `ready` | low: it renders any plan file of the main checkout whose status the record holds | the window is a few seconds; criterion 4 looks at main afterwards |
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

The closing gate `fgos release check` is not run: the plan changes no code, test, config or document outside its own
directory, so there is no worktree and nothing it could turn red. `fgos coding plan check` on this plan replaces it.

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

Pending.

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
- The behaviour has its source proof in `apps/fgos/tests/pack_release.rs`; this plan adds none.
- `fgos can-i` answers `allow` for `backlog set`; the row is in the head persona every persona inherits
  (`packages/session-host/contracts/head-permissions.v1.json`). The secretary may write under `plans`.
