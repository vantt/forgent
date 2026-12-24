# Quality check: discussion ds-36yq5wi7h7 (rule homes)

Checker: a fresh session that did not write the product or its reasoning. Skill on trial: `core/skills/fgos-quality-check`.
Product: `plans/discussions/ds-36yq5wi7h7-rule-homes/DISCUSSION.md` (worktree HEAD `e1ebba43c1`). Decisions were not reopened.

**Verdict: findings** (one open P1, about the hand-off state; the design and decisions are not in question).

## Criteria used
- `domains/coding/task-specs/shape-discussion.md` (Output, Gates, Verify-template: N/A).
- `core/skills/fgos-shaping/SKILL.md`: hard rules, "`DISCUSSION.md` shape", Exits.

## Commands run
Read-only: `git log`, `git show`, `git diff`, `git grep`, `git ls-tree -r -l` (sizes and counts at `548ba2d4ce`, the last
content commit of the product, and at base `95a47330cb`); `fgos backlog show` (the discussion, `p-ujgl4hfxm4`,
`p-ccrjnfiha7`, `p-j25efa44vd`); `fgos questions show q-q2bnou3t23`, `q-cnuynahl7t`; searches of the local
`.fgos/cache/questions.json` and `event-history.json`. No tests or builds (the task-spec has no verify).

## Criteria

| # | Criterion | Verdict | Evidence |
|---|---|---|---|
| C1 | Discussion is `settled` | met | frontmatter line 4; `fgos backlog show discussion:ds-36yq5wi7h7` answers `settled`. Marker disagrees: F1 |
| C2 | Outcome, constraints, non-goals, acceptance criteria held | met | §6 lines 137, 272, 275-293; hand-off lines 14-17; constraints by reference to D1-D14 |
| C3 | Every criterion marked `[core]` / `[debt-ok]` | met | 17 criteria, all `[core]`; 16 carries `[live-proof: supervisor]` |
| C4 | Decisions in the D-ID table | met | §4, D1-D14, each with its basis |
| C5 | Owner `Approve` at stage `approve-end-state` | not met, predates rule | the only question for this discussion in the local cache is `q-q2bnou3t23` (stage `shaping`, cancelled); the gate landed 16:28 (`48f9ca89ef`), after the settle at 13:01 (`10edb0c67c`): F5 |
| C6 | Seven sections in order | met | lines 21, 26, 32, 69, 88, 135, 295 |
| C7 | §3 edited in place; settled means D-ID or listed open with its blocker | not met | F2 |
| C8 | D-ID only after more than one round | met, one exception | D1-D9, D11-D14 span two rounds per §5; D10 minted on the one round-9 answer: F6 |
| C9 | §5 append-only and timestamped | not met | entries carry a date and round, no time: F6. Append-only across commits not checked |
| C10 | §6 regenerated, coherent for a stranger, diagram | not met | two Mermaid diagrams present; D14 and D10 missing from the prose: F3 |
| C11 | §7 per task: anchor, goal, §6 excerpt, D-IDs, siblings, draft verify | not met | anchors and goals present; F4 |
| C12 | Hand-off block content | met | lines 12-19: outcome, constraints, non-goals, criteria, open point, source row. No open `q-` id is owed (none open) |
| C13 | Source row named | met | frontmatter `p-ujgl4hfxm4`; the row exists |
| C14 | Claims about the system hold (sample) | met | see below |

Claims confirmed at `548ba2d4ce` / base: `shape.yaml` names `fgos-coding-exploring` and `lock-decisions`; `investigate.yaml`
uses `fgos-researching`, `review.yaml` `fgos-coding-validating`, `cleanup.yaml` `fgos-lead`; `lead.yaml` `on_wake` lands with
`land --paths`; `fgos-coding-validating` lines 50 and 260 ban a second reader; `fix-verify-red.md:6` names the retired
`land --test`; `variants` is parsed in `definition/guide.rs`; `DEFAULT_GUIDE = "coding/deliver"`; `PLANNER_INPUTS`,
`keeper_form`; skill markdown 534,464 bytes; 10 of 25 `SKILL.md` over 10 KB; three largest 31.6, 24.5, 20.7 KB; `_shared`
133,022 bytes; workflows plus task-specs 43,767 bytes; 129 discussion directories; 1 new `CONTEXT.md` since 2026-11-01;
11 workflow or registry commits since 2026-12-01, 9 with `.rs`.

## Findings

| id | severity | route | evidence | disposition |
|---|---|---|---|---|
| F1 | P1 | patch | lines 10, 23-24, 133: file says `discussion: paused`, planner opens only when the owner reopens; the door says `settled`, plan `261223-1413` exists and its approval question `q-cnuynahl7t` was answered; §1 and §5 record no reopening. A reader of the hand-off would hold work that is under way | open |
| F2 | P2 | patch | §3 rows 3, 4, 12 still say "Tạm quyết" and row 2 "Chờ vững thêm một vòng", though D1 covers rows 2 and 12; rows 3 and 4 have neither a D-ID nor a listed blocker | open |
| F3 | P2 | patch | §6 (lines 135-293): D14 (own `investigate` skill, `review` uses the quality check, `cleanup` needs none) appears only as criterion 10; D10 (stage rename) only as criterion 8 and §7 | open |
| F4 | P3 | defer | §7: draft verify only in the expertise, one-shape and bug-milestone tasks; no D-ID on quality-check (D8), three-systems (D6), engine-tests (D9), row-for-every-discussion (D7) | open |
| F5 | P3 | defer | no `approve-end-state` question for the settle; the owner's approval of marks is recorded only in §5 rounds 9 and 16 and line 275; the gate is newer than the settle | open |
| F6 | P3 | defer | §5 entries have no time of day; D10 (line 82) rests on one round-9 answer | open |

## Not checked
- Owner words quoted in §5 and the owner's approval of each mark (no transcript read).
- Measurements tied to this machine at that time: 66 of 800 units, 33 case directories, the 37-planner and 29-case
  figures of §3 row 18, Rust and test line totals of row 31, 46 old discussions without a row.
- Questions asked from other machines (only the local cache was searched); §4/§5 append-only history; every bare
  citation against `_shared/citation-format.md`; whether the rendered Mermaid diagrams display.

## About the skill
1. Step 1 does not say what to do with a second criteria source (here the shape in `fgos-shaping`), or which wins.
2. It does not say which version of a criterion applies when the rule is newer than the product (F5).
3. "A defect that makes a reader act wrongly" is P0 or P1, but P0 vs P1 and P2 vs P3 have no test; the routes
   `patch` / `decision-needed` / `defer` are only listed. F1's severity was a judgment call.
4. No report shape or place: who checked, commands and criteria table came from the caller. `review-item` expects
   `result-1.json` with candidate-diff evidence refs, which a discussion does not have.
5. No overall verdict word is asked for in step 5; `pass` / `findings` had to be borrowed from `review-item`.
6. Step 3 assumes a format checker or verify command; a discussion has neither, and the skill does not say to record that.
7. Nothing says how far to verify the factual claims of a long product ("take no claim on faith" against dated
   machine measurements that cannot be rerun); sampling had to be chosen.

## Dispositions (the session that ran the phase)

F1 to F6 deferred to the lead of the plan: the discussion is not a file of the phase that asked for this check.
"About the skill": accepted in `fgos-quality-check` (criteria sources, severity, routes, answer shape, unrunnable checks).
