# Phase 5 — Component model, specs, doctrine, fast-lane generator

<!-- Updated: Red Team Session 1 - fast-lane generator and fixtures owned here; doctrine lands in step B after activation; checkpoint run by secretary/supervisor only; regenerate executor named; overlap-refusal escalation -->

<!-- Updated: Rebase on harden-next-round 2026-12-15 - component rows at their post-harden lines; four more doctrine sources harden 5a rewrote onto `land --test`; plan-file guards are the Rust head frame (no plan-contract-check --base); fast_lane.rs shared with Plan 2 phase 5 -->

Wave 1. Depends on nothing (writes against the interface contract). Owner: one implementer (text, data and the fast-lane generator).
Starts only after harden-next-round landed; cites are its end state. `fast_lane.rs` and its test file are also edited
by Plan 2 phase 5 (the `check` function, `:59-110`), which may run beside this plan: this phase edits only the generator
text (`:164-224`); whoever lands second rebases.

## Context Links
- `packages/component-authority/model/components.yaml:671-722` (`supervision`: exception `:691-693`, owns `:716`), `:558` (`work-item`), `:1567` (`coding-domain`), `:1706` (`human-gate`)
- `packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml`
- `docs/platform/supervision/spec.md` (land sections), `docs/reading-map.md:219`
- Doctrine sources (generated copies under `.agents/`, `.claude/`, `plugins/fgOS/` are rendered by `npm run build:skills`):
  `domains/coding/AGENTS.md` ("Land-ready close step", `:13-19`), `domains/coding/task-specs/implement-item.md:13-14`,
  `domains/coding/skills/fgos-coding-planning/SKILL.md:141,164`, `core/skills/fgos-lead/SKILL.md` (step 5 `:76`, fast
  lane `:104`, refusal table `:130` `land-gate-missing`, `:155`), `core/skills/fgos-secretary/SKILL.md` (`:17`, `:26`
  host change "the land door refuses", `:63`, `:73`), `core/skills/fgos-supervisor/SKILL.md` (`:16`, `:170`),
  `core/skills/fgos-shaping/SKILL.md:79`, `core/skills/_shared/plan-contract.md` (`:118`, `:136`, `:165`),
  `core/instructions/ready-plan-runs-unattended.md:26` (fast-lane closing gate sentence)
- Rewritten by harden 5a onto `fgos land <branch> --test` (new here): `core/skills/fgos-routing/SKILL.md:95`,
  `domains/coding/skills/fgos-coding-implement/SKILL.md:124`,
  `domains/coding/skills/fgos-coding-implement/references/return-mechanics.md:10,15`,
  `domains/coding/task-specs/approve-merge.md:10` (if harden 5f has not deleted it)

## Overview
Record the split in the component model, write the `land` spec, strip land from the supervision spec, and move every
policy the land door used to run into doctrine: what the coding domain verifies before land, and when work-item heads
run `fgos backlog checkpoint`.

## Requirements
- Component `land`: `stack: T8-delivery`, `orchestration-ring: launcher`, `hexagon: use-case` with exception
  `packages/land/rust/src/land.rs` `hexagon: infra` (reaches the git and lock ports, spawns nothing), paths
  `packages/land/`, `docs/platform/land/`, `apps/fgos/src/wiring/land.rs`, `apps/fgos/src/wiring/land/`;
  owns: "the land door: commits an accepted change to the trunk through the git and lock ports", "the base-overlap
  refusal", "the land attempt record (`fgos.land.attempt`)"; mustNotOwn: "work item records and their renders (owned
  by work-item)", "plan, backlog and discussion files", "verification: tests, gates, regenerate, plan contract (owned
  by the producing domain, coding-domain for code)", "git mutation primitives and the merge-slot lock (owned by git
  and holder-lock)", "when to land and the reaction to a refusal (owned by supervision)"; spec
  `docs/platform/land/spec.md`; status live.
- `supervision`: drop owns "the land door ..."; drop the `land.rs` exception; add owns "when a plan lands and the
  reaction to a land refusal"; add mustNotOwn "the land door (owned by land)". `scripts/plan-contract-check.mjs`
  stays where it is (Plan 2 moves coding things).
