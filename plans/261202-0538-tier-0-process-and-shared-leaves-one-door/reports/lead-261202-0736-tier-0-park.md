# Tier 0 parked at wave 1 (2026-12-02 07:36)

Parked by order of lead:SUPERVISOR: at most two plans run at once (`plans/standing-orders.md`, 2026-12-01 12:50).
Lane 2A (`261127-1247`) and `261201-1536` hold the two slots. This plan resumes when either frees one. Nothing is
landed except two footprint widenings (phase 6, phase 8). No phase is `done`.

## State per phase

Worktrees are under `/home/vantt/projects/forgent-worktrees/261202-0538-tier-0-process-and-shared-leaves-one-door-pNN`,
on branches `261202-0538-tier-0-process-and-shared-leaves-one-door/pNN`. Base `479fee7463`.

| Phase | State | Next step |
|---|---|---|
| 1 | Committed `dc323f4b1a` (unit passed). Reviewed: no blocking bug, four fixes needed (below). | Fix unit in the p01 worktree, then land. |
| 2 | Not started. No worktree. | Run. |
| 3 | Uncommitted partial edits in the p03 worktree. The gemini round stopped on quota; the deepseek round exited nonzero with no report. | Rerun "continue from git diff" in p03. |
| 4 | Not started. No worktree. | Run. |
| 5 | Waits for phase 3. | - |
| 6 | Work complete but uncommitted in the p06 worktree: the worker reported `done`, the runner settled `verdict-inconclusive` and did not commit. The footprint is widened to `packages/git/rust/tests/publication.rs` and `scoped_commit_sync.rs` (fixture names `.durable-file-orphan.tmp`/`-stray.tmp` become `<pid>-<seq>` names). | Run one unit that verifies `cargo test -p fgos-durable-file -p fgos-git` so the runner commits; review; land. |
| 7 | The p07 worktree is clean. The glm round ended with `no-report` and no edits. | Rerun. |
| 8 | Round 1 committed `4ffed48dd0`. Round 2 (review fixes) failed on quarantined gemini accounts; check the p08 worktree for leftover edits. The footprint is widened to five test files and the mutation census. | Rerun round 2 (findings below), then land. |
| 9 | Waits for 1-8. | - |

## Review dispositions still to apply

**Phase 1** (reviewer, 07:17):
- Accepted:
  - The gate-pid wait must fall back to the bounded poll when inotify or the pidfd cannot be set up (EMFILE/ENOSPC), and must cap each poll at a short safety interval.
  - The scan settle deadline must not cut off entries that are read late: start the deadline at the first empty read, or retry the empty entries in a second pass.
  - Retire the duplicate start-time test `facts.rs` `start_time_displays_the_string_form_each_platform_keeps`, because `judge_vectors.rs` now owns that string form.
  - `docs/platform/process/spec.md:160` still says memfd. The report file moved to an O_TMPFILE because fsnotify does not fire on memfd. Update the spec line and the code comment. This needs `spec.md` in phase 1's writes (it is in the plan footprint through phase 3), or the edit goes to phase 3/5.
- Noted for the closing report: the no-pidfd path still uses a 10 ms poll (kernels before 5.3 only), and `environment_marked` may add one settle window per contained git call.
- The phase brief's "poll on the info pipe" is out of date: a pipe brings back the SIGPIPE strand fixed in `000d84d7cf`.

**Phase 8** (reviewer, 07:03):
- Accepted, to apply in round 2:
  - Move the five fixtures to an external store with `artifactDigest`.
  - Test `stateRootFromEnv` against `packages/holder-lock/contracts/state-root.vectors.v1.json`, with a comment naming why this is the one forced Node copy.
  - The Node refusal carries a reason that names `fgctl repair`.
  - The POSIX shim treats only `/` paths as absolute and refuses when the project root cannot be resolved.
  - Regenerate the census with `node scripts/git-one-door-scan.mjs --write-census`.
- Deferred to the closing report: Windows inside-project check by text only (junctions, `!`/`=` in paths).
- Rejected: the subshell fork count. The forks run only builtins, and the empty-PATH test passes.
- Deferred, needs a backlog row: `src/util/spawn-detached-fgos.mjs:78` still reads `releasePath`, outside the footprint.

## Executors

On 2026-12-02 ~07:00 gemini quota ran out (reset about 09:20). After that the gemini accounts showed as quarantined. A
provider stop does not move the run to the next executor until `261201-1536` lands. Until then, pass `--provider`
deepseek, glm or claude for quota reasons.
