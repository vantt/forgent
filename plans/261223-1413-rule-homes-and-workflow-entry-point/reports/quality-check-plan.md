# Quality check: the plan "Each rule about how work is done has one home"

Checker: a fresh session that did not write the plan or any of its phases. 2026-12-23.
Product: `plan.md` and the 17 phase files, judged as a plan. Implementation progress was not judged.

## Criteria

- `domains/coding/task-specs/shape-plan.md` (Input, Output, Gates, Verify-template).
- `core/skills/_shared/plan-contract.md` sections 2, 3, 4, 5.
- Source: `plans/discussions/ds-36yq5wi7h7-rule-homes/DISCUSSION.md` (D1 to D14, design §6, 17 criteria).
- Method: `core/skills/fgos-quality-check/SKILL.md`.

## Commands run

| command | result |
|---|---|
| `fgos coding plan check <dir>` | `ok`, rc 0 |
| `fgos coding plan check <dir> --as ready` | rc 1, one error: the Beyond-the-rule row names no `q-` id (says `pending`; expected before approval) |
| `fgos resource-check --plan <dir>` | accept, 17 units, 0 findings |
| `fgos resource-check --portfolio --plan <dir>` | collisions and layers listed; no blocking refusal seen in the head and tail of the output |
| `fgos can-i` per persona | lead: `release check` allow, `land` allow, `release run` deny; supervisor: `release run` allow |
| `git ls-tree -r -l c48ebb3c79` over both skill roots | 604,035 bytes, equals the plan's baseline |
| files named in verify commands, at the base commit | all present |
| `git grep` at base for retired names, against the plan footprint | misses are history, except one runner subcomponent spec (F9) |
| `fgos backlog show` for `261222-1720`, `261223-0703` | both `done` |

## Criteria verdicts

| criterion | verdict | evidence |
|---|---|---|
| Contract frontmatter keys | met | `plan.md` 1-101; plan check ok |
| Body headings in order, core/debt marks, Unattended and Reality check shape | met | plan check ok; `plan.md` 109-403 |
| `Mode:` token | met | `plan.md` 106 |
| Approach, concrete cases worth proving | met | Decisions 1-9; test steps in phases 2, 3, 10, 11, 13, 14, 16 |
| Risk map | not met | F4 |
| Each phase: one capability, files, decisions, verify | not met | F3 |
| Verify commands real and runnable | not met | F1 |
| Only the discussion's decisions assumed | not met | F6 |
| Authority map covers each new decision and contract | not met | F5 |
| Every host step has an argv and an executor | not met | F7 |
| Footprints disjoint per wave, waves after dependencies | met | resource-check accept |
| Whole suite never inside a phase | met | phase verify sections |
| Plan carries the discussion's 17 criteria and D1 to D14 | met | criteria 1-17 match §6; D-rows mapped to phases 1-13 |
| Criteria are checks a stranger can run | met in form; weak | F8 |
| Plan is safe at each land point | not met | F2, F10 |
| Reality check by a reader that did not write the plan | met | `plan.md` 313-381 |

## Findings

| id | severity | route | evidence | disposition |
|---|---|---|---|---|
| F1 | P1 | patch | Phase 7 verify runs `test/scripts/build-domain-registry.test.mjs`; phase 16 step 5 deletes that test and its script, and phase 16 is wave 4 while phase 7 is wave 11. The command cannot run when phase 7 does | open |
| F2 | P1 | decision-needed | Phase 3 step 6 makes the door refuse `contextApprove`; it lands at phase 15. At base, `fgos-coding-exploring/SKILL.md:106` tells sessions to ask that gate, and the skill goes only at the phase 9 land, after a release. Between the two lands a shipped skill calls a refused gate. Phase 15 says the land is "readable both ways" (data only) | open |
| F3 | P1 | patch | Phases 4-6 and 8-17 give their files as "The footprint of phase N in plan.md" (phases 13-17 and others), against contract §4 "from the file alone"; most phase files name none of the decisions D1-D14 they carry (output of `shape-plan`) | open |
| F4 | P1 | patch | No risk map (component, how risky, what would prove it; `fgos-coding-planning/references/approach-and-shape.md:15`). "Risks and rollback" is prose with no proof per risk | open |
| F5 | P1 | patch | Authority map has no row for the loosening guard (a new decision, phase 16 step 4), proof kind `plan-check` (phase 14), or task-specs `shape-discussion` and `check-plan` (contract §3 item 4) | open |
| F6 | P1 | decision-needed | Decision 9, criteria 18-19 and phases 16-17 are in no discussion decision; the source is "owner, chat" and row `p-gjqhiupqk3`. The criteria header says "Numbered as in the discussion, where the owner approved the marks", which is false for 18 and 19 | open |
| F7 | P1 | patch | Phase 9 step 1 requires checking the active release on every machine; phase 17 step 2 requires a proof "from a head session". Neither is in Host steps with an argv and executor | open |
| F8 | P2 | patch | Criterion 6 ("started automatically") omits `--test supervision_verbs`, where phase 11 puts that proof; criterion 17's filter `propose` need not select the blocked-check tests of phase 14; criterion 1's commands cannot show "what the session really uses" | open |
| F9 | P3 | patch | `docs/platform/runner/subcomponents/h-f34e0d170d89/spec.md:60` names the skill phase 4 deletes; the file is in no footprint | open |
| F10 | P1 | patch | Phase 3 step 2 stores `shape` even when a caller writes `exploring`, so shared-record values change from the phase 15 release. The warning (changelog, row for older machines) is only at phase 9 (step 3, step 4); phase 15 step 3 does not mention it, although the Risks section says older releases mishandle `shape` | open |
| F11 | P3 | defer | Phase 11's `Parked:` line and the Risks text still wait on `261222-1720` and name `261223-0703` as running; both are `done` in the record | open |

Verdict: findings (open P1: F1 to F7, F10).

## Not checked

- No test, build or cargo command was run; verify commands were checked only for named files and order.
- Authority row ids were not each re-located; the plan check was trusted for them.
- Whether the Reality check's 41 accepted findings were all really applied (spot reading only).
- Whether removal of rules loses text, the size guide per skill, and the D9 claims about the Rust code.
- F2 rests on the plan text and the base-commit skill; the gate was not called. F10 was not checked against code.
- Full portfolio resource-check output was not read line by line.

## About the skill

- Severity: "a criterion the product does not meet ... is `P0` or `P1`" forces a cosmetic contract miss to block, and
  nothing says when P0 rather than P1, or what P2 and P3 are for. F3 and F4 are P1 only because of that sentence.
- `route` values (`patch`, `decision-needed`, `defer`) have no meaning in the skill or in `review-item`.
- Criteria: it says Output, Gates, Verify-template, but not what to do when the task-spec delegates to another contract,
  or whether the source discussion is itself criteria. The caller had to say so.
- A plan as product: no pointer to the plan checks of the coding validating skill (reality gate, four draft-plan
  checks), and no word on which check mode (`--as ready` or not) applies to a draft.
- A partly implemented plan: nothing says which commit counts and existence checks are read against.
- Answer shape: no report skeleton for the per-criterion verdicts, and no place for it beyond "answer with the table".

## Dispositions (the session that ran the phase)

F1 to F11 deferred to the lead of the plan: the plan and phase files are not files of the phase that asked for this check.
"About the skill": accepted in `fgos-quality-check` (criteria sources, partly carried out products, severity, routes, answer shape).
