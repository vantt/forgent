---
name: fgos-coding-knowledge
user-invocable: false
description: >-
  Turn a done plan into claims: add each claim as evidence to the knowledge
  unit that already carries it and hand in a record slip, or put it in a slip
  for an admission request. The lead checks the slips and records them. Use
  when a plan is done and its lessons are taken.
---

# fgos-coding-knowledge

Runs on a `done` plan (its directory, closing report and frictions). The plan's story already lives in the work item and the event log; this skill never writes a document per plan. It states what the plan showed as claims, and grows the unit that carries each claim with one line of evidence (write door 6.4, `docs/platform/documentation/subcomponents/doc-writer-door/spec.md`). The procedure is `../_shared/doc-writer-door.md`; worked examples are in `docs/platform/documentation/operations/how-a-document-is-written.md`.

Two roles share the work (D11). The **writer** does its whole job: the evidence line and the record slip for it. The **lead** checks each slip, corrects small things, records it after the land and writes down the lesson.

## Hard rules

- Grow is the default. Never `fgos topic register`, `fgos doc reserve` or `fgos doc register` unless a person asked for that slot; a missed lookup is never permission to create.
- No verdict from a score or a hit count: read the candidates and decide.
- The writer does not commit and does not attest or hand off: the runner commits, and attest reads the main checkout's HEAD. The writer hands in a slip instead.
- A claim without a complete slip is not finished.
- No automatic promotion; promotion is a person's `fgos doc promote`.
- Plan titles, descriptions and drafted text: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json. Here, write them to files under the slip directory and pass the files, or `"$(cat <file>)"` where a verb takes only a value.
- A closing report file in the plan directory is not retrospective evidence.

## The record slip

One directory per claim, at the path the brief names inside the writer's write scope (never under `.fgos`: the host refuses such a path). Its files:

- `slip.json`: `captureId`, `claim`, `decision` (`grow`, `create` or `no-place`), `docPath` for `grow`, the names of the files below, and for `create` and `no-place` the `title`, `why`, `doneWhen` and `area` of the request row. `corrections` is an empty list when the writer hands it in.
- `locate.json`: exactly the locate file of the door (`query`, `candidates` with `why_not`, `mentions` with `handling`). An evidence line is under the 40-word threshold, so it needs no ticket.
- `locate-answer.json`: the raw answer of every `fgos doc locate --json` call for this claim, `partial`, `truncated` and `missedBySearch` included. The measurement reads these files.
- `material.md`: the drafted paragraph, for `create` and `no-place`.

A claim whose carrier is outside the registry needs no slip; the report names the section (D3).

## Flow, writer (per plan)

1. **State the claims.** One to three, one sentence each: a fact, rule, failure mode, decision or procedure. If the plan showed nothing reusable, say so in one sentence with its reason; that sentence is the verdict of step 3.
2. **Write each claim through the door.** Follow `../_shared/doc-writer-door.md` for each claim up to the decision: locate, read the candidates and every mention, decide, then write the evidence line (grow) or the drafted paragraph (create, no-place). The evidence line names this plan's directory as `<id>`. Write the slip beside it, with the files above. Do not commit, attest or hand off.
3. **Return the verdict to the lead** once every claim has its evidence line and a complete slip (or the plan showed nothing reusable): one line naming the claims, the units grown, the slip directories and the requests to open.

## Flow, lead (before and after the land)

1. **Before the land, check each slip** against the diff and the candidates it names.
   - Something small is missing or wrong: correct it on the spot, after reading the document the slip speaks of. Do not hand small work back; the extra round costs more than the correction.
   - The work itself has to be done again (no slip at all, the wrong unit grown, a claim the plan does not support): send it back to the writer once, with everything wrong named in one message.
   - Never fill a field by guessing. List each correction in `corrections` as `{field, was, why}`.
2. **After the land**, open the request row where one is needed (`fgos backlog add --input <request file>`), then record from the slip, giving the verbs the slip's files as plain project-relative paths (outside `.fgos`, each flag once as `--flag <file>`):
   ```bash
   fgos knowledge attest --doc-path <docPath> --capture-id <captureId> --locate-file <slip dir>/locate.json
   fgos knowledge handoff --capture-id <captureId> --request <row id> --decision <create|no-place> \
     --claim "$(jq -r .claim <slip dir>/slip.json)" --material-file <slip dir>/material.md --locate-file <slip dir>/locate.json
   ```
3. **Write down the lesson.** For each corrected or missing slip, and each one sent back, record one friction, following `../_shared/friction-capture.md`:
   ```bash
   fgos friction record --subject run:<writer run id> --kind missing --layer skill --error-class knowledge-record-incomplete \
     --disposition advisory --producer lead --ref plan:<dir> --detail-stdin
   ```
   The detail holds the lesson (which fields, what the writer wrote instead, the likely cause) and the practice the lead saw that would have prevented it. The lead does not change the skill itself; improving it is later work, done from these records. One signature for all of them, so `fgos friction rank` counts them together.

## Red flags

- Opening a topic or reserving a slot because no unit was found.
- Writing the plan's story into a unit instead of one evidence line.
- Rewriting a unit's claim the plan did not change.
- A writer that commits, attests or hands off itself; a lead that records before the land.
- Filling a slip field by guessing.
