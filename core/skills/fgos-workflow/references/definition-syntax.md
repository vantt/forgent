# Syntax of a workflow file and of the route table

What the loader reads (`packages/workflow/rust/src/definition/`). Open for [`fgos-workflow`](../SKILL.md) when writing or
changing a file, or reading a loader refusal. A refusal names the first field it does not accept.
An unknown key at the top level, in a step or a guide is mostly ignored without a refusal, so a misspelled key loads;
`inputs`, `input`, `runner`, `frameDefaults`, variants and route rows do refuse one. In an operation, an activity and
an activity's `unit`, `fgos workflow compile` (and `--check`) refuses a key nothing reads; loading a compiled file
does not.

## Where a definition lives

`core/workflows/` and `domains/<domain>/workflows/`: a flat `<name>.yaml|.yml|.json`, or a directory `<name>/` holding
`wf.<name>.yaml`. A domain file without `id` is `<domain>/<name>`. The project's definitions win over the installed
release's for the same id.

## Rules for every key

- No infrastructure: `executor`, `provider`, `model`, `tier`, `invocation`, `prefer`, `overrides` are refused. A unit
  may recommend a `tier`, except in a `--units` file; `prefer` is accepted only there.
- No expressions: `when`, `if`, `unless`, `expr`, `expression`, `condition`, `predicate` are refused in the guide keys.
  A rule is a row naming a check that exists.

## Top level

| Key | Value |
|---|---|
| `id`, `title`, `description` | text; `id` is required |
| `steps` | required, non-empty (below) |
| `transitions` | `[{ from, to }]` over step ids |
| `aliases` | `{ <old name>: <step id> }` |
| `statusSkills` | `{ <status>: { skill, taskSpec? } }` |
| `input` | `{ artifact, status, stage }`; `stage` is a root stage of the work-item vocabulary |
| `output` | non-empty list of `{ artifact, status }`, or `{ items: discoveredFrom }` for items found while running |
| `runner` | `{ kind: role \| case, ref, maxRounds? }`: a head persona, or the capability a case runs |
| `person` | `during` (the phase is worked on together with a person) or `after` (its result waits for a person); left out, the phase uses only the machine. Keep it at the top level: inside `runner` it is refused |
| `land` | `{ scope: [own, "new:<directory>"] }`, a non-empty list: what the branch of a `role` runner may land. `own` is the directory the head is bound to; `new:` adds directories the branch itself makes directly under a plain relative `<directory>` outside `.fgos`. Left out, it is `own`. The role's `writes` in the permission table is the ceiling: an entry outside it refuses the land `land-scope-over-ceiling`. Meaning and refusals: `docs/platform/workflow/spec.md` |

The guide keys of the next sections sit at the top level, or together under `guide:`.

## Steps

`id` (required), `title`, `dependsOn` (step ids, no cycle), `kind` (only `standard`), `phase` (a root stage), `skill`,
`operations`, `gate`, `units`.

- `operations[]`: `id` (required), `taskSpec` (default: the id), `role`, `reason`, `skills`, `primary`,
  `dispatch: human-only`, `policy` (object).
- `gate`: `mode` `consent` (default) or `input`, `question`, `header`, `kind` (default `human`).
- `units[]`: `{ id?, dependsOn?, template }`, or the template keys written flat. Template keys: `capability` (required),
  `objective`, `pattern`, `rigor` (`low|standard|high|critical`), `tier`, `writes`, `taskSpec`, `persona`, `seats`,
  `params`, `skills`, `verify`, `timeoutMs`, `contextRefs`, `acceptOutcomes` (`pass|findings`; a `reviewed` unit
  defaults to `pass`), `stanceOptions`, `anonymizeInputs`, `blind`, and `inputs` (`{ step, sameSeat?, label? }`, naming
  a step this one depends on).

What a file names is loaded for the worker: the prompt of a producer and of a checker names the operation's (or the
unit template's) `taskSpec` and skills as files of the running release, the domain's before the core one; a checker
takes the review activity's. In a guide's case run the skills are the operation's `skills` (which still restrict the
executor as before): a step's `skill` is the procedure of who conducts the step and no worker is told it. A
playbook's units are told their step's `skill`. A `taskSpec` the file does not write is the operation's id and is
named only when such a file ships. `fgos workflow compile` (and `--check`) refuses a written `taskSpec`, `skill`,
operation `skills` entry or `persona` that does not resolve. In a guide with activities it also refuses what
nothing can use (an operation no activity names, `seatPersonas` off the review activity, a persona on an integrate activity)
and a `closure` milestone nothing can reach: every milestone but the first needs an activity that produces it, itself
enterable, or a `settledBy` step.

