# Closing report: any agent row and planner claim (2026-11-30)

All five phases are on main and the full gate is green on the integrated tree. `fgos release check --worktree
<p05>` (ticket `c-16405-1796050287568`) ran `npm test` (exit 0) and `cargo test --workspace` (exit 0) on tip
`974bb30c9a`, which is main `f2d888a698` plus the two phase-5 gate-fix commits.

## What landed

| phase | landed as | note |
|---|---|---|
| 1 near-duplicate search | `366dbcc63f` | see `phase-01-near-duplicate-search.md` |
| 2 planner claim on origin | `62b56e2850` (branch `p02r`) | review dispositions in `lead-261130-1126-paused-state.md` |
| 3 backlog add door | `a27305685b` | review dispositions in `lead-261130-1946-phase-03-review-dispositions.md` |
| 4 doctrine | `ab4d7c0a60` | byte-identical to the checked text of worktree `-p04r`, except that the secretary skill's `backlog add` row moved from the two-column local-verbs table into the socket table |
| 5 integrate and gate | branch `any-agent-row-and-planner-claim/p05` | `f2894d6961` and `974bb30c9a` |

## Gate fixes in phase 5 (footprint widened under criterion 13)

The first release check (ticket `c-7639-1796047391138`) failed in four places, which needed two fixes:

- Phases 2 and 3 left three test files behind (widen `7318a2c914`). `test/cli/subcommand-flag-drift.test.mjs` did not
  know the native `backlog` verb. The committed envelope vector `test/rust-host/vectors/envelope/version.json` lacked
  `backlog`, which also failed the Rust test `fgos-distribution` `test_vector_parity_version`. And
  `test/session-host/head-request.test.mjs` started a planner in a fixture that is not a git repository, so the
  real claim refused it with `land-root-not-a-repository`. The fixture now passes a `claimPlanner` port, as
  `head-start.test.mjs` does.
- A red main not caused by this plan (widen `f2d888a698`, raised to the supervisor as event `8c8e72d65c054f97`):
  `5c1b9346ad` (plan 261129-0719) added `credentialStore.resumeArgs` without updating
  `packages/execution/contracts/confinement-request/request.v1.json`. The two expected error strings now name
  `resumeArgs`.

Earlier in this wake, main was also red because backlog cleanup `b76b8c212e` left 40 `D5` citations. The supervisor
fixed that in `ec401f6b69` (event `1e31394573250876`).

## Acceptance criteria

| # | mark | evidence | result |
|---|---|---|---|
| 1 | core | `backlog_add`, `portfolio_check`, `fgos-session-host --test permissions`, all inside `cargo test --workspace` (green) | met |
| 2 | core | `backlog_add`, `fgos-agent-context-engine` (green) | met |
| 3 | core | `backlog_add` (green) | met |
| 4 | core | `fgos-run-supervisor --test head_request` (green) | met |
| 5 | core | supervisor and secretary skills create rows with `fgos backlog add --input -`, and `session write` stays for edits; `npm run build:skills` left no diff in the phase-4 worktree | met |
| 6 | debt-ok | the lead (line 108), shaping (69), coding-planning (148) and coding-shaping (50) skills tell the head to open its own row with `fgos backlog add` | met |
| 7 | core | supervision spec §4.3 (lines 173-178) and the verb table (137) state the verb, caps, refusal codes, `createdBy` and `dup-check-skipped`; `changelog.d/261130-0940-backlog-add-door.md` exists | met |
| 8 | core | `supervision_verbs`, `head-start.test.mjs` (green) | met |
| 9 | core | `supervision_verbs` (green) | met |
| 10 | core | `supervision_verbs`, `head-start.test.mjs` (green) | met |
| 11 | core | `fgos-supervision --test discussion_source` (green) | met |
| 12 | debt-ok | the supervisor skill (lines 151-159) and spec §1.2 (line 74) state the claim; `changelog.d/261130-0940-planner-claim-on-origin.md` exists | met |
| 13 | core | release check `c-16405-1796050287568`, green | met |

No `debt-ok` remainder, so no backlog row is needed.

## Not done: the threshold probe (phase 5 step 3)

Step 3 asked for three `fgos backlog add` probes in a scratch clone, as evidence for the plan risk "Threshold
carried over". This confined lead could not run them. The verb is forwarded to the host, which cannot see a
scratch clone in the lead's sandbox (`not a git repository`). No read-only door returns the row nearest-scores, and
probing live main could land a junk row if a probe is not refused. The risk stays open, and no criterion depends on
it. Measuring it needs an unconfined shell: run the three inputs against a clone whose origin is a scratch bare
repository.

## Cleanup for the supervisor

- `/home/vantt/projects/forgent-worktrees/261130-0940-any-agent-row-and-planner-claim-p04` and `-p04r` hold
  replaced phase-4 drafts. p04c, which landed, replaces both. Each is dirty with uncommitted text, so remove them
  only after confirming that text is the replaced draft.
- `-p02` (branch `any-agent-row-and-planner-claim/p02`, tip `f4ce1b5692`) is not an ancestor of main: phase 2
  landed from its replacement branch `p02r` (`62b56e2850`). It is replaced work, so `--delivered-to` will refuse
  it. List it as an unmerged branch for a person to delete.
- The phase-5 worktree goes when its land removes it; any worktree the land keeps is named in the raise.
