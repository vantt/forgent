# Closing report: coach transcript read grant (phases 1-4)

Plan `plans/261218-1003-coach-transcript-read-grant/`, branch `plan/cgrant-int`, rebased on `origin/main` at
`6928173420` (no conflict; the census needed no regeneration). Phase commits after the rebase: `861dae19a2` p1,
`c183700128` p2, `0a4c9ccb7f` p3, `9deffc715e` p4 (live case, changelog fragment, regenerated surfaces), and the
commit carrying this report. The plan stays `draft`; land and push are not done here. Owner answer A on
`q-njdhpfyb64` covers the one beyond-the-rule item (the widened trust boundary).

## Acceptance criteria

| # | Mark | Status | Evidence |
|---|---|---|---|
| 1 | core | met | `cargo test -p fgos-execution-engine --test confinement_policy project_transcripts`: 4 passed |
| 2 | core | met | `cargo test -p fgos-execution-engine --test all confinement_driver::project_transcripts`: 1 passed in a real bwrap sandbox (`/usr/bin/bwrap`, the probe did not print its skip line). The plan's literal `--test confinement_driver` does not exist; the driver tests live in the `all` target |
| 3 | core | met | `cargo test -p fgos-session-host --test permissions`: 25 passed |
| 4 | core | met | `cargo test -p fgos-execution-engine --test transport_round a_heads_requirement`: 1 passed; `cargo test -p fgos --bin fgos head_session`: 30 passed |
| 5 | core | met | `cargo test -p fgos-observe --test all transcript_citations`: 6 passed |
| 6 | core | met | `rg -n 'maxTranscriptsPerRun' core/skills/fgos-coach/references/curation.md`: lines 5 and 49; `rg -c 'Not done: reading transcript'`: no match |
| 7 | core, live-proof: lead | follow-up | written, not run; see Live-proof follow-up |
| 8 | core | met on merge evidence | specs: `docs/platform/agent-confinement/spec.md` (p1), `docs/platform/session-host/spec.md` (p2), `docs/platform/observe/spec.md` (p3); fragment `changelog.d/261218-1003-coach-transcript-read-grant.md`; `npm run build:skills` regenerated `.agents/skills` and `plugins/fgOS/skills` for `fgos-coach`, a second run left no drift. No new red against the branch point (see Checks). `fgos release check --worktree` is the lead's host step at land, not run here |

## Checks

- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Crate suites, `--no-fail-fast` where the first run went red: fgos-execution-engine 444 passed, fgos-session-host
  148 passed, fgos-observe 210 passed, fgos 1275 passed and 2 red (below).
- `fgos coding authority check --diff origin/main`: ok, 0 new violations (20 old, none on a touched file).
- `node scripts/git-one-door-scan.mjs --root .`: 0 undeclared sites.
- `node scripts/check-decision-citation-drift.mjs`: no new findings (76 baselined).
- `fgos coding plan check plans/261218-1003-coach-transcript-read-grant`: ok.
- `node --test test/live/coach-run.live.mjs`: both cases load and skip by name without `FGOS_LIVE_COACH=1`.
- `fgos coding verify --base origin/main` (tree `2e63b0817c`): authority, fmt, citations pass; tests exit 101. Node
  912 tests, 867 passed, 44 failed; a second Node block 81 of 81; Rust stopped on `wiring::mailbox_body`.

### Red classification

Every red was rerun alone on the branch, with the same `CARGO_TARGET_DIR` and `TMPDIR=/var/tmp/cgrantint`. None is
red alone, so none is this plan's and none is trunk red; no branch-point rerun was needed to tell them apart.