- `work-item`: add owns "the checkpoint: reverse load, render and landing of its own files (`fgos backlog checkpoint`)".
- `human-gate`: only if harden 5f landed (Q8): the land door's consent call is that component's `require`; no row change
  beyond the consuming path.
- Door allow list: add `packages/land/rust/src/land.rs` count 1 reason "refuses a land whose branch and the trunk's
  moves since its base touch the same path"; drop nothing else.

## Doctrine edits (sources only)
1. `domains/coding/AGENTS.md` "Land-ready close step" becomes "Pre-land verification" and is mandatory (the land door
   runs none of it): (1) rebase onto the target (prefer rebase: a merge of the target moves the merge base, so the
   land's overlap check then sees only what main did after the merge); on a conflict in a `verify.regenerate.files`
   file take the target's copy; (2) run `verify.regenerate.run` and commit what it changed — executor: the confined
   write seat through `runner.confinement.regenerateChain` (Q7, default true), or the unit that implements the phase;
   a lead never hand-edits a generated file; (3) for a branch carrying `plans/*/plan.md` or `phase-*.md` run
   `node scripts/plan-contract-check.mjs <those files>` (the plan contract; the footprint, host and marker guards are
   the head land frame's, not a doctrine step); for `plans/backlog/**`/`docs/**` run
   `node scripts/check-decision-citation-drift.mjs`; for code, `fgos authority check --diff <target>`; (4) phase
   verify `node scripts/test-affected.mjs run --base <target>`; (5) closing gate `fgos release check --worktree <path>`;
   (6) any rebase or merge of the target after (4) means run (2)-(5) again. A land refused `land-base-overlap`:
   rebase onto the named target, run (2)-(5), land again; after two such refusals on one branch raise
   `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-base-overlap twice: <paths>"`.
   A land refused `land-conflict-aborted` on a generated file: take the target's copy, regenerate, commit, land.
   Pass the generated globs as the land's derived paths: the host fills `LandCommand.derived` from
   `verify.regenerate.files` (phase 7), so no flag is needed. `land.gates` wording is removed.
2. `implement-item.md`, `fgos-coding-planning/SKILL.md`: `land.regenerate` → `verify.regenerate`.
3. `fgos-lead/SKILL.md`: step 5 `fgos land <branch>` (no `--test`), after the pre-land verification; step 6 keeps
   `fgos backlog set ... --status done` and says the supervisor's next `fgos backlog checkpoint` renders the plan,
   closes the items it cites, writes pending widens into `plan.md` and lands them (a lead holds no checkpoint grant).
   A lead's `fgos land --paths` of its plan directory is refused by the head frame when it changes the plan's
   footprint, host or contract marker; the refusal table row `land-gate-missing` (`:130`) goes (behaviour removed). Fast lane step 3: closing gate is pre-land verification (2)-(4), then
   `fgos land <branch>`, then `backlog set ... done` ("the next checkpoint closes the row").
3b. `fgos-routing/SKILL.md:95`, `fgos-coding-implement/SKILL.md:124`, `references/return-mechanics.md:10,15`,
   `task-specs/approve-merge.md:10`: `fgos land <branch>` with no `--test`, "after the pre-land verification of the
   coding doctrine"; "the land runs the project's gates first" and "configured gates (`land.gates`) and every `--test`
   path" are removed. (Plan 2 phase 9 and Plan 3 phase 12 rewrite the same doctrine later, on top of this text.)
4. `fgos-secretary`, `fgos-supervisor`, `fgos-shaping`, `core/instructions/writes-to-main.md`: "pending for the next
   portfolio land" / "written into the next land" → "rendered and landed by `fgos backlog checkpoint`"; the secretary
   runs it after a batch of backlog writes; the supervisor once at the end of every wake that saw a fact written; a
   checkpoint that reports a skipped file (invalid hand edit) raises it once to the owner of that file; before
   `land --paths` of `plans/backlog/**` or `docs/**` run `node scripts/check-decision-citation-drift.mjs`. Secretary
   `:26`: "the land door refuses `host-change-refused`" → "the head land frame refuses".
5. `_shared/plan-contract.md` `:136` fast-lane sentence and `:165` generated-files sentence; `ready-plan-runs-unattended.md`
   "Fast-lane plans close at branch land (`fgos land <branch> --test <path>`) with the land gates on the diff" →
   "close at branch land after the pre-land verification of the coding doctrine". This edits a standing process rule's
   text, not a locked law (see Q5).
6. Fast-lane generator (`packages/supervision/rust/src/fast_lane.rs:164-224`, lines `:171`, `:180`, `:218`, `:224`): the Host-steps argv and phase steps 5-6
   it writes become: pre-land verification, `fgos land <branch>`, `fgos backlog set plan:<dir>#phase-1 --status done`
   and `plan:<dir> --status done` ("the next checkpoint closes `{id}`"); update its fixture
   `test/scripts/fixtures/fast-lane-plan/**` and `packages/supervision/rust/tests/fast_lane.rs`.
7. Grep sweep: `git grep -nE "land --test|--test <path>|land\.gates|land\.regenerate|portfolio land|next .*land.*render"
   -- core domains docs/how-to packages/supervision test/scripts/fixtures` returns nothing.
8. Rollout: the doctrine sources and their rendered copies describe the new binary (`backlog checkpoint`, no gates).
   They are committed on this phase's branch but land in **step B** (phase 8), after activation; step A lands the
   component model, specs and changelog only. The fast-lane generator change is code and lands in step A (its text
   is produced by the new binary).

## Related Code Files (owned by this phase, exclusively)
- Modify: `packages/component-authority/model/components.yaml`, `packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml`
- Create: `docs/platform/land/spec.md` (overview and boundaries, shared entities `LandCommand`/`LandOutcome`, the flow,
  failure modes incl. `land-base-overlap`, trust boundary "runs no command", decision history with this change and the
  supersession of `p-d6wynl7pgu`); request admission through the documentation write door (`fgos doc locate`, write-door fragment)
- Modify: `docs/platform/supervision/spec.md` (remove land door sections, keep "when to land / react to refusal"),
  `docs/reading-map.md`, `docs/platform/write-scope/spec.md` (door path), `docs/platform/agent-confinement/spec.md`,
  `docs/platform/agent-context-engine/spec.md`, `docs/platform/component-authority/spec.md`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`
- Modify: the doctrine sources listed above (incl. the four harden 5a rewrote), `core/instructions/writes-to-main.md`
- Modify: `packages/supervision/rust/src/fast_lane.rs`, `packages/supervision/rust/tests/fast_lane.rs`, `test/scripts/fixtures/fast-lane-plan/**`
- Create: `changelog.d/261215-1220-land-trunk-transaction-only.md` (`- Changed:` land runs no gate/regenerate/work-item
  step and refuses `land-base-overlap`; `- Removed:` `fgos land --test`, config `land.gates`, `land.regenerate`
  (moved to `verify.regenerate`); `- Added:` `fgos backlog checkpoint`)
- Regenerate (owned here): `.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`, `AGENTS.md`,
  `.fgos/instructions/effective/rules.json` (`npm run build:skills`) and the component views
  (`docs/platform/component-boundary.md`, `docs/platform/README.md`, `docs/platform/governance.md`,
  `docs/platform/system-overview/spec.md`, `docs/platform/observe/spec.md`, `docs/platform/workflow/spec.md`,
  `docs/platform/architecture-map.md`) via `fgos authority render`

## Success Criteria / Verify
```
npm run build:skills && git diff --exit-code -- .agents .claude plugins AGENTS.md   # after committing, no drift
npm run fgos:dev -- authority render --check
npm run fgos:dev -- authority check --all
node scripts/run-tests.mjs test/architecture.test.mjs test/scripts/doc-health.test.mjs test/scripts/check-decision-citation-drift.test.mjs
git grep -nE "land --test|land\.gates|land\.regenerate" -- core domains docs/how-to ':!core/config-*'   # empty (core/config-* is phase 3's)
cargo test -p fgos-supervision --test fast_lane
```
`authority check --all` in this worktree sees `packages/land/` absent (phase 1 creates it): a "path owns nothing" note
is acceptable here and must be gone in phase 8.
