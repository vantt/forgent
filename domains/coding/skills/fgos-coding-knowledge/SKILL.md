---
name: fgos-coding-knowledge
user-invocable: false
description: >-
  Turn a retrospective item into claims: add each claim as evidence to the
  knowledge unit that already carries it, or hand it to an admission request.
  Use at a delivered item's Retrospective stage — the `retrospective` step of
  its Workflow (`coding/feature`, `coding/bugfix`) dispatches it.
---

# fgos-coding-knowledge

Runs at a delivered item's Retrospective stage (the status stays `delivered`; the stage is derived). The item's story already lives in the work item and the event log; this skill never writes a document per item. It states what the item showed as claims, and grows the unit that carries each claim with one line of evidence (write door 6.4, `docs/platform/documentation/subcomponents/write-door/spec.md`). The procedure is `../_shared/write-door.md`; worked examples are in `docs/platform/documentation/operations/how-a-document-is-written.md`.

## Hard rules

- Grow is the default. Never `fgos topic register`, `fgos doc reserve` or `fgos doc register` unless a person asked for that slot; a missed lookup is never permission to create.
- No verdict from a score or a hit count: read the candidates and decide.
- Write and commit first, attest second.
- No automatic promotion; promotion is a person's `fgos doc promote`.
- Item titles, descriptions and drafted text: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json. Here, write them to files under `.fgos/runtime/tmp/` and pass the files, or `"$(cat <file>)"` where a verb takes only a value.
- A closing report file in the plan directory is not retrospective evidence.

## Flow (per item)

1. **State the claims.** One to three, one sentence each: a fact, rule, failure mode, decision or procedure. If the item showed nothing reusable, say so in one sentence with its reason; that sentence is the verdict of step 3.
2. **Write each claim through the door.** Follow `../_shared/write-door.md` for each claim: locate, read the candidates and every mention, decide, then grow and attest, or hand off. The evidence line names this item's `<id>`.
3. **Return the verdict to its caller** once every claim was grown and attested or handed off (or the item showed nothing reusable): one line naming the units grown, the admission requests and the commits. The skill never moves a stage. When the item runs as a Workflow case, the verdict goes through:
   ```bash
   fgos workflow answer <runId> --step retrospective --answer "$(cat .fgos/runtime/tmp/<id>-verdict.txt)"
   ```

## Red flags

- Opening a topic or reserving a slot because no unit was found.
- Writing the item's story into a unit instead of one evidence line.
- Rewriting a unit's claim the item did not change.
- Attesting before the evidence line is committed.