## Guide

| Key | Value |
|---|---|
| `kind` | `guide` (default with `activities`) or `playbook` (default without; each step becomes an activity, and each step has the milestone `<step>.settled`) |
| `purpose` | text |
| `variants` | `{ <workType>: { purpose } }` |
| `roles` | role id, or `{ id, consults }` |
| `milestones` | `{ id, subject, evidence, acceptedBy, settledBy? }`; `settledBy` names a playbook step |
| `activities` | `{ id, entry: [milestone], produces: [milestone], effects: none \| writes, scope?: plan, operation?: "<step>/<operation>" \| none, proof?: review-verdict \| gate-verdict \| plan-check \| none, unit?, verify? }`. `verify` on the integrate activity (`unit.kind: integrate`) is the command `workflow gate` runs, read from the registered definition, never from the worktree it tests. An activity that names an operation needs `proof`, the evidence shape its claim owes; the operation must be one its step holds, and one whose role is `reviewer`, `researcher` or `advisor` cannot have `effects: writes`. `operation: none` needs no `proof`. `scope: plan` (only with `effects: none`) keeps the activity's answer for the whole plan: a later case opened with the same `--plan` takes its milestones over while the plan's content is unchanged and main changed no file the plan names |
| `activities[].unit` | `{ pattern?, params?, persona?, capability?, kind?, step?, units?, seats?,roleTasks?, seatPersonas? }`. In a case run, `persona` seats the producer (a unit that names its own persona keeps it); a checker seat takes the `persona` of the guide's review activity (`proof: review-verdict`). On that review activity, `seatPersonas: { <seat>: <persona> }` names a checker seat's own persona (`red-team`), taken before the review's. The unit run records both, so a resume seats the same. `workflow propose` takes the capability of a plan check or review it launches from `capability` and refuses `guide-capability-missing` without one; a writing slice needs its own `verify` only when a `must` `verify-receipt` covers what the implement activity produces and no head role runs the guide |
| `decisions` | `{ at: milestone, should, mayInstead?, reason, listedRoutesOnly?, gate?: consent \| input, variants? }`; `reason` is required with `should`; `listedRoutesOnly` defaults to true in a playbook |
| `decisions[].variants` | `{ <workType>: { should, mayInstead, reason } }`, replacing those three fields for that work type. Checked at load; `fgos workflow status` does not apply them, so the reader does |
| `must` | `{ id, guard, subject?, reason }` |
| `unenforced` | `{ id, note or becomes }`: a rule with no check is a SHOULD and lives here |
| `frameDefaults` | `dispatches`, `mutatingDispatches`, `fallbackPerSeat`, `deviationsBeforeAsk` (required), `seatLaunchesPerDispatch` (optional), `rigorFloor` (required). A count is a number or `set-at-approval`; `rigorFloor` is a rigor or `set-at-approval`; there is no rigor ceiling |
| `closure` | milestone ids that must hold before the case closes |

`guard` is one of `milestone-reached`, `human-consent`, `verify-receipt`, `write-scope-isolation`, `independence-blind`,
`frame-allowance`, or `platform:<name>` with `g2`, `bind-floor`, `persona-lock`, `harness-commit`,
`worktree-mutation-gate`, `confinement`, `consent-gate`, `human-only-op`, `approve-door`, `lifecycle-transition`.
`milestone-reached`, `human-consent`, `verify-receipt` and `independence-blind` require `subject`, a milestone.

## Route table

`workflowFor` in `domains/<domain>/registry.yaml`:

```yaml
workflowFor:
  "*":                       # any work type
    "<artifact>:<status>": { should: <domain>/<name>, reason: <text>, mayInstead: [<domain>/<other>, none] }
  <workType>:                # its row wins over "*"
    "<artifact>:<status>": { should: <domain>/<name>, reason: <text> }
```

A row holds `should`, `mayInstead`, `reason`, `listedRoutesOnly`; a route is a workflow of that domain or `none`.
A bad row is refused when the table loads.

`onIntent`, a top-level table of the same file (a route row takes no new key), says where the owner's intent sends an
item in place of the row above at the same state. Keyed by work type, else `*`, then by `<artifact>:<status>`, then by
intent word; each value is a workflow of the domain, never `none`:

```yaml
onIntent:
  "*":
    "item:init": { discuss: <domain>/<name>, investigate: <domain>/<name>, plan: <domain>/<name> }
```

A work type has no table of its own unless it needs one; `onIntent` is not a work type name. How the router orders
fences, intent and rows: `docs/platform/workflow/spec.md`.
