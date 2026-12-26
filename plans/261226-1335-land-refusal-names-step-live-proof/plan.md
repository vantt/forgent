---
contract: plan-v1
title: "Live proof on the activated release: a land refused by a Git time limit names its step and Git command"
status: draft
blockedBy: []
base: 4159168a5c99ced65a03e584c315931a44e9f2c1
footprint:
  - plans/261226-1335-land-refusal-names-step-live-proof/**
source:
  - plans/discussions/ds-zculiseayr-discover-p-fwcs5dcqre/DISCUSSION.md
  - p-fwcs5dcqre
created: 2026-12-26
---

# Live proof on the activated release: a land refused by a Git time limit names its step and Git command

Mode: tiny (0 flags: no code, contract, config or permission changes).

## Outcome

`fgos land` puts finished work on `main`. When a Git command inside it runs out of time, the refusal used to say only
"step prepare", wherever it happened. Since commit `8cbcd567ea` (2026-12-18) it should name the real step and the Git
command. After this plan that is shown on a release people really use, and row `p-fwcs5dcqre` closes, which was
criterion 8 of plan `261218-1529-land-git-timeout-traced-and-named`.

## Acceptance criteria

1. [core] On an activated release that contains `8cbcd567ea`, one deliberately induced land time limit names its step
   and its Git command in all three places: the answer (the sub-step, the Git command with its times, and the
   `steps reached:` line), the friction record, and the `fgos.land.refusal.step` metric, which carries the step only
   (D1, D2, D3). Proof: `reports/induced-timeout.txt` ends with `RESULT: proven`.
2. [core] On fg-server2 and on fg-server, every land time limit recorded while a release with the commit was active
   names a step other than `prepare` and a Git command, and no new `checkpoint-git-timeout-leaves-pending-chain`
   record appears, over at least the first week (D1). Proof: `reports/records-fg-server2.txt` (done: 0 time limits in
   over 460 lands and 7.4 days, 0 pending chains) and `reports/records-fg-server.txt`.

## Non-goals

- Any change to the land, its records or its tests. If the proof fails, that is a finding, not a fix.
- Proving every step. One time limit in the `sync` step is what the row asks for; the tests own the rest.

## Approach

**Why it is induced.** Time limits became rare: none in over 460 lands on fg-server2 since the commit. Waiting for one has no
end, and the row allows a deliberate one.

**How.** [proof/induce-land-timeout.sh](proof/induce-land-timeout.sh) makes a throwaway project with its own remote in a
temporary directory and runs the activated release's own `fgos land` there twice. The first land, with Git answering,
must succeed: it is the control. For the second, a stand-in `git` placed first on `PATH` stalls the second
ancestry read (`merge-base`); the release gives up after its real 30 seconds and refuses. The second one, because it
belongs to the fast-forward of `main` and its refusal carries that sub-step; the first one's names step and command only.
[proof/check-refusal-evidence.py](proof/check-refusal-evidence.py) then reads the three places. No product switch is
used: the release finds Git through `PATH`, as always.

**Who runs it.** Not the lead. In a lead's, planner's or worker's sandbox every `fgos land` goes to the host, which
judges it for the real project; the script sees that and stops (exit 3). The supervisor's sandbox keeps the host's
process space, so a land started there with an empty environment stays in the throwaway project. The row names the
supervisor as owner. If its sandbox refuses too, its guide already names the next door: the unconfined
`lead:SUPERVISOR` session of the same machine, else one owner question.

**Where.** On fg-server, because each machine keeps only its own records and fg-server's half of criterion 2 can be
read only there. fg-server2 is already read. The planner writes the pin after `Approve`.

| Alternative | Why not |
|---|---|
| Wait for a natural time limit | None in over 460 lands; no end date |
| Stall Git for a land of the real project | It would hold the merge slot of everyone and needs a change on the host |
| Quote the existing tests | They run a build of the source; the row asks for the activated release |
| Read fg-server2 only | D1 says every time limit, and fg-server lands too |

**Risk map**

| Component | Risk | Proof |
|---|---|---|
| The land reaches the real project | low: empty environment, own project, remote and state directory; stops under the gate | the reader checks the script; the control land answers from the throwaway remote |
| The throwaway project lacks something the release needs | medium: it writes what `land_scene` in `apps/fgos/tests/pack_release.rs` writes, but the real binary has not been run in it | the control land; a failure costs one more try inside this plan |
| fg-server's records do not reach back to 18 December | low | the script prints the first and last record it kept |

impact-analysis: not needed, no code changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the behaviour proven belongs to the land | `land` | the scripts are evidence of this plan, used once and not shipped |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Run the proof on fg-server](phase-01-run-the-proof.md) | - | plans/261226-1335-land-refusal-names-step-live-proof/** | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| ask the supervisor to run the two scripts | fgos supervisor raise --kind coordination-chore --ref plan:261226-1335-land-refusal-names-step-live-proof --reason <text> | lead |
| the control land and the refused land, inside the script and the throwaway project | fgos land <topic> | supervisor |
| land the evidence | fgos land --paths "plans/261226-1335-land-refusal-names-step-live-proof/**" --message <text> | lead |
| close the phase | fgos backlog set plan:261226-1335-land-refusal-names-step-live-proof#phase-1 --status done | lead |
| close the plan | fgos backlog set plan:261226-1335-land-refusal-names-step-live-proof --status done | lead |

The closing gate `fgos release check` is not run: the plan changes no code, test, config or document outside its own
directory, so there is nothing it could turn red. `fgos coding plan check` on this plan replaces it.

### Cleanup
The script removes its temporary directory on every exit. The rest is the standing rule.

### Beyond the rule
| item | question |
|---|---|
| The supervisor starts the release's `fgos land` with its own session variables cleared, in a throwaway project. No permission changes, but those variables are what normally sends its land to the host's check | the approval question |
| The refusal is induced, by a stand-in Git in a throwaway project, not met by a real land. The row's "Done when" allows a deliberate one; its "Why" speaks of a real one | the approval question |
| On fg-server2 criterion 2 is met because no time limit happened at all: it shows no old-form refusal, not a new one | the approval question |

### Split
One phase: two short scripts on one machine and one land of their output.

## Owner questions

The approval question of this plan.

## Reality check

Reader: a fresh agent that did not write the plan, by reading the plan, its sources, the permission table and the code, 2026-12-26.
Worst case: the throwaway project needs more setup than the two allowed corrections, and the row stays open. The reader found no path to damage of the real project.
Not checked: the script against the real release, so further setup gaps are possible; anything on fg-server (its records, active release, sandbox, whether a supervisor is live there); the permission answers as lead and supervisor, read from the table only. The reader did not read the corrected text again.

| finding | disposition |
|---|---|
| The control land would fail `git-fence-missing`: the throwaway project had no activation fence | accepted: the script writes the fence, project id, config, machine id and lock directories as `land_scene` does |
| The first ancestry read carries no sub-step, so a correct release would be judged "not proven" | accepted: the script lets the first through and stalls the second, whose refusal says `fast-forward main` |
| The first read's refusal without a sub-step may deserve its own row | rejected: criterion 8 asks for the step and the Git command, and that refusal names both (`sync_target` and `from_git`, `packages/land/rust/src/land.rs`) |
| "7.4 days covered" on fg-server2 was not proven: the releases looked gone | accepted: they are on disk, only their manifests lack the source revision. The script now looks for the new text in each release's binary, and every release activated since 2026-12-18 20:44 UTC has it |
| Step 5 could not be done: the script listed only three activations after the commit | accepted: it lists every one, with a verdict |
| Beyond the rule left out that the proof is induced and that criterion 2 can be met by no time limit at all | accepted: both rows added, and the approval question says so |
| The `land --paths` argument must be quoted | accepted: quoted in both files |
| The script's comment claimed full isolation, but a land consults the account's message-bus lock | accepted: comment corrected; what it writes stays in the throwaway project |

## Risks and rollback

- **The proof fails.** The plan does not become `done` and the row stays open. The lead lands the output, opens a bug
  row with it and reports. Nothing is fixed here.
- **A new release is activated before the run.** Nothing changes: the script reads whatever is active and requires the
  commit.
- **A hard kill of the script** leaves one directory `fgos-land-timeout.*` under the temporary directory and nothing
  else.
- Rollback: `git revert` of the land commit removes the evidence.

## Facts

- 2026-12-26, fg-server2: active release `sha256:77447add…`, source revision `912cb2c710`, contains `8cbcd567ea`. The
  first release activated after the commit completed on 2026-12-18 20:44 UTC; 7.4 days are covered.
- The four earlier land time limits on fg-server2 (12 to 15 December) all read `step prepare` with no Git command.
- Other refusals already show the new form there, first on 2026-12-20: `land refused at step sync (fast-forward main)`.
- The stalled read and its 30 s limit are the ones the source test uses:
  `a_git_call_out_of_time_in_the_sync_refuses_at_step_sync_naming_the_command_and_its_times`
  (`packages/land/rust/tests/land.rs`).
- Which session is under the gate is read from pid 1 (`confined_by_os`, `packages/identity/rust/src/proc_tree.rs`). Only
  a launch with peer sessions keeps the host's process space (`confinement/driver/bwrap.rs`); in the head permission
  table those are the supervisor and the secretary.
- The repository's own tests clear the same variables to run a land in a throwaway project
  (`apps/fgos/tests/pack_release.rs`, `supervision_verbs.rs`).
- 2026-12-26, this planning session: the script stopped with exit 3, as designed. With a stand-in for the release's
  `fgos` in scratch, it answered `proven` for complete evidence and `not proven` when the step or the `steps reached:`
  line was missing.
