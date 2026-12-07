# Research: how teams land many changes on one trunk without a long lock

Discussion: [DISCUSSION.md](DISCUSSION.md), round 3 (2026-12-07). Owner's ask: research best practice for this kind
of workflow; what people actually do. Owner's observation: one backlog line lands, one discussion line lands, every
land waits, and a branch that is landing holds the gate while it tests and everyone else waits.

Sources were read through web search summaries and one full page (nesbitt.io). Vendor pages are marked as such.

## 1. Nobody holds the trunk lock while testing

Every merge-queue system tests on a temporary merge ref and only updates the trunk ref at the end:

| System | What is tested | What is serial | Source |
|---|---|---|---|
| bors / homu (Rust), origin of the "Not Rocket Science Rule": keep a trunk that always passes the tests | the branch merged onto the current trunk, on a staging ref | moving the trunk to the tested commit | rust-lang/bors README; internals.rust-lang.org bors-ng threads |
| GitHub merge queue | a temporary `merge_group` branch: latest base + the PRs ahead + this PR | fast-forwarding the base when the group passes | docs.github.com "Managing a merge queue" |
| GitLab merge trains | each MR merged with the target and all MRs ahead of it; pipelines run in parallel | merging the head of the train when its pipeline passes | docs.gitlab.com/ci/pipelines/merge_trains |
| Zuul (OpenStack) | speculative: each change on top of the changes ahead, all in parallel, assuming they pass | merging in queue order; a failure re-parents the rest (Nearest Non-Failing Item) | zuul-ci.org docs "Project Gating" |
| Prow Tide (Kubernetes) | each PR against the latest base commit; batches of PRs together | the merge; any merge sends the other PRs back to retest | docs.prow.k8s.io Tide maintainer and author guides |
| Uber SubmitQueue | speculation graph of likely outcomes, built in parallel | landing; out-of-order landing allowed when every speculative path agrees | EuroSys 2019 "Keeping Master Green at Scale"; Uber blog "Bypassing Large Diffs" (74% less landing wait) |
| Google TAP | presubmit on the change; postsubmit on the trunk, with automated culprit finding and revert | the submit itself | "What Breaks Google?"; Flake Aware Culprit Finding (ICST 2023) |

The serial step is a compare-and-swap of the trunk ref: "move main from T to C only if main is still T". A `git push`
without force is exactly that check. Testing is never inside it.

## 2. When the trunk moved after testing

Three policies are in use, from strict to cheap:

1. **Always retest against the newest base** (Tide strict mode: "any merge to a pool kicks all other PRs back into
   queued for retest"). Safe, slowest; Tide compensates with batches.
2. **Speculate**: test this change on top of the changes ahead as if they pass (GitHub, GitLab, Zuul). Fast when most
   pass; costs extra CI runs when one fails.
3. **Retest only when the move can affect this change**: Uber's conflict analyzer (changes on disjoint build targets
   are independent), Aviator "affected targets" (vendor), Mergify scopes (vendor). This is the same idea as fgOS's
   existing gate-reuse rule (`reusable` in `packages/supervision/rust/src/land.rs`: reuse when the trunk moved only in
   paths no gate covers).

The known risk of skipping the retest is the Gerrit "rebase if necessary" debate (Eclipse, Wikimedia): a rebased change
merges untested and can break the trunk. Policy 3 bounds it by retesting whenever the move touches what the gate
covers.

## 3. Changes that are not code

