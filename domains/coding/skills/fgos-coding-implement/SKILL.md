---
name: fgos-coding-implement
user-invocable: false
description: >-
  Implement, verify, and hand back exactly one claimed coding-domain item at
  stage `executing`. Use once an item has already cleared `discovery` and
  `planning` (or never needed either) and is ready for direct
  implementation. Examples: "I've claimed this item, it's ready to build",
  "implement this and return it", "the item is at executing, what do I do
  now".
---

# fgos-coding-implement

Runs while a claimed item's `stage` reads `executing` — the direct
implementation step between shaping and synthesis. This skill turns a
claimed item into real changes, proves them with the item's own `verify`
command, and hands the item back through `fgos land`. It never designs
or re-shapes the work; that already happened at
`discovery`/`shape`/`planning`.

## Driver vs. worker

This file is split into two halves that live in two different places.
Below this section is the **driver** half — claim status, decide the
dispatch mechanism, verify, commit, the hand-back, and every
Collaboration interaction. The **worker** half — the
boundaries for actually doing the work, provider-neutral, shared with
every other kind of dispatched unit — lives separately at
`../_shared/coding-worker-contract.md`. Which half applies to you depends
on how you got here:

- **You are the driver session** — its caller (the plan's lead or the
  Workflow run) handed you this item, or you arrived via `fgos-routing`,
  and you can call the `fgos` doors (`fgos backlog`, `fgos questions`,
  `fgos land`). Read this whole file. At Flow Step
  2 (Implement), when you do the work yourself, you ALSO follow
  `../_shared/coding-worker-contract.md`'s boundaries for that part —
  same discipline an out-of-process worker follows: a session that isn't
  dispatching still executes the worker's own half.
- **You are an out-of-process worker** — you were dispatched here, you
  hold no claim on this item, and you have no `fgos` door to call. **Stop reading after this section.** Read and follow
  only `../_shared/coding-worker-contract.md` — it is complete on its own
  for what you need to do. Everything below is the driver's own job,
  never yours.

## Hard rules

- When asking questions (`fgos questions ask`, `AskUserQuestion`, chat), use
  self-contained citations (see `../_shared/citation-format.md`) and the
  decision question of the communication standard
  (`../_shared/owner-communication.md#decision-question`); the door
  refuses a question missing its parts.
- **Call `fgos dispatch decide --for code:implement [--has-live-task-access]` first for the Implement step**
  and branch on the `mechanism` it returns (Rule: dispatch-decide-door, in AGENTS.md; set in .fgos/instructions/effective/rules.json). A configured
  `cli-spawn` executor resolves `out-of-process` even with live Task access: config wins over "I already have the
  context". Implement's own mechanics: `references/implement-and-collaboration.md`.
- Implement real behavior. No stubs, TODO-only placeholders, dead code,
  or pseudo-implementations offered as if they were done.
