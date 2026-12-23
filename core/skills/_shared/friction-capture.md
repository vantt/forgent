# Friction capture

Friction is anything that slowed you down or forced a detour. Recording it is a side channel: it never stops, delays or
changes your work, and a failed recording is not your problem.

## Record when

- a workaround was needed
- two rules or docs conflicted
- a tool or capability you needed was missing
- a doc or skill was wrong or stale
- you waited or retried
- a verb was refused (heads record workarounds, retries, waits and refused verbs too)
- the owner's reaction shows a message of yours fell short (the signal table of `owner-communication-signals.md`), or your
  own reflection shows it. Layer `owner-communication`; the signature (`--error-class`) names the kind of fault
  (permission-asking, unexplained-id, too-long, wrong-language, ...)

## Record how

1. Run `fgos friction classes` and reuse a signature that fits; coin a new one only when none does.
2. Run one `fgos friction record` with `--subject kind:id` (required: what the obstacle is about, for example
   `plan:<dir>` or `session:<id>`), `--kind` (bug, instability, missing, awkward or doc), `--layer`, `--error-class`,
   `--disposition`, `--producer` and `--ref kind:id` (repeatable) for the plan, phase or backlog row you serve (for example `--ref plan:plans/<dir>`,
   `--ref phase:<phase-id>` or `--ref backlog:<id>`). A head uses the same command; its request socket carries it.
   The host owns the value lists and tells you what it refuses.
3. A worker inside a Unit run that cannot run the command lists the same facts under `frictions` in its result claim
   (`kind`, `layer`, `errorClass`, `detail`), at most five; the run's settle step records each one with refs to the
   run, plan and phase.
4. A communication shortfall takes layer `owner-communication` and a fault signature as `--error-class`. Put a short
   redacted paraphrase of the owner's reaction and of your own message in `--detail`, never the owner's words
   verbatim, no names and no private details: a project may track friction records in git (this repository ignores
   `.fgos/observe/records/`; another project may not). Text that must stay private (the owner's words, a transcript
   excerpt, output that may hold a credential) goes with `--private-detail`: the record keeps only
   `fgos.friction.detail_ref` and the text goes to `.fgos/observe/private/<writerId>.jsonl`, a store that ignores
   itself in git. Only the coach reads that text back (`fgos friction show`, refused to every other head); any other
   head reads records with `fgos friction list`, which prints the reference, not the text; run it from the main checkout
   (from a linked worktree it finds no record), and read the records in `.data` of its answer. If the door refuses, write
   the same facts into your own working file (the discussion or the plan report) and record it once the door works;
   never lost, never blocking.

Never block on a refusal, never retry in a loop, and never record the same obstacle twice.
