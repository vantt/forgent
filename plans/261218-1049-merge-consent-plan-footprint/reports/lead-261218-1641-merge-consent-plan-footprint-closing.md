# Closing report: merge consent asks only about what the admitted plan did not show

Branch `plan/mcpf`, rebased on `origin/main` at `f6e4ea1831`. Plan and phases stay `status: draft`. Nothing was
pushed or landed.

## Commits

| commit | what |
|---|---|
| `196bd27c83` | plan refresh on `cb95575664`: `project.rs` joins phase 1's footprint (the basis reaches `gate show` only through the projection); criteria 1 and 2 name the `all` test target; D2 made exact (patterns of the form `<Q>/**`, each high-class write tied to the entry that names its class), which only ever asks more; the land spec's "reads no plan" line named |
| `c3f3ebb20a` | phase 1: `Hint.approved_scope` (globs plus source text, never recorded); a high merge inside the scope, naming each class, with no deletion, outside reach or raised reason decides `auto` with `approved-scope:<source>`; the projection copies an auto's reasons onto the policy grant; `Consent::Grant` boxes its grant (clippy). The owning proof of the merge decision is `tests/facts.rs`, so the new cases went there instead of `tests/decide.rs` (plan footprint updated). Spec sections 2, 5, 6 (live `iron-law` patterns), 8 and the decision entry |
| `e2f826f957` | phase 2: `land_plan` resolves `<slug>/plan` to the one running plan with that slug; the consent step reads the plan's claim base from the work-item record, `plan.md` at that base through `Inspect::read_paths_at`, its footprint through `portfolio::read_plan`, and hands it to `land_subject` as the approved scope `plan:<dir>@<base>`. `land_consent` and the Iron Law call are unchanged. Land spec and changelog fragment |
| `09711fb62c` | spec: inline the plan-local D labels (citation drift check) |

## Acceptance criteria

| # | mark | evidence |
|---|---|---|
| 1 | core | `cargo test -p fgos-human-gate --test all facts::` green. Red first on the branch point: the new cases failed (`Ask` where `Auto` was expected) before the rule existed. The cases cover inside and named (auto), one write outside, a high write outside, one deletion, outside reach, a raised reason, `packages/**`, `**`, one listed file of a class with the rest reached through a wide glob, a `**`-led class through a glob, an empty scope (each: the same reasons as without a scope), and a table over every high class pattern of the bundled standard and this repository's config |
| 2 | core | `cargo test -p fgos-human-gate --test all require::` green: the `human-gate.auto` payload carries `reasons: ["approved-scope:plan:<dir>@<base>"]`, the scope itself is not recorded, `show` returns the reason on the policy grant, an ordinary policy grant serializes no `reasons` |
| 3 | core | `cargo test -p fgos --test supervision_verbs a_land_onto_the_trunk_asks` green. Red first: before phase 2 the inside-footprint land of `demo/plan` was refused `merge-consent-missing`. It now lands with the basis on the grant; one high path inside a widen committed after the claim base is refused `merge-consent-missing` naming a `q-` id; the branch serving no plan still asks |
| 4 | core | Spec sections and the land spec are written; the fragment `changelog.d/261218-1049-merge-consent-plan-footprint.md` exists. `fgos doc locate` could not be run here: it timed out under load, and the host resolves the main checkout's index, which does not hold this branch's text before land. Re-run after land |
| 5 | core, live-proof: supervisor | Follow-up, not run: needs the activated release carrying this change and 80 commits landed through it |

## Gates

| gate | result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p fgos-human-gate --all-targets -- -D warnings` | exit 0 |
| `cargo clippy -p fgos --all-targets -- -D warnings` | exit 0 |
| `cargo test -p fgos-human-gate` | exit 0; all 36 passed, cross_store 2 passed |
| `cargo test -p fgos --bin fgos wiring::land::` | exit 0; 7 passed |
| `cargo test -p fgos --test supervision_verbs` (whole file) | exit 101; 50 passed, 2 failed (classified below) |
| `fgos coding authority check --diff origin/main` | exit 0; 0 violations |
| `fgos coding plan check plans/261218-1049-merge-consent-plan-footprint` | ok |
| `node scripts/git-one-door-scan.mjs --root .` | exit 0; 0 undeclared sites |
| `node scripts/check-decision-citation-drift.mjs` | exit 0 after `09711fb62c` (the first run found the five D labels this plan added) |
| `fgos coding test run --base`, `fgos release check --worktree` | not run: the release check is the lead's host step before land |

## Red classification

- `a_full_tick_defaults_a_due_question_once_and_a_key_of_zero_defaults_none`: it fails alone too, with
  `deadline: must be later than now [question-unclear]`. The test sets a question deadline a few seconds ahead, and at
  load average 25 the ask runs after that deadline. It is a timing flake that does not touch this change (questions
  and the supervision tick).
- `plans_hold_a_ready_plan_of_another_machine_and_show_its_running_one_as_elsewhere`: it passes alone (1/1), so it is
  a flake under load.

## Overlap

Plan `261218-1217-iron-law-refusal-from-facts` changes the same `land_consent`, `land.rs` and spec section 6. This
branch leaves `land_consent` as it is, adds one parameter to `land_subject`, and changes spec section 6 only to list
the live `iron-law` patterns. Whichever plan lands second rebases.

## Follow-ups

- Criterion 5, owner supervisor: re-measure the share of lands that ask over the 80 non-merge commits after the
  release activates, by the method of row p-i3g5mef3w7, and record it in this plan's `reports/`. This needs a backlog
  row from the secretary.
- Re-run `fgos doc locate` for criterion 4 after land.
- Trunk red to report: the `a_full_tick_defaults_a_due_question_once…` deadline flake under load.