- **Project data (issues, backlog, discussion) almost never lives on the code trunk.** Most teams use a tracker
  outside git. Tools that keep it in git keep it **off `main`**: git notes (git-appraise), custom refs per item
  (`refs/bugs/*` in git-bug, Gerrit's NoteDb review refs, Radicle), an orphan branch (ticgit), or Fossil's ticket
  artifacts. Files on `main` (Bugs Everywhere, ditz, git-issue) are described as the noisiest: "`git log` fills with
  'reword issue #34' interleaved with real changes", bisect walks issue edits, and a branch forks issue state.
  Per-item refs never conflict as text, since each edit is its own append-only record (nesbitt.io, "Issues in the
  repo", 2026-08-20).
- **Doc-only changes inside a queue** go through a gate that always reports and passes quickly when nothing it covers
  changed (Pants "Merge OK" job; a crs48/xNet PR). A plain path filter that skips the gate breaks the queue, because
  the required check never reports (Mergify blog "Path filters are not a CI gate"; GitHub community discussion
  45899). fgOS already does the right form: a gate whose `when` does not match is skipped inside the land door, which
  still answers.
- **Small changes are batched** (Rust's `rollup` label for small, non-performance-sensitive PRs; bors-ng rollups that
  bisect on failure; Tide batches before single PRs).

### 3a. Where teams keep project data instead of the code trunk (round 5)

| Place | Who | Travels with a clone of the code repo? | Writes contend with code lands? |
|---|---|---|---|
| Tracker outside git (GitHub Issues/Projects, Jira, Linear); commits and PRs cite the id | most teams | no | no |
| A separate git repository for proposals and their status | Kubernetes KEPs in `kubernetes/enhancements` (status in each KEP's `kep.yaml`; after opt-in "all tracking happens through Git commits"); Rust RFCs in `rust-lang/rfcs`; Python PEPs in `python/peps` | no, its own clone | no, its own main |
| The same repo, outside `refs/heads/`: per-item refs or notes | git-bug (`refs/bugs/*`), Gerrit NoteDb (review metadata in per-change meta refs), Radicle, git-appraise (`refs/notes/*`) | yes, with a refspec | no |
| An orphan branch in the same repo | ticgit | yes | no, but easy to delete by a prune |
| Files on the code trunk | ADRs (`docs/adr`), changelog, specs: settled decisions that change at the pace of the code | yes | yes, but rarely |

Pattern: the code trunk holds what changes with the code and at its pace (settled decisions, specs, changelog).
Working state (status, discussion rounds, queue position) lives where a write is cheap and contends with nothing.

## 4. Parallel AI agents

Practitioner write-ups (blogs, newsletters; numbers not independently checked) say the same: worktrees isolate
agents but move conflicts to merge time; parallel work should feed one controlled merge queue; dividing file
ownership up front makes conflicts rare. That is fgOS's current shape (worktree per worker, plan footprint, one land
door).

## 5. What this says about fgOS

| Industry practice | fgOS today | Gap |
|---|---|---|
| Test outside the serial step; serial step = check that the trunk has not moved + ref update | slot held across merge, regenerate, gates, push, publish (p50 301 s) | **the main gap**, option A of q-ya5glgibkl |
| Retest only when the move touches what the gate covers | `reusable` rule, used only after a lost push race | becomes the normal path under A |
| Doc changes go through a gate that answers fast | gates with `when` already skip; a backlog land runs one seconds-long check | none |
| Project data kept off the code trunk (tracker, notes, per-item refs) | backlog rows, plan status and discussions are files on `main`; every `backlog add` is one land | **a second, larger question**: whether portfolio writes should go through the code trunk at all |
| Batch small changes | rule writes-to-main asks heads to land at checkpoints; no mechanical batching | small; less needed once the slot hold is seconds |
| Speculative parallel testing of several queued changes | one land at a time per machine | not needed now: the machine is the bottleneck (load 140 seen today), so parallel speculation would add load; revisit if lands queue after A |

## Sources

- https://docs.github.com/en/enterprise-server@3.20/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue
- https://docs.gitlab.com/ci/pipelines/merge_trains/
- https://zuul-ci.org/docs/zuul/9.4.0/gating.html
- https://docs.prow.k8s.io/docs/components/core/tide/maintainers/
- https://docs.prow.k8s.io/docs/components/core/tide/pr-authors/
- https://lethain.com/static/blog/2019/eurosys19uber.pdf
- https://www.uber.com/en-US/blog/bypassing-large-diffs-in-submitqueue/
- https://research.google/pubs/what-breaks-google/
- https://hackthology.com/flake-aware-culprit-finding.html
- https://raw.githubusercontent.com/rust-lang/bors/main/README.md
- https://forge.rust-lang.org/release/rollups.html
- https://internals.rust-lang.org/t/proposal-move-to-bors-ng/5334
- https://phabricator.wikimedia.org/T224033
- https://www.eclipse.org/lists/eclipse-pmc/msg03766.html
- https://nesbitt.io/2026/08/20/issues-in-the-repo.html
- https://mergify.com/blog/path-filters-are-not-a-ci-gate
- https://www.pantsbuild.org/blog/2022/10/10/skipping-github-actions-jobs-without-breaking-branch-protection
- https://github.com/orgs/community/discussions/45899
- https://docs.aviator.co/mergequeue/concepts/affected-targets (vendor)
- https://docs.mergify.com/merge-queue/scopes/file-patterns (vendor)
- https://kubernetes.io/blog/2025/01/21/sig-architecture-enhancements/
- https://www.cncf.io/blog/2021/04/12/enhancing-the-kubernetes-enhancements-process/
- https://github.com/kubernetes/enhancements/issues/2095
- https://news.creeta.com/en/multi-agent-worktree-merge-train-2026/ (secondary)
