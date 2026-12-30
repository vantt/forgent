---
name: fgos-coding-knowledge
user-invocable: false
description: >-
  Turn a done plan into claims: where the knowledge registry holds the page
  that already carries a claim, add it there as evidence and hand in a record
  slip (else one report line); with no carrier, put it in a slip for an
  admission request. The lead checks the slips and records them. Use when a
  plan is done and its lessons are taken.
---

# fgos-coding-knowledge

Runs on a `done` plan (its directory, closing report and frictions). The plan's story already lives in the work item and the event log; this skill never writes a document per plan. It states what the plan showed as claims, and grows the unit that carries a claim with one line of evidence; a claim whose carrier the registry does not hold gets its report line instead (table in The record slip; write door 6.4, `docs/platform/documentation/subcomponents/doc-writer-door/spec.md`). The procedure is `../_shared/doc-writer-door.md`; worked examples are in `docs/platform/documentation/operations/how-a-document-is-written.md`.

Two roles share the work. The **writer** does its whole job: for a carrier the registry holds, the evidence line and the record slip for it; for one it does not hold, the report line. The **lead** checks each slip, corrects small things, records it after the land and writes down the lesson.

## Hard rules

- Grow is the default. Never `fgos topic register`, `fgos doc reserve` or `fgos doc register` unless a person asked for that slot; a missed lookup is never permission to create.
- No verdict from a score or a hit count: read the candidates and decide.
- The writer does not commit and does not attest or hand off: the runner commits, and attest reads the main checkout's HEAD. The writer hands in a slip or a report line instead.
- A claim is finished with a complete slip or with its report line, as the `registration` of its carrier says (The record slip).
- No automatic promotion; promotion is a person's `fgos doc promote`.
- Plan titles, descriptions and drafted text: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json. Here, write them to files under the slip directory and pass the files, or `"$(cat <file>)"` where a verb takes only a value.
- A closing report file in the plan directory is not retrospective evidence.

## The record slip

One directory per claim that hands in a slip, at the path the brief names inside the writer's write scope (never under `.fgos`: the host refuses such a path). Its files:

- `slip.json`: `captureId`, `claim`, `decision` (`grow`, `create` or `no-place`), `docPath` for `grow`, `registration` (the value `unknown`, only when the carrier's mark is `unknown`), the names of the files below, and for `create` and `no-place` the `title`, `why`, `doneWhen` and `area` of the request row. `corrections` is an empty list when the writer hands it in.
- `locate.json`: exactly the locate file of the door (`query`, `candidates` with `why_not`, `mentions` with `handling`). An evidence line is under the 40-word threshold, so it needs no ticket.
- `locate-answer.json`: the raw answer of every `fgos doc locate --json` call for this claim, `partial`, `truncated` and `missedBySearch` included. The measurement reads these files.
- `material.md`: the drafted paragraph, for `create` and `no-place`.

For `grow`, the `registration` of the carrier in the locate answer says what is handed in (`create` and `no-place` have no carrier and always hand in their slip):

| mark of the page that carries the claim | writer | lead |
|---|---|---|
| `registered` | one evidence line and one slip | attests after the land |
| `unregistered` | edits the section only if the claim changes what it states; no evidence line, no slip; one report line | keeps the line in the report of the run |
| `unknown` | evidence line and slip, with `"registration": "unknown"` in `slip.json` | before the land, runs the same locate call from the main checkout and reads the mark; on `unregistered`, drops the slip and the evidence line and writes the report line; still `unknown`, keeps the slip and attests after the land, where a refusal for registration becomes the report line and not a send-back |

The report line, one per claim: `outside the registry: plan:<dir> | <path>#<heading> | <reason>`. The reason starts with `already stated:` or `section changed:`. An unregistered page is never a reason to choose a registered page that carries the claim less well.

## Flow, writer (per plan)

1. **State the claims.** One to three, one sentence each: a fact, rule, failure mode, decision or procedure. If the plan showed nothing reusable, say so in one sentence with its reason; that sentence is the verdict of step 3.
2. **Write each claim through the door.** Follow `../_shared/doc-writer-door.md` for each claim up to the decision: locate, read the candidates and every mention, decide, read the `registration` of the carrier, then write the evidence line (grow, `registered` or `unknown`), the report line (grow, `unregistered`) or the drafted paragraph (create, no-place). The evidence line names this plan's directory as `<id>`. Write the slip beside the evidence line or the paragraph, with the files above; an `unregistered` carrier gets none. Do not commit, attest or hand off.
3. **Return the verdict to the lead** once every claim is finished, by a complete slip or by its report line (or the plan showed nothing reusable): one line naming the claims, the units grown, the slip directories and the requests to open, followed by each report line as written.

## Flow, lead (before and after the land)

1. **Before the land, check each slip** against the diff and the candidates it names, and each report line against the section it names.
   - A slip with `"registration": "unknown"`: run the same locate call from the main checkout and read the mark. On `unregistered`, drop the slip and the evidence line and write the report line. Still `unknown`, keep the slip.
   - Something small is missing or wrong: correct it on the spot, after reading the document the slip speaks of. Do not hand small work back; the extra round costs more than the correction.
   - The work itself has to be done again (a claim with no slip and no report line, the wrong unit grown, a claim the plan does not support): send it back to the writer once, with everything wrong named in one message.
   - Never fill a field by guessing. List each correction in `corrections` as `{field, was, why}`.
2. **After the land**, open the request row where one is needed (`fgos backlog add --input <request file>`), then record from the slip, giving the verbs the slip's files as plain project-relative paths (outside `.fgos`, each flag once as `--flag <file>`). Keep each report line in the report of the run. Where the slip says `unknown` and attest refuses the page for its registration, that becomes the report line, not a send-back:
   ```bash
   fgos knowledge attest --doc-path <docPath> --capture-id <captureId> --locate-file <slip dir>/locate.json
   fgos knowledge handoff --capture-id <captureId> --request <row id> --decision <create|no-place> \
     --claim "$(jq -r .claim <slip dir>/slip.json)" --material-file <slip dir>/material.md --locate-file <slip dir>/locate.json
   ```
3. **Write down the lesson.** A claim with a report line is not a missing slip and leaves no friction. For each corrected or missing slip, and each one sent back, record one friction, following `../_shared/friction-capture.md`:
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
