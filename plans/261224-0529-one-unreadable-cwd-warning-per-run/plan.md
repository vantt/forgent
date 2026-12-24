---
contract: plan-v1
title: "A run prints at most one warning about processes whose working directory it cannot read"
status: running
lead: head:lead-forgent-261224-0529-one-un-ca1a4
host: fg-server-sqs7es
base: 6e465c5a12dc9434c2d3a4f031dd5159d0b0d849
blockedBy: []
footprint:
  - packages/git/rust/src/worktree.rs
  - packages/git/contracts/mutation-census.v1.json
  - test/git/worktree.test.mjs
  - docs/platform/git/spec.md
  - changelog.d/261224-0529-one-unreadable-cwd-warning-per-run.md
  - plans/261224-0529-one-unreadable-cwd-warning-per-run/**
source:
  - plans/discussions/ds-lcurro6bir-discover-p-3cemp2khsz/DISCUSSION.md
  - p-3cemp2khsz
created: 2026-12-24
---

# A run prints at most one warning about processes whose working directory it cannot read

## Outcome

Before fgOS removes or moves a worktree it looks for processes working inside it. The login processes of the same user
(`systemd`, `(sd-pam)`, `ssh-agent`) hide their working directory, and today each one costs a warning line for every
worktree operation in the run. After this plan one run prints at most one such line. It names every hidden process
that check found, so a land log stays readable and the fact is not lost. What is refused does not change.

## Acceptance criteria

1. [core] One process prints at most one line starting `warning: worktree-cwd-unreadable`, however many worktree
   operations it performs and however many unreadable processes it finds (decision D1). Proof: the case in
   `test/git/worktree.test.mjs` that relocates and then removes a worktree in one process, with two protected
   processes alive, and counts one line.
2. [core] That line names the pid and command name of every unreadable process found by the check that prints it
   (decision D2). Proof: the same case finds both protected pids, each with its command name, in the line.
3. [core] The effective-uid rule and the refusal `worktree-live-cwd-preserved` are unchanged (decision D3). Proof:
   `Worktree remove preserves a live cwd` in `test/git/worktree.test.mjs` and
   `unreadable_foreign_cwd_is_outside_scope_but_unknown_and_own_are_not` in `packages/git/rust/src/worktree.rs` pass
   with their assertions untouched.
4. [core] `cargo test -p fgos-git` passes.

## Non-goals

- A new notion of "processes fgOS does not own", or any change to which processes are judged (decision D3).
- Hiding the warning entirely, a flag or a config key for it.
- Passing "already warned" from one process to the `fgos` processes it starts: each process may print its own line.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The once-per-process limit on the unreadable working directory warning | `git` | changes the one function that prints it; survivor: git; retired: the per-operation `warned` sets in `packages/git/rust/src/worktree.rs`; at: packages/git/rust/src/worktree.rs |

## Design

`worktree_not_live` in `packages/git/rust/src/worktree.rs` is the only place that prints the warning. Its callers are
removal, relocation and the reclaim of a land candidate. Each creates its own `warned` set, so the limit is per pid and
per operation. One process-wide flag in that module replaces the sets:

- The scan still judges every process on every call. A readable working directory inside the worktree refuses as before.
- While the flag is unset, the call collects the unreadable processes that need judgment. After the scan, if it
  collected any, it sets the flag and prints one line. A call that found none leaves the flag unset.
- Once the flag is set, a later call skips only the reads made for the warning text.

The line keeps its prefix: `warning: worktree-cwd-unreadable pid=101 comm="systemd", pid=102 comm="(sd-pam)"`.

**Alternatives rejected.** One set of warned pids for the whole process: it still prints one line per process found,
which is the reported noise. Passing one set down from the verb: it changes the signatures of the removal, relocation
and reclaim doors and all their callers for a stderr line.

**Accepted consequences.**

- An unreadable process that first appears after the line was printed is not named in that run.
- The limit follows the process, not the command. `fgos land` reclaims candidates and removes the landed worktree in one
  process, so it prints one line; this is the reported case. A foreground `fgos workflow` run that advances a case in
  process shares one line for the whole advance. A head relay that starts its own `fgos worktree remove` may print
  another.
- A call that refuses because of a live working directory prints only the refusal, not the warning.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Print the warning once per process](phase-01-warn-once-per-process.md) | - | packages/git/rust/src/worktree.rs, packages/git/contracts/mutation-census.v1.json, test/git/worktree.test.mjs, docs/platform/git/spec.md, changelog.d/261224-0529-one-unreadable-cwd-warning-per-run.md | 1 | running |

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
| Decision D2 says the line names the unreadable processes found. The line names those found by the check that prints it; one that first appears later in the same run is not named. | q-c4gsuhktod |

### Split
One phase and one land: the function, its proof and its contract line change together, and one revert undoes them.

## Owner questions

- q-c4gsuhktod: approve the plan, with the narrowing of D2 named under Beyond the rule.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: after the line was printed, a hidden process of the same user starts inside another worktree, and the same run
moves or removes that worktree with no line naming it. Today a line names it, but the operation goes ahead all the same,
so only the diagnostic is lost. The single line also has no length limit when many processes are hidden.
Not checked: no test, build or regeneration was run; the rule was not replayed on real login processes (the "three lines"
figure comes from the backlog row); how long a workflow advance lasts, and macOS and Windows behaviour.

| finding | disposition |
|---|---|
| The addon-backed test cannot run in a confined worker, because the changed Rust source makes the staged addon stale and the cage cannot write it | accepted: phase 1 now says the lead runs it on the host, and what a confined unit can prove |
| Criteria 1 and 2 narrow decision D2, yet Beyond the rule said None | accepted: listed under Beyond the rule and put to the owner in the approval question |
| "A process that lives long" named no process | accepted: Accepted consequences names land, the foreground workflow advance and the head relay |

## Risks and rollback

- The flag is process-global, so an in-process Rust test of the warning would depend on test order. The proof therefore
  runs in a child process of its own, as the existing case already does.
- Other plans touch `docs/platform/git/spec.md` and the generated census. A land overlap is met by the usual rebase;
  the census is regenerated, never merged by hand.
- Rollback: `git revert` of the land commit. No stored state changes.

## Facts

- The warning came with `fea958310b`, which stopped refusing on an unreadable working directory and warned instead. The
  contract line is in section 3 of `docs/platform/git/spec.md` (2026-10-19, phase 03 host gate).
- Processes of another known user are already skipped (`cwd_owner_requires_judgment`), so the reported lines come from
  the same user or an unknown owner.
- The owning proof today is `Worktree <remove|relocate> warns once and proceeds with a non-dumpable same-user process`
  in `test/git/worktree.test.mjs`. It checks one operation and one process, so it does not show the reported noise.
