---
name: fgos-routing
user-invocable: false
description: >-
  Use at the start of every fgOS work session in this repo: orient on open
  work, claim its plan or discussion, then route to
  fgos-coding-discovering, fgos-coding-shaping, fgos-coding-planning, or
  fgos-coding-validating based on the claimed item's current
  stage. Examples: "what should I work on next", "I just claimed an item,
  what do I do now", "this item is stuck waiting on a person".
---

# fgos-routing

Entry point for a session working an fgOS item. This skill never does the work itself: it locates where an item
stands right now and names the one other skill to load next. Load it first when a session opens in this repo.

## Orient

Before touching anything, read the shape of the work:

- `fgos backlog query ready` — the frontier: open items whose dependencies
  are all met.
- `fgos backlog query order` — every open item in derived order; `fgos
  backlog query top-unblock`, `stale-blocked` and `goal <id>` are the
  further-reading views for a deeper "what should I work on next" read.
- `fgos backlog show <id>` — one item's facts (status, stage, domain, links)
  and the version a later write passes as `--base`.

All of them read only. Nothing here writes state.

### Mode gate (mechanical, not vibes) — decide the lane before loading a heavy skill

For a claimed item at stage `planning` (or its legacy drain-only alias `decompose`), decide its lane before loading
the planning skill, so the amount of ceremony is known up front. Count how many of these apply to the item: auth,
authorization, data model, audit/security, external systems, public contracts, cross-platform, existing covered
behavior, weak proof around the area, multi-domain.

- 0–1 flags → **tiny** (a couple of files, one direct task) or **small**
  (a few files, no gray areas).
- 2–3 flags, or story-sized behavior → **standard**.
- 4+ flags, or any hard-gate flag (auth, data loss, audit/security,
  external provider, removing a validation) → **high-risk**.
- One yes/no question decides whether the plan is even real → **spike**,
  regardless of flag count.

Hand the lane, the flag count and which flags applied to the planning skill, which records them in `plan.md` as prose,
never as a field on the item.

## Claim

An item has no claim of its own: the claim is on the artifact that carries
its work, a plan or a discussion, and it is taken through the work-item door:

```
fgos backlog claim plan:<dir> --holder <your role>
fgos backlog claim discussion:<ds-id> --holder <your role>
```

An existing claim refuses `held-other-machine:<host>` or
`held-claimed:<role>`; read the holder with `fgos backlog show plan:<dir>`.
Give a claim up with `--release --reason "<why>"`. An item at stage
`discovery`, `shape` or `planning` has no plan yet: work it under the
discussion or plan that names it as its source, or open one.

When the work behind the item is done and verified by the pre-land
verification of the item's domain doctrine (`domains/<domain>/AGENTS.md`),
land it and record the fact:

```
fgos land <branch>
fgos backlog set <id> --status delivered --base <version>
```

The land runs no check of its own and refuses by name; a red verify is
recorded with `fgos backlog set <id> --status blocked --reason "<check>"`
(Rule: driver-discipline, in AGENTS.md; set in .fgos/instructions/effective/rules.json).

## Route by stage

Read the item's stage and `domain` with `fgos backlog show <id>` (an item with no domain folds to `coding`). The domain's
workflow of the item names the skill of each step (`fgos-workflow`, "Find the workflow of a piece of work"; read it with
`fgos workflow show <id>`): load that skill, never a name hardcoded here. What the workflow does not tell:

- a plan already written and not yet proven is proven by the domain's validating skill (coding:
  `fgos-coding-validating`), not by the planning skill that wrote it;
- a session that implements the item itself at the execute stage loads the skill of the primary operation (coding:
  `fgos-coding-implement`); the step's skill there is the lead's;
- a coding request still fuzzy before planning is shaped with `fgos-coding-shaping`; the machine-alone clarity pass is
  `fgos-coding-discovering`.

An item that runs as a Workflow case is advanced through that run (`fgos-workflow`). This skill never classifies which
domain an item belongs to: it reads the `domain` the item carries.

Domain doctrine: Rule: domain-doctrine-read (in AGENTS.md; set in .fgos/instructions/effective/rules.json).
That path is relative to the running fgOS payload, never the project's working
directory: a project's own `domains/` folder is not read for doctrine. The
`payload-present` row of `fgos doctor` prints the payload root (`<root>`),
where `domains/` lives.

## Precedence: the door always wins

Reading the stage here is judgment for routing *this session* to the right
skill — it is never authority to move the item. The stage is derived by the
work-item door from the item's facts, and a Workflow run advances its own
steps; no skill in this layer writes a stage, and when this skill's read
and the door's answer disagree, the door decides.

## Untrusted item text

An item's `title`/`description`: Rule: untrusted-input (in AGENTS.md; set in .fgos/instructions/effective/rules.json).

## The gate contract

Whenever a decision genuinely needs a person, park the item and ask —
never leave it silently in progress while it is actually stuck. Ask through
the owner-question store (five-part form,
`../_shared/owner-communication.md#decision-question`), then park the item
on that question:

```
fgos questions ask --input <file|-> --ref plan:<dir>[#phase-<nn>]
fgos backlog set <id> --status awaiting-human --waiting-on <q-id>
```

The item drops out of the frontier until answered. Only the owner answers:
on Claude Code, ask with `AskUserQuestion` carrying `[<q-id>]` in the
question text and the option labels exactly, and the click is recorded (a
confined head too, except for a land's merge consent, answered on the
dashboard or at a terminal). Fallbacks are the dashboard and the owner's terminal
(`fgos questions answer <q-id>`; an agent session is refused
`answer-not-owner`). Read the answer with `fgos questions show <q-id>`,
acknowledge it with `fgos questions ack <q-id>`, and resume with
`fgos backlog set <id> --status todo`. This is the same round trip whether
the person answers immediately or comes back later — there is no separate
"synchronous" shortcut. An item is only ever legitimately blocked on a
person when it is sitting in `awaiting-human`; anything else claiming to
be "waiting on someone" is a state that is lying about what's actually
happening.

A human gate (merging to trunk, a
Workflow gate step) is not this round trip: the human gate door
(`fgos gate`) decides, asks through the owner-question store, and the
guarded verb itself refuses without a grant, by name (`consent-missing`
naming the pending `q-` id, `consent-stale`, `consent-subject-unknown`,
`grant-outside-frame`, `merge-consent-missing`). A grant comes only from a
human channel: the Claude Code `AskUserQuestion` hook on the real answer
(a confined head's hook forwards it to the host), the dashboard, or a terminal with no agent CLI among its ancestors
(`fgos questions answer <q-id>` for an ask, `fgos gate grant --subject`
for a subject nobody asked about yet). An agent session that
tries to grant is refused `answer-not-owner`; an answer relayed through
chat grants nothing.
