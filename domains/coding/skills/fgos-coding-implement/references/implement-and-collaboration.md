# Implement and Collaboration — full mechanics

The full detail behind SKILL.md's Step 2.

## Doing it yourself or dispatching it

The dispatch decision and how a Unit is run and read are `fgos-workflow`. Here:

- **Your own session** — reading files, writing the real change.
- **A writing Unit** — capability `code:implement`; its writes list the files the item's plan says it changes
  (`'**'` only when the item genuinely spans the tree). The prompt carries the item's own `verify` command and points
  the worker at `../_shared/coding-worker-contract.md`, so the worker runs verify before it stops and never commits.
  A file that was already dirty inside the writes before the run is never committed by the runner: commit or restore
  it before the hand-back. Never write the change yourself to paper over a worker that did not finish its own half.

Either way, before editing a symbol yourself, apply the impact-analysis capability gate rather than assuming
GitNexus is on this machine (Rule: impact-analysis-capability-gate, in AGENTS.md; set in .fgos/instructions/effective/rules.json).

## When reality disagrees with what the item assumed

- a bug found in code you are already touching → fix it, and say so
  plainly when you return the item;
- functionality the item's own outcome depends on turns out to be
  missing → add it, for the same reason;
- a blocking issue in the path (broken import, obvious type error) →
  fix it;
- the fix would require redesigning scope or architecture beyond what
  the item describes → stop. Do not redesign inside an `executing` item.
  Park it instead: ask the owner (`fgos questions ask --input - --ref
  plan:<dir>#phase-<nn>`, five-part form) and set the item to
  `fgos backlog set <id> --status awaiting-human --waiting-on <q-id>`. Only
  the owner answers; the next session reads `fgos questions show <q-id>`,
  runs `fgos questions ack <q-id>` and sets the item back to `todo`.

A package install is the same kind of stop — it is a scope decision, not
an implementation detail; park it the same way rather than installing on
your own authority.

## Collaboration

Each interaction happens ONLY when its trigger actually matches; no
trigger matching means nothing to do. A helper is a dispatched subagent
or `fgos run`, and what it brings back is written where the work lives.

- **consult (sync)** — a named library/API/pattern surfaces that cannot
  be resolved from context already in hand. Get the finding
  (`fgos-researching`, or your own direct read) and write it, one line,
  into the plan's phase file or the hand-back note.
- **assist (sync)** — an independent scoped subtask exists whose
  footprint does not touch the file(s) you are currently editing. Hand it
  to a helper with its own writes and name its work product in the hand-back note.
- **advise (async)** — a product decision outside the locked decisions
  is needed, and the question passes the material/grounded/answerable
  filter. Park it as an owner question, exactly as in "When reality
  disagrees" above. The answer may reach a later session; that session
  reads it with `fgos questions show <q-id>`.
