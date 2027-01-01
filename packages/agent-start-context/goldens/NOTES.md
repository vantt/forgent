# Golden openings and agent files

What heads and agent files received at start before the producers moved to the composer
(`docs/platform/agent-start-context/spec.md`). They were recorded from the Node producers of that time (the head
opening in `apps/fgos/src/wiring/head_session/start.rs`, the persona and on-wake renderers in `src/runner/agent-definitions.mjs`,
`projectAgentMarkdown` in `scripts/project-agents.mjs`), which are deleted; `cases.json` lists the inputs and the base
commit. The owning proof is now `packages/agent-start-context/rust/tests/goldens.rs`: it composes every case through
`compose` and compares it byte for byte. A golden changes only by hand, for one of the changes below, named here.

- `opening/<persona>-<variant>.txt`: one head opening per head persona (secretary, supervisor, shaper, planner, lead),
  plain and with a task, a handoff and a question.
- `opening/shaper-plain-outside.txt`: the `shaper-plain` opening with one held outside unit (`outside:agentkit/development-rules`, inline, `when: persona = shaper`) placed after the start ritual. It is new with the composer's outside placement, not a recapture; `goldens.rs` also checks that another persona's opening has no outside text.
- `agent-file/<persona>.md`: one `.claude/agents` file per persona definition.

Worker prompts are not here. Their persona block is owned by the host's `section_tests`
(`apps/fgos/src/wiring/unit_run_host/persona.rs`, the seven cases that owned the Node renderer), and the rest of a
worker prompt and brief by the execution vectors (`packages/execution/engine/tests/assignment.rs`).

- The `lead` openings and agent file were changed by hand on 2026-12-25 with `core/agents/lead.yaml`: a lead writes
  its own plan branch, and does the work of a plan whose workflow gives it to the lead.

## The three changes the composer is allowed to make

Phase 5 must reproduce every golden byte for byte, except:

1. The empty `domains/<domain>` in a head's text is filled in with the domain of the head's bound item.
2. The preamble is worded for heads instead of workers.
3. The handoff appears once instead of twice (today it reaches a successor through the opening and through the
   SessionStart text).

Any other difference is a regression. A golden regenerated for one of these three names the change here.

## Recaptured

- 2026-12-29: the `shaper` agent file and openings, because `core/agents/shaper.yaml` now says a shaper makes its own
  discussion when opened on a row and splits one only with the owner's yes, and no longer that it lands its branch only
  once.
- 2026-12-28: the `lead`, `shaper` and `supervisor` agent files and openings, because their personas now say that a lead and
  a shaper keep backlog rows through the work-item door and that the supervisor restarts only a gone lead.
- 2026-12-25: the `researcher` agent file, because `core/agents/researcher.yaml` lists `fgos-coding-investigating` again
  (the `investigate-cause` task-spec requires an agent type that provides it).
- 2026-12-25: the `lead` agent file and openings, because `core/agents/lead.yaml` gained the small-fix bound.
- 2026-12-25: the `researcher` and `lead` agent files and the `lead` openings, because `core/agents/researcher.yaml` no
  longer lists coding skills (the coding workflows name them) and `core/agents/lead.yaml` no longer speaks of git
  worktrees.
- 2026-12-23: the `code-reviewer` and `researcher` agent files, because their definitions name the skills the coding
  workflows name (`fgos-quality-check`, `fgos-coding-investigating`).
- 2026-11-27: the four `lead` openings, because `core/agents/lead.yaml`'s `on_wake` changed in `ecc52ee39` (a park is
  raised as an event, never a commit). Captured again from today's producers before any producer moved.
- 2026-11-27: the five `<persona>-handoff` openings, for change 3. The handoff text (the fixture in `cases.json`) is now
  the last section of the opening, from the `rotation-handoff` contributor. The ritual's first line says so and keeps
  the file path, and the SessionStart hook no longer prints the handoff.
- 2026-11-27: `shaper-task-coding`, new, for change 1: the `shaper-task` opening of a shaper whose discussion names
  `domain: coding`, with `domains/<domain>/` filled in. No other byte differs.
- 2026-11-27: the secretary, supervisor and shaper agent files and their openings (16 goldens), because
  `core/agents/{secretary,supervisor,shaper}.yaml` replaced the decision boundary "Anything outside the approved frame
  (scope and budget set at approval)" with "A change to an approved goal: outcome, acceptance, a standing constraint, or
  an owner order" (the when-to-ask rule in `core/skills/_shared/decision-question.md`). Only that line differs.
- 2026-11-27: the shaper agent file and its five openings (6 goldens), because `core/agents/shaper.yaml`'s
  description now says the shaper saves each round on its own discussion branch in its own worktree and lands that
  branch once (plan 261125-1557-shaper-worktree, phase 5). Only the description text differs.
- 2026-11-28: the secretary, supervisor and shaper agent files and their thirteen openings (16 goldens), because
  `core/agents/{secretary,supervisor,shaper}.yaml`'s `must_escalate` line now points at
  `owner-communication.md#when-to-ask` (the communication standard, plan 261122-1950-owner-communication-standard).
  Only that line differs.
- 2026-12-15: the secretary and supervisor agent files and their openings (10 goldens), because
  `core/agents/{secretary,supervisor}.yaml` now name their verbs as a persona of
  `packages/session-host/contracts/head-permissions.v1.json` instead of a `GRANTS` row of the Node module the native
  head start replaced (plan 261124-1026-harden-next-round, phase 1f). Only that sentence differs.
- 2026-12-23: the planner and placeholder agent files and the four planner openings (6 goldens), because
  `core/agents/{planner,fgos-placeholder}.yaml` dropped the exploring skill: the planner no longer locks decisions and its
  summary names the planning stage only. Only the description, the summary and the skill list differ.
- 2026-12-23: the planner agent file and its four openings (5 goldens), because `core/agents/planner.yaml` now cites the
  discussion's decisions instead of the retired per-feature context file. Only the style and one escalation line differ.
- 2026-12-23: the lead agent file and its four openings (5 goldens), because the lead skill was retired:
  `core/agents/lead.yaml` loads the workflow doctrine, `on_wake` keeps only the obligation not to end a turn idle, and the
  lead's first step (`head-first-step-lead`) says to find the workflow of the bound plan and follow it.
- 2026-12-25: the lead agent file and its four openings (5 goldens), because `core/agents/lead.yaml` also loads the
  `fgos-leading` lead skill. Only the skill list differs.
- 2026-12-25: the `shaper` and `planner` agent files and openings, because `core/agents/{shaper,planner}.yaml` also
  load the `fgos-leading` lead skill. Only the skill list differs.
- 2027-01-01: every opening, because the `head-start-ritual` unit reads the work in flight with
  `fgos backlog query ready` instead of `plans/backlog.md`. Only that line differs.
- 2027-01-01: the secretary agent file and its four openings (5 goldens), because `core/agents/secretary.yaml` answers a
  status question from the record, not from printed files. Only the description and two decision-boundary lines differ.