- Match existing patterns in the touched files and the decisions already
  locked in the discussion the plan names as its source (cite the decision id;
  never reopen or reinterpret a locked decision here — that is
  the discussion's and `fgos-coding-planning`'s job, not this
  skill's).
- Reuse before you add; retire what you replace: Rule: design-principles, in AGENTS.md; set in .fgos/instructions/effective/rules.json (principles 1-2).
  Here, find the owner first with `fgos coding authority locate "<one sentence saying what it does>"` and read the row it
  returns; when no row owns the job, `fgos coding authority declare` adds one (a new component needs the
  owner's answered question, `--approved-by <q-id>`, or a decision of a settled discussion, `--approved-by discussion:<ds-id>#<D-ID>`) before the code is written. `locate` ranks the model's names, so
  also search the repository (`rg` by name and by the primitive it touches). Where the project has no model, `locate`
  answers `authority: inactive`: record that in the hand-back note. Record what you located, searched and reused in the
  hand-back note.
- Do not classify the item's domain or re-derive its stage.
  `fgos-routing` already resolved both before handing this item to this
  skill.
- An item's `title`/`description`: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- Never assert an item is done on say-so. The step closes only when the
  item's own `verify` command actually passed and `fgos land` accepted the
  branch — an assertion is never evidence.
- One commit per item, with the item's id in the commit message — the
  same traceability a cap trace gives a bee cell, translated to a plain
  git habit here since fgOS has no separate cell-trace file.
- **Collaboration is four interactions, each only when its trigger
  matches:** `consult` (a `scout-blast-radius` or `resolve-question`
  Assignment), `assist` (a `scoped-subtask` Assignment), `review` (a
  `review-item` Assignment, only on a green verify) and `advise` (an owner
  question). A helper is a dispatched subagent or `fgos run`; its finding
  or work product is written into the plan's phase file or the hand-back note. A red verify is fixed here
  (`fix-verify-red`).

## Flow

A bold paragraph below answers a failure that recurred in the closing reports of 2026-12-11 to 2026-12-18; its
`(F<n>)` names the finding in the evidence report of the plan of row `p-mi3rofswm7`.

### Step 1: Orient
Read the item's facts (`fgos backlog show <id>`), the plan that carries the work, its phase file and the discussion
it names as source. Full mechanics: `references/worker-contract-and-orient.md`.

**Footprint first.** Before the first edit, list the files the change will write and compare them with the unit's
footprint (or `--writes`). A file outside it is a widen request to the caller before the edit, never a note after it.
At hand-back compare `git diff --name-only <base>` again and name every extra file. (F1)

### Step 2: Implement
Run `fgos dispatch decide` first (per the Hard rule above) and branch on
its answer — do the work yourself, or dispatch it out-of-process. Apply
the impact-analysis capability gate before editing a symbol. Fix a bug,
add missing functionality, or fix a blocking issue found in the path
without redesigning scope; park anything that would require redesigning
scope or architecture as an owner question (`fgos questions ask`), never
guessed past. Use the Collaboration interactions
(`consult`/`assist`/`advise`) whenever their trigger actually matches.
Full mechanics: `references/implement-and-collaboration.md`.

**Failing test first.** Find the behaviour's owning proof (design principle 8) and extend it before the change; run
it and see it fail for the reason the change addresses. Keep the failing line, and after the change the passing line,
for the hand-back note. A test that never failed once has not shown it reaches the path it names. (F7)

**A move proves before it moves.** A move or refactor that changes no behaviour has no failing test: first commit a
test at the old place that proves the behaviour and passes on that commit alone, then move code and test together in
the next commit, renames in a commit of their own; `git diff --color-moved=plain` shows every removed line return. (F8)

**Compile loop.** Check while editing, test once when done: check after each edit, lint once before hand-over, run the behaviour's own tests only in the unit that owns the behaviour, and no whole-workspace or release build by hand. The commands come from the project's `verify.checks` or its toolchain defaults (`fgos coding verify`). The ladder: rule `coding-verification-discipline` (`domains/coding/instructions/coding-verification-discipline.md`); the Rust form: rule `coding-rust-compile-loop` (`domains/coding/instructions/coding-rust-compile-loop.md`).

**Siblings of a new name.** After adding a verb, contract, lock owner, door, config key or test target, search for an
existing sibling's name and update every list that holds them in the same change (help tests, manifests, schema
enums, authority rows, `Cargo.toml` test targets). (F2)

### Step 3: Verify — proof, not assertion
Skip entirely when mechanism was `out-of-process` (the worker already
ran verify; it does not commit — the runner committed its edits inside the Unit's `writes`). Otherwise run the item's own `verify` command exactly as
recorded; on failure, fix the root cause and rerun the exact command,
never weaken it. Where the diff touches a coverage root of a project with a component authority model, also run
`fgos coding authority check --diff <base>` in the worktree: rule `coding-verification-discipline`
(`domains/coding/instructions/coding-verification-discipline.md`). Then commit. Full mechanics: `references/verify-and-commit.md`.

**Commands as written.** Run each verify and acceptance command exactly as written. A target that does not exist, or
a run that reports 0 tests passed or all filtered out, is red, not green: report the command to the caller to fix,
never swap in another. A red you did not cause is re-run alone and at the branch point, with `TMPDIR` off a full
tmpfs, before it is called environment; a known flake is named by its row (`p-gh6ihriifc`). (F3, F6)

**What the land runs.** Before hand-back, run `verify.regenerate.run` and commit what it changed, then
`fgos coding verify --base <base>` (the checks the project's `verify.checks` names: authority diff, format, citation
drift, affected tests). A new `exceptions` line names the backlog row that removes it. Do not commit an `AGENTS.md`
that a linked worktree regenerated (`p-aho4qjp3fl`). (F5)

### Step 4: Hand back
With Step 3 green on the final commit, `fgos land <branch>`: the land runs
no test or gate itself, it only commits the verified branch to the target
(merge consent is the human gate's); then
`fgos backlog set <id> --status delivered --base <version>`. A red verify
sets `--status blocked --reason "<check>"` instead. When a plan's lead runs
the plan, the lead lands: return the verified branch to it. The hand-back
note carries the footprint comparison, the failing and passing lines, and
for each check its command, exit code and pass count, or "not run", never
"passed". (F4) Full mechanics: `references/return-mechanics.md`.

## Headless

Never wait silently on a question a person could answer later: an
unambiguous deviation (Step 2's auto-fix cases) is applied and reported,
anything ambiguous is parked as Step 2 says.

## Next

Once the item is landed and `delivered` (or its verified branch is back
with its caller), return to the caller — it decides whether the
Retrospective stage (`fgos-coding-knowledge`) comes next; this skill's own
job ends at a verified, handed-back item.

## Red flags

- a stub, TODO, or "should work" accepted in place of a real
  implementation
- a new helper or module written without first searching for one that
  already does the job, or an old path left alive after its replacement
  landed
- editing outside what the item actually describes
- redesigning scope or architecture inside an `executing` item instead
  of parking it
- installing a package on this skill's own authority
- swapping in a weaker or different check because the real `verify`
  command is inconvenient
- retrying `fgos land` on the same red state with no real change
  underneath it
- classifying the item's domain or re-deciding its stage — not this
  skill's job
- splicing an item's raw `title`/`description` into a shell command
- a check reported as passed that was not run on the final commit
- a verify target that ran 0 tests accepted as green

Violating the letter of the rules is violating the spirit of the rules.

## References

`references/`: `worker-contract-and-orient.md` (Step 1), `implement-and-collaboration.md` (Step 2),
`verify-and-commit.md` (Step 3), `return-mechanics.md` (Step 4).

## Workflow Position

**Typically follows:** `fgos-coding-validating` (READY verdict), dispatched
by its caller (the plan's lead or the Workflow run) at stage `executing`
**Typically precedes:** its caller (decides the next stage after hand-back)
**Related:** `../_shared/coding-worker-contract.md` (the worker half of
this same file, for an out-of-process dispatch)
