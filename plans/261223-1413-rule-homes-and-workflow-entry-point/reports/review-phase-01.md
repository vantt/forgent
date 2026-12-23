# Review: phase 1, rule homes and workflow doctrine

Reviewed main at `3ade3abfed` (commits `b6c2a43f35`, `ef48e961de`, `6d7e30c5df`; no later change to `core/skills`).

## Verdict

**Pass with fixes.** Steps 1 to 6 of the brief are done. I found no removed rule that was lost outright. Two statements in the
new doctrine are wrong and should be corrected before the engine land (phase 15): findings 1 and 2.

| Brief step | State |
|---|---|
| 1. six questions in the how-to, retired module lines corrected | done |
| 2. `fgos-workflow` SKILL.md (route table, loop, refusals, close, `variants`, names no workflow) | done |
| 3. two references, each with a "open it when" line | done; accuracy issues below |
| 4. hook table dropped | done; only cook and advise still held values for it |
| 5. cook, advise, run point to the skill; activity list removed; fragment deleted; `evidence.rs` comment | done |
| 6. removal table in the commit body | done |

Checks: `run-doors-doctrine` 15/15 and `packaged-definitions` 3/3 pass. `_shared/coordination-driver` is absent from
`core`, `domains`, `packages/execution/rust`. SKILL.md is 8,952 bytes. `core/skills` grew from 472,266 to 473,528 bytes
(+1,262), below the 7,489 bytes of new references.

## Findings

### 1. High: the quality standard names a check that does not load the workflow file

`core/skills/fgos-workflow/references/quality-standard.md:37`: "Load the file without opening a case: a shipped definition with
`node --test test/setup/packaged-definitions.test.mjs`".

`test/helpers/packaged-definitions.mjs` reads each `domains/<d>/compiled.json` with `JSON.parse`. It never reads the YAML and
never runs the Rust loader, and it does not cover `core/workflows/`.

Failure: an author breaks a shipped YAML, runs the named test, sees green and lands. A file the loader refuses stops every
workflow of the checkout (plan.md, "Current state").

Fix: name a check that runs the loader over the YAML. `fgos doctor` collects unreadable files through `workflow_catalog`
(`apps/fgos/src/wiring/doctor/workflow.rs:204`). In this repository the `shipped()` tests of
`packages/workflow/rust/tests/definition.rs:347` do the same (`cargo test -p fgos-workflow`). Keep the Node test only as the
task-spec and agent name check.

### 2. Medium: "Detached runs" and the gate resume are false for a conductor case

`core/skills/fgos-workflow/SKILL.md:86-88` says `start`, `answer` and `resume` return a detached run and to poll until it is
"completed, failed or parked". Line 126 says "The runner then resumes by itself".

A `kind: guide` case (`coding/deliver`, the one `fgos-cook` drives) has no process: `start` returns `conductor_result`
(`apps/fgos/src/wiring/workflow_start.rs:603`), and so does `answer` (`apps/fgos/src/wiring/workflow.rs`, the
`projection["kind"] == "guide"` branch).

Failure: a conductor that follows these lines polls a case that never completes, or waits for a resume that never happens.
Sections 2 (Observe) and 4 say a conductor case has no process, so the skill contradicts itself.

Fix: scope both paragraphs to planned work (Playbook and `--units`). Add: "a conductor case returns its state at once; you
dispatch the next activity".

### 3. Low: the workflow spec points to a section that does not exist

`docs/platform/workflow/spec.md:752` says "Doctrine `core/skills/fgos-workflow/` Step 6 nói đúng luật này". The new skill has
no Step 6; the rule is in section 2, "Adapt". `ef48e961de` changed only the path. Line 239 also still says this doctrine
teaches workers to call the door, while the new section 4 says a worker never calls a door naming a Playbook case. Phase 2
step 5 covers the lines that name the old path, and these no longer match that search.

Fix: add both lines to phase 2 step 5.

### 4. Low: the close rule does not say what the door checks

`SKILL.md:90-93` lists five conditions for `fgos workflow close`. `closure_reasons` (`packages/workflow/rust/src/projection.rs`)
refuses only an already closed case, a **stale** closure milestone and a parked consent gate. It accepts an unreached closure
milestone and undispositioned findings. The refusals table (section 3) also has no `close-refused`.

Failure: a session tries `close` as a probe, it succeeds, and the case closes before delivery.

Fix: say "the door does not check the rest; you do", and add the `close-refused` row.

### 5. Low: "facade disposition criteria" no longer exists

`core/instructions/driver-discipline.md:35` permits `deferred` only "when allowed by facade disposition criteria". Phase 1
removed the hook table that defined that slot. Cook states its own condition; advise and a plain coordinator now have none, and
`fgos-workflow` sends them to this rule.

Fix: "only when the skill or the approved scope allows it". The file is outside phase 1's footprint.

### 6. Low: "in AGENTS.md" pointers that the new skill now depends on

`SKILL.md` sends Verify, Disposition, Refusals and Dispatch to "Rule: driver-discipline / dispatch-decide-door /
run-door-contract (in AGENTS.md; set in rules.json)". `AGENTS.md` holds none of these rules. `rules.json` gives them
`when.sessionType: [head, hand-opened]`, so another session type gets neither the text nor a file that the pointer names.
This pointer form is older than phase 1, but the removed fragment's sentences now exist only behind it.

Fix: point to `core/instructions/<id>.md` or the effective rules file, or correct the generated pointer wording.

### 7. Low: gaps in the syntax reference

- `definition-syntax.md:4` says a refusal names the first field the loader does not accept. Unknown keys at top level, in a
  step, an operation or a guide are ignored without a refusal (`definition/validate.rs`, `guide.rs`). A misspelled
  `frameDefault` or `closur` loads. Say so, and name the places that do refuse unknown keys (`inputs`, `input`, `runner`,
  `frameDefaults`, variants, route rows).
- Line 14 omits that a `--units` file may carry no `tier`.
- `quality-standard.md:15` says the workflow names its skill with `skill`. That is a step key; a top-level `skill` is ignored.

## Removal check (old text against new)

Compared the deleted fragment and the diffs of cook, `case-and-doors.md`, advise and run.

- Driver cycle, refusals, case boundaries, ask triggers, gate batching: present in `fgos-workflow`.
- Explicit close law and continuity record: present after `6d7e30c5df`.
- Cook hook values: present in "Limits of the loop" (shortened, same meaning).
- Advise hook values: present in Boundaries, step 3 and `fgos-workflow`. "Never pin provider/model" remains.
- Activity list in `case-and-doors.md`: `deliver.yaml` declares it. The dropped `lock-decisions` mention was already stale.
- "Driver identity stays the same" is recorded as dead. I did not check that claim against every door.

Nits, no action needed: the six-question table now exists twice (how-to and quality standard; the brief asked for the second);
`fgos-advise/SKILL.md:34-37` says the doctrine does not govern the `fgos-run` route, although `fgos-run` points to it.

## Not checked

- `fgos coding test run --base <branch point>` and any `cargo` test or build.
- `test/skills/**`, and whether the rendered copies match their sources.
- Findings 1, 2 and 4 come from reading the code; I did not reproduce them with a broken file or a live case.
- Every `fgos run` / `workflow` flag against the CLI parser; the field list of `fgos workflow status` was checked only in part.
- Features that later phases add (`proof`, compiled form, `workflow show`).

## Unresolved questions

None.