| Red | Where | Alone on the branch | Class |
|---|---|---|---|
| 43 Node tests in `test/git/land`, `scoped-commit`, `worktree`, `land-recovery`, `test/runner/worktree-ports` | verify | 79 of 79 pass | environment: 32 fail with `git-addon-unavailable: digest mismatch` (`scripts/lib/native-door.mjs:57`), the rest are downstream assertions of the same runs; the native addon changed under the full-suite run. Friction recorded, class `verify-addon-digest-race` |
| `test/git/e2e-consumer-noncoding.test.mjs` (business-discussion on a detached HEAD, exit 11) | verify | 2 of 2 pass | load flake (named as trunk-flaky in the earlier phases' notes) |
| `wiring::mailbox_body::...a_missing_ref_or_blob_is_expired` | verify, crate run | 5 of 5 pass | load flake (known) |
| `supervision_verbs` `a_full_tick_defaults_a_due_question_once...` (`deadline: must be later than now`) and `wake_with_no_live_supervisor...` (an extra head session) | crate run | 52 of 52 pass | load flake (timing) |
| `assignment_runner::the_attempt_lock_is_lent...` (engine), `store_lock_multiprocess`, `store_door` (observe) | first crate run only | pass alone and in the `--no-fail-fast` rerun | load flake; `store_lock_multiprocess` is the trunk flake named in the phase notes |

The plan touches none of these modules.

## Live-proof follow-up (criterion 7)

One named follow-up, owner **lead**: run once on the activated release, after this plan lands and a release carrying
it is activated:

```
FGOS_LIVE_COACH=1 node --test test/live/coach-run.live.mjs
```

The same run proves `p-hytojcrndt` (a coach session runs confined on the activated release and lands its report): the
first case of the file is that row's proof, the second is criterion 7 here. Fold this follow-up into `p-hytojcrndt`;
the lead asks the secretary to note criterion 7 of this plan on that row rather than open a second one (not yet asked from this phase). Not run here because
a live coach spends model tokens and lands on a real origin.

What the second case does: a fixture project with `coach.maxTranscriptsPerRun: 2` (`fgos config set`) seeds three
transcripts, a duplicate memory pair, two contradicting memories dated 2026-11-02 and 2026-12-05, and a private phrase
under `~/.claude/projects/<encoded fixture>/`; it asserts one memory version under
`.fgos/observe/private/coach/<run>/memory/` with the duplicate once, a `CONFLICT:` line naming both memories and two
dates, the input `memory/` byte-identical, at most 2 notes, and the private phrase absent from every landed report.
The seeded directory and the fixture are removed in `finally`. Risk for the live run: the coach picks its needles in
`SKILL.md` step 3 from friction and the views; a fixture with no friction may lead it to choose no memory, in which
case the case fails on "one proposed memory version" and the fixture needs a friction record that names the memories.

## Deviations

- **Phase 1 out of footprint:** `packages/execution/engine/src/confinement/policy/shape.rs`,
  `.../driver/bwrap.rs`, `.../cleanup/probes/ports.rs`, `.../policy/mod.rs`. The grant needed its shape field
  (`drafts`), the bwrap driver's admission of the grant on head-session launches and its bind-back treatment, one
  probe port line and the module export. All inside the confinement component that owns `resolver.rs`; the authority
  check shows no new violation.
- **Phase 1 reads the account inventory:** the resolver adds the login stores of `machine_login_stores` (the
  project's `runner` accounts) to the input's `login_stores` and `<home>/.claude`, reading the config for it; an
  unreadable config leaves the inventory out. The plan named only `MachineRootsInput.login_stores`; the inventory was
  needed because production does not feed those stores to the resolver (follow-up 1).
- **Criterion 2's command:** the plan writes `--test confinement_driver`; the real target is `--test all
  confinement_driver::project_transcripts`.
- **No `.claude/skills` or `.claude/agents` change:** `build:skills` regenerates no tracked file there for the coach
  (no `coach.md` agent projection exists on main either).

## Named follow-ups

1. **Production login-store masks never reach the resolver.** The `{loginStore}` masks of production launches are
   never fed into the confinement resolver's input, and `confinementRoots` sits under `context` in the request while
   the resolver reads it at the top level. Pre-existing, not caused by this plan; phase 1 worked around it by reading
   the account inventory itself. Needs its own row (area agent-confinement).
2. **`fgos config explain` gives no effective value.** The curation procedure has to read `data.current.layer` and
   then the line of the file that layer names to learn `coach.maxTranscriptsPerRun`; inside a sandbox that file may be
   unreadable, and the coach falls back to the standard. Friction was recorded in phase 3. Needs its own row (area
   config).
3. **Addon digest race under the full Node suite** (friction `verify-addon-digest-race`): 43 git tests went red only
   in the full verify run.
