# Phase 7, last run: dispositions of the validation

Case `wf-run-1798011551294-acc00c50`, frame of owner answer q-etiexpazye (A).

| Run | Finding | Disposition |
|---|---|---|
| unit-run-1798008894341-a59d00aa (review of 4cbc56d5e7) | the committed `rules.json` is stale | Accepted; the last run fixes it. |
| unit-run-1798011637708-8877e93b, unit-run-1798011848830-97d283ec | `rules.json` must be unhidden and clean at launch | Accepted and met: `git ls-files -v` prints `H` and `git status --short` is empty in the `-close` worktree. |
| the same two | no row of the retired `backlog classify` may stay after the merge | Accepted: goes into the run's brief and the lead checks it. |
| unit-run-1798012138235-a62779dd | 29 manifest leaves have no `effect` | Rejected. A leaf is a sub-command, or a command without sub-commands (`test/cli/fgos-manifest.test.mjs:55`). Counted on 4cbc56d5e7: 167 leaves, 0 missing. The 29 are commands that have sub-commands, and the key-set test in the same file forbids `effect` there. |

The first two runs settled as failures only because the red-team seat's openai account had no quota. The gemini, deepseek and
glm pools had none either, so the later validations ran with one seat, with the reason recorded in the case.

## The merged tree 6406c73793

The openai red-team seat of unit-run-1798012479020-96e918fa gave no review, so an independent read-only reviewer read the whole
branch against main. The xai seat passed the merge.

| Finding | Disposition |
|---|---|
| Gate on 4cbc56d5e7: `every door row holds` is red, `permissions.rs` names `command-manifest.json` outside the declared door | Accepted. The permission table is a second, legitimate reader (verb names and `effect`, no help text), so the door row declares it. Footprint widened for that one file. |
| Same gate: the staged projection test is red | Fixed in 6406c73793 (`rules.json`). |
| Same gate: `the_receipt_hook_reads_the_stream_even_when_the_local_view_has_no_answer` failed once | No file of this plan touches it, and `cargo test --workspace` on 6406c73793 passed. The final gate decides. |
| Review 1: the texts promise a rebuilt addon, but the keeper rebuilds only the main checkout's | Accepted, text fixed. |
| Review 2: a case closed while an attempt is live loses its "left alone" record | Accepted, fixed with a test. |
| Review 3: two addon builds can overlap if the keeper dies between two writes | Deferred: one extra build, no corruption. Named debt in the closing report. |
| Review 4: `can-i` says `ask` for the bare `fgos identity` | Deferred: advice only, the call runs. Named debt in the closing report. |
| Review 5: the supervision spec still says the lead hands a kept worktree to the supervisor | Accepted, noted as superseded. |

## The fixes c59a280356

| Finding | Disposition |
|---|---|
| Review: `docs/platform/component-boundary.md` (door count of `session-host`) is rendered but not committed | Accepted. Footprint widened; the last write run commits it. |
| Review: a done plan's case whose attempt died without a settle stays open for good | Accepted as a limit, not fixed: releasing dead reservations is a new mechanism. The keeper names it `reservation-live` on every run and `fgos workflow close` by hand still closes it. Goes in the closing report. |
| The run's own `cargo test --workspace` was red (exit 101); the runner kept no output | Open until the final gate. The lead's run of the workspace on this tree passed `questions_hook` and all 72 tests of `supervision_verbs`. Its red tests are in suites the change does not touch, and the messages read so far name the lead's cage: a hidden PID namespace, no systemd user bus, the head's own environment. |
| `every door row holds` | Green on this tree. |

## The final merge 2930046d45

Red-team (openai, quota back) passed twice; the xai reviewer passed round 1.

| Finding | Disposition |
|---|---|
| xai, round 2: the branch lacks two commits of main | Rejected: they change only another plan's files and no path of this branch, so the land's overlap check ignores them. |
| The run's `cargo test --workspace` was red after 73 s | Not a code fault, by the producer's account: a compile error for methods that exist in the source, from stale artifacts in the shared seat target. Rebuilt, the four packages and `supervision_verbs` (73) pass; the reviewer repeated both with its own target. The gate decides the rest. |

## The gate on c59a280356 (ticket c-34186-1798013706456)

All Node tests are green. Five Rust tests are red, and the gate labels the check introduced:

| Test | Cause |
|---|---|
| three `authority_verb` tests | `component-boundary.md` was not committed; it is in 2930046d45. |
| `two_adds_of_one_idea_at_once_...` | Known flaky, a lock timeout under load: row `p-ln6kvsltgm`. |
| `fast_lane_lands_one_plan_commit_...` | Known flaky, the third call succeeds: row `p-jad2fnogoq`. |

`the_receipt_hook_reads_the_stream_...`, red in the gate before, is green here.

## The merge run of case wf-run-1798033464756-80281c15 (owner answer q-sygyxsd22h, A)

The closing gate c-575031-1798023803798 on tip 2930046d45 is green on all four checks with `noNewRed: true`. Nothing of the
plan's own work is left. Main moved after that tip and changed files the branch also changes, so the land door refuses
(`land-base-overlap`) until main is merged in. This case carries that one merge run, at most three writing runs in all.

What the run does: started with `--sync main` in the `-close` worktree, it keeps both sides in the hand-written files,
gives every manifest leaf main added an `effect`, and runs the regenerate chain twice.
- Hand-written overlap: `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
  `core/instructions/ready-plan-runs-unattended.md`, `core/skills/fgos-supervisor/SKILL.md`,
  `docs/platform/supervision/spec.md`, `packages/host-runtime/contracts/command-manifest.json`. Generated overlap: `AGENTS.md`,
  the skill copies, `packages/git/contracts/mutation-census.v1.json`, `.fgos/instructions/effective/rules.json`.
- In `ready-plan-runs-unattended.md`, main's new opening and "Beyond the rule" text stay, and so does this branch's
  "Cleanup is fixed" paragraph: they are different paragraphs.

| Run | Finding | Disposition |
|---|---|---|
| unit-run-1798033560444-ca95d989 (validation, three seats) | pass, but the case refused `plan-validated`: one citation was a line range | Form only. Repeated by one seat; friction recorded. |
| unit-run-1798033886147-de14e22b (validation) | ready with constraints: clean worktree and `H` mark; whole side for generated files; the gate on the new tip decides | All three accepted and met or in the run's brief. |
| unit-run-1798034032178-c5fdade9 (merge), red-team on 76163a30f3 | no concrete failure | - |
| the same run, reviewer | overlap and generated files are right; two newer commits of main are missing | Rejected as a defect: they change only plan texts of `261223-1413` and no path of this branch, so the land accepts them. The run's second round follows anyway. |
| the same run, round 2 | red-team: no concrete failure; the producer changed no file | The tip stays 76163a30f3, the tip the closing gate runs on. |
| the same run, verify | `cargo test --workspace` red in the worker's sandbox; 11 failures in `-p fgos --test all`, not proved at the branch point | Settled by the closing gate c-589061-1798035802451: all Rust suites green on 76163a30f3. |
| unit-run-1798037412424-14edc9db (refresh) | settled `findings`, exit 14; the producer passed | The verify `cargo test --workspace` was red (exit 101) in the sandbox, as in the run before; its output was not kept. No Rust file differs from the gated tip, where the Rust suites are green. The run had one seat; the lead compared its result with the gated tip, see the closing report. |
