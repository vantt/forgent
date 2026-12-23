# Quality check: `domains/coding/workflows/shape.yaml` and the eight coding workflows

**Checker:** a fresh session that wrote none of the products. Trial run of `fgos-quality-check`.
**Verdict:** findings. One open P1 (F1, on `retro`'s task-spec). `shape.yaml` itself has no P0/P1.

## Criteria used

`fgos-quality-check`, section "A workflow file, task-spec, skill or persona": the six placement questions and the rest of
`core/skills/fgos-workflow/references/quality-standard.md`. A workflow file has no task-spec of its own, so the request's
two second-pass questions (expert skill; no engine syntax in named skills) complete the criteria.

## `shape.yaml`, criterion by criterion

| Criterion | Verdict | Evidence |
|---|---|---|
| Every activity reaches task-spec, skill, role, in, out; names resolve | met, except F3 | The three task-specs exist; each `requires-skill` equals the operation's `skills` |
| Each name is the one the session really uses | not met (F2) | `core/agents/shaper.yaml:29-30` loads `fgos-shaping` only |
| `input`, `output`, `runner` state what happens; route agrees | not met (F5) | Route `discussion:open -> coding/shape` and `stage: shape` agree; `output` omits pause |
| Milestones name subject, evidence, acceptor | not met (F6) | Line 38 |
| Activities enter and produce; `closure` reachable | met | `request-received -> shape-discussion -> decisions-locked` |
| Each `should` carries a reason to deviate from it well | met, thin | Line 47; not raised |
| `must` rows name a check; wishes under `unenforced` | met (none declared) | |
| Step names its expert skill | met | Line 16 |
| States what is allowed, not one fixed order | met | |
| Small: nothing unused | met | Three activities, all routed |
| Six placement questions, sentence by sentence | met, except F9 | No method or task standard restated in the file |
| Compiled form agrees | met | `compiled.json` `shape` block read against the YAML |

## The eight files

| Workflow | Names a skill, or says none | Is it the one a session would use |
|---|---|---|
| cleanup | says none (lines 4-5) | yes, commands only; see F10 |
| deliver | `fgos-coding-delivering` | yes; operation skills match their task-specs |
| discover | `fgos-coding-discovering` | yes |
| investigate | `fgos-coding-investigating` | yes |
| plan | `fgos-coding-planning` | yes (`planner.yaml` lists it, and `-validating`) |
| retro | `fgos-coding-knowledge` | yes, but its task-spec contradicts it (F1) |
| review | `fgos-quality-check` | yes (`code-reviewer.yaml` lists it) |
| shape | `fgos-coding-shaping` | not proven for a head start (F2) |

Engine syntax: `rg`-style search for `fgos workflow|run|dispatch` over the named skills and task-specs found no case or
activity syntax in any skill. Leftovers are F7 (skill reference) and F8 (task-specs).

## Findings

| id | sev | route | evidence | disposition |
|---|---|---|---|---|
| F1 | P1 | patch | `task-specs/compound-learn.md` Output asks for a Diataxis end-user document and a regenerated docs index; `skills/fgos-coding-knowledge/SKILL.md` says it never writes a document per item and grows claim units. Input "`delivered` item" also differs from `retro.yaml` input (done plan). Its `advise` row has no operation in `retro.yaml`. A worker following the task-spec acts wrongly. The text predates this branch (last change 56b345b905) | open |
| F2 | P2 | patch | `shape.yaml:16` names `fgos-coding-shaping`; the head is `shaper`, whose skills are `[fgos-shaping]`; `fgos-shaping/SKILL.md` only mentions the overlay, never says to load it. Coding rules (authority locate, source anchors, planning hand-off) can be missed | open |
| F3 | P2 | patch | `answer-question`: `shape.yaml:28` and the task-spec header name `fgos-coding-shaping`, but the task-spec's Collaboration row says "no skill exists for this task today" and the skill never mentions it | open |
| F4 | P2 | decision-needed | `resolve-question` uses `fgos-researching`, which requires appending `docs/history/<feature>/RESEARCH.md` every round; the shaper persona never edits outside `plans/discussions`, and the activity says `effects: none` | open |
| F5 | P2 | patch | `shape.yaml:8-9` output is only `discussion:settled`. `fgos-shaping` Exits also ends `paused` (closure then not reached), and it opens backlog rows, with no `{ items: discoveredFrom }` as in `discover.yaml` | open |
| F6 | P2 | patch | `shape.yaml:38` evidence "discovery verdict unclear": a bug's open discussion comes from `coding/investigate` (fixes that trade off), which has no discovery verdict | open |
| F7 | P3 | patch | `fgos-coding-validating/references/reality-gate-and-matrix.md:19` repeats `fgos dispatch decide --for impact-analysis --json` (a capability probe; the same command is in the always-loaded gate rule) | open |
| F8 | P3 | patch | `task-specs/judge-ambiguity.md:11,14` carries `fgos workflow answer` and `fgos workflow start` syntax; `validate-plan.md:17,28` uses `fgos dispatch decide` as an example | open |
| F9 | P3 | defer | `shape.yaml:1-2` comments cite internal labels ("DB4", "harvest row 14") a stranger cannot resolve; the other workflow headers do the same | open |
| F10 | P3 | defer | `cleanup.yaml:26` `remove-delivered` has `operation: none`: no task-spec or role says who writes the record or in what form; the header gives only the sources | open |
| F11 | P3 | patch | `investigate-cause.md` has a `consult` row, but `investigate.yaml` declares no researcher operation or activity, unlike `discover.yaml` | open |

## Not checked

- `node --test test/setup/packaged-definitions.test.mjs test/scripts/build-domain-registry.test.mjs` did not pass here:
  `git-addon-not-shipped` (native addon absent in this worktree). No result is claimed from it.
- `cargo test -p fgos-workflow` and any engine load of the files: no cargo builds allowed; `shape` stage rejection is known.
- What a real head start puts in the shaper's brief (F2 rests on persona and skill text).
- Whether phase 13's `proof` key is due in `shape.yaml` now (Phase 4 step 4 mentions `proof: none`; the file has none).
- The skills' own quality (size, references), personas beyond their skill lists, and `core/skills/_shared` fragments.

## About the skill

- A workflow file has no task-spec, and the skill's step 1 does not say what stands in; I combined the standard and the request.
- "Also" criteria: unclear whether task-specs and skills the file names are judged in full or only checked for agreement.
- No P2 versus P3 rule; `review-item` only says which levels block. `route` values are listed but not defined.
- The answer format borrows `review-item`, whose `verdict`, diff and verify refs do not fit a standing file; no report shape is given.
- The quality standard's "Check before you finish" needs cargo and the native addon; the skill does not say what to report when a verify cannot run beyond "not checked", for example whether that blocks.
- Six questions "per sentence" has no stated way to show evidence for sentences that pass.

## Dispositions (the session that ran the phase)

F1 accepted: `compound-learn.md` now says what the knowledge skill does; not rechecked by an independent reader.
F2 to F11 deferred to the lead of the plan: none blocks, and F2 and F3 reach files outside this phase.
"About the skill": accepted, `fgos-quality-check` now says what stands in for a task-spec, what each severity and route means, the answer shape and what an unrunnable check is.
