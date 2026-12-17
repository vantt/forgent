# Phase 2: Coach persona, grant, skill and start

Capability: `code:implement`. Wave 1. Depends on nothing (it names phase 1's row kind and phase 4's views by name
only). Serves the settled decisions on the coach's start, its goal compass and its output (new versions, never
in-place edits), and the coach scope and hand-off settled in `ds-cfsfcbknl6`.

## Inputs

- `plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md`, sections 3 (rows "When the
  supervisor starts the coach", "Coach budget", "Goal compass", "What the coach produces"), 4 and 6.
- `plans/discussions/ds-cfsfcbknl6-owner-communication/DISCUSSION.md` (the coach's scope and hand-off row).
- Backlog row `p-kmavlfevvu` (`fgos backlog show p-kmavlfevvu`) and its 2026-11-26 note: owner answers are precedents;
  evidence `plans/discussions/ds-jxoz3h2qgk-when-to-ask/evidence-question-classification.md`.
- `packages/session-host/contracts/head-permissions.v1.json` (personas, `inherits`, `rules`, `refuseFlags`,
  `writes`), `packages/session-host/rust/tests/permissions.rs` (owning proof of rows and inheritance).
- `apps/fgos/src/wiring/head_session/start.rs` (persona resolution: `core/agents/<persona>.yaml`, `head_cage`).
- `core/agents/shaper.yaml` (persona file shape), `core/skills/fgos-supervisor/SKILL.md` section "Answered owner
  question" (the model for a start on an event).
- `docs/platform/agent-confinement/spec.md` (what a head sandbox can read), `docs/platform/session-host/spec.md`
  section 8 (which confined verbs go through the request socket).
- `test/live/head-grant-probe.live.mjs` (how a live head probe is written).
- Goal sources for the compass: `AGENTS.md` (product priority order, mission boundary), `docs/platform/vision.md`,
  `docs/platform/platform-foundations.md`, `docs/decisions/index.md`, settled discussions.
- `core/skills/_shared/owner-communication.md` (five-part question form; reaction-signal table the coach refines).

## Files it may write (footprint)

`core/agents/coach.yaml` (new), `core/skills/fgos-coach/SKILL.md` (new),
`core/skills/fgos-coach/references/goal-compass.md` (new), `core/skills/fgos-supervisor/SKILL.md`,
`packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/tests/permissions.rs`,
`test/live/coach-run.live.mjs` (new).

The generated surfaces may be rebuilt on this phase's branch for the probe; phase 7 owns their landed state.

## Steps

1. **Persona and grant.** `core/agents/coach.yaml`: summary "Learning-loop coach (one run)", skill `fgos-coach`; it may
   decide which problems (at most `coach.maxSignatures`) to work and how to diagnose them; it must escalate any goal
   conflict and anything beyond small instruction or memory text. Add persona `coach` to `head-permissions.v1.json`:
   `inherits: head`, `writes: ["plans/reports"]`, rows `friction resolve` allow; `land` allow with `refuseFlags`
   `--branch`, `--squash`, `--target`, `--footprint`; `backlog add`, `backlog set`, `backlog link`, `backlog import`,
   `backlog claim` deny. Extend `permissions.rs` with the coach's decisions (one case per added row and one inherited
   read), no second copy of existing cases.
2. **Probe the sandbox.** On this phase's branch, run the host steps `fgos session start coach --name probe` and, from
   inside the head, check: `fgos metrics query --def core/attention/definitions/plan-no-progress.query.json`,
   `fgos friction rank`, `fgos questions --answered --json`, `fgos friction resolve --class probe-none --reason
   wontfix --by coach` (on an empty signature), and writing a file under `plans/reports/`. Record the table in
   `reports/sandbox-probe.md` of this plan. A read that fails becomes a forwarded read row for `coach` in this phase.
   If a confined `fgos friction resolve` does not reach the request socket the way `friction record` does, extend the
   one window list in `apps/fgos/src/routing.rs` (`window_call`) in this phase and widen this footprint by it
   through the lead (phase 6 writes that file only in wave 3). Stop the probe head.
3. **Skill.** `core/skills/fgos-coach/SKILL.md`, the run in order:
   - Read the goal compass (`references/goal-compass.md`: each written goal source, its place in the fixed priority
     order, and the views that measure it).
   - Read the inputs: until phase 4 lands, `fgos friction rank` and the reused definitions; then the views of
     `references/views.md`. Also read `fgos questions --answered --json`: a class of question the owner answers the
     same way again and again (for example the recommended option every time) is a precedent, proposed as rule text.
   - Pick at most `coach.maxSignatures` problems, ranked by the goal they hurt, then by count.
   - Diagnose each from the views and the friction cases.
   - Write one report at `fgos convention path --kind report --type coach --slug <slug>` and land it once with
     `fgos land --paths <report>`.
   - Make at most `coach.maxProposals` proposals. Each cites its goal and source line, or it is not made. Each is a new
     version, never an in-place edit. Small instruction or memory text goes into one batched `fgos questions ask`.
     Anything else is `fgos supervisor raise --kind coordination-help --ref <report> --reason "coach finding:
     <signature>: <one line>"`, which the supervisor routes to the secretary's backlog route.
   - Settle what was filed: for each signature of the previous coach report whose backlog row now exists, run
     `fgos friction resolve --class <sig> --reason filed:<row id> --by coach`, and report its count before and after.
   - Record an owner rejection or re-aim as friction class `coach-misread-goal`, and a question the views cannot answer
     as `coach-query-gap` (layer `observe`).
   - Private text (transcript excerpts, people's words) never goes into the report.
   - Stop after the report.
4. **Supervisor action.** In `core/skills/fgos-supervisor/SKILL.md`, a short section "Coach due": on event
   `coach-due`, run `fgos session start coach --name <project handle>` unless a `head:coach-` role is live, then
   `fgos supervisor handled <event id>`. Stop the coach with `fgos session stop coach --name <name> --reason "report
   landed"` once its report is on main. A `coordination-help` event whose reason starts `coach finding:` goes to the
   secretary's backlog route like any other help event. Use the five-part form by reference, never restate it.
5. **Live test.** `test/live/coach-run.live.mjs`, in the style of `head-grant-probe.live.mjs`: it seeds a fixture
   project with friction at the threshold and one private phrase, starts a coach head, waits for its report and
   asserts one report, at most 3 proposals, a `Goal:` line naming a source path and line per proposal, no private
   phrase in the report, and an end within a wall-clock cap.

## Verify

```bash
cargo test -p fgos-session-host --test permissions
fgos can-i friction resolve --class x --reason wontfix   # run inside the probe head: allow
node scripts/plan-contract-check.mjs --plan plans/261122-2110-coach-agent-and-observe-views
```

Pass: every command exits 0, `reports/sandbox-probe.md` exists, and the coach's `backlog add` answers `deny`.
The live test runs in phase 7.

## Rollback

`git revert` of this phase's commit. Without the persona no coach can start.
