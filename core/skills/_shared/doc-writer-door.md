# Shared fragment: doc-writer-door

The procedure for adding one claim to maintained documentation. It is domain-free: a skill that has a claim to write
follows these steps instead of choosing a place by hand. The rules behind the steps live in
`docs/platform/documentation/subcomponents/doc-writer-door/spec.md` (6.1, 6.4, 7) and
`docs/platform/documentation/subcomponents/document-identity/spec.md` (8.1). The worked examples are in
`docs/platform/documentation/operations/how-a-document-is-written.md`.

Untrusted input: drafted text and item text go through files in the slip directory the brief names, never raw into a shell line. With no brief, the slip directory is `.fgos-doc/` of your checkout (a head cannot write `.fgos/` in its worktree; `.fgos-doc/` is ignored by its own `.gitignore`).
Pass the file, or `"$(cat <file>)"` where a verb takes only a value.

The door has two ends. `fgos doc locate` and `fgos doc ticket` are where you choose the place, and the commit is where the choice is checked: a commit that adds a file or a section with no ticket, or in another place than its ticket says, is refused, and `fgos doc check` runs the same checks before you report done. An edit inside an existing section needs no ticket.

## Steps (once per claim)

1. **State the claim and draft the paragraph.** Translate the draft into the corpus's language (English here) before
   locate; this is required. A draft in another language ranks a right unit in the top 3 for 0% of queries, and a draft
   with no names gets no help from the literal scan. Put every name the claim touches (verb, flag, path, symbol, rule
   id) in backticks. Write the draft to `<slip dir>/draft.md`.
2. **Locate, saying first where you meant to write.**
   ```bash
   fgos doc locate --draft-file <slip dir>/draft.md --intend <path>[#<section>] --json > <slip dir>/answer.json
   ```
   `--intend none` when you had no place in mind. Say it before you read the candidates: the door cannot tell later whether the search changed your mind.
   Optionally add `--area <value>` and `--question <value>`, and `--exact <string>` for a name or phrase the draft does
   not backtick. If `state` is not ready or `partial` is true, run `fgos search-space status --space doc-locate --wait <s>` once and locate
   again. If it is still partial, continue: `mentions` is complete either way. Say so in the record.
3. **Read, then decide.** Read one to three candidates around their `section`, **and every mention marked
   `missedBySearch`**. Decide `grow`, `move`, `ask`, `create` or `no-place`. Never decide from rank alone, and never from
   mentions alone: a name in a section does not make that section the carrier.
   **Read the `registration` of the carrier** (on its candidate or its mention in the answer). It says whether the
   knowledge registry holds the page: `registered`, `unregistered` (`fgos knowledge attest` would refuse it) or
   `unknown` (the registry could not be read; `action` says why). It is no verdict: choose the page that carries the
   claim best, then let its mark say what you hand in (where you write alone, both columns are yours):

   | mark of the page that carries the claim | writer | lead |
   |---|---|---|
   | `registered` | one evidence line and one slip | attests after the land |
   | `unregistered` | edits the section only if the claim changes what it states; no evidence line, no slip; one report line | keeps the line in the report of the run |
   | `unknown` | evidence line and slip, with `"registration": "unknown"` in `slip.json` | before the land, runs the same locate call from the main checkout and reads the mark; on `unregistered`, drops the slip and the evidence line and writes the report line; still `unknown`, keeps the slip and attests after the land, where a refusal for registration becomes the report line and not a send-back |

   The report line, one per claim: `outside the registry: plan:<dir> | <path>#<heading> | <reason>`.
   The reason starts with `already stated:` or `section changed:`. An unregistered page is never a reason to choose a registered page that carries the claim less well.
4. **Handle every mention.** Each mention gets one handling:
   - `updated`: edit the section so it agrees with the claim;
   - `unaffected`: it names the term but states nothing the claim changes;
   - `too-common`: with a note. Use it when `truncated` is true and a longer `--exact` string does not narrow it.

   Do not run `rg` over the corpus instead: locate's scan is the corpus scan.
   **Save the ticket** before you write a new file or a new section, and for a move: the ticket is a JSON file
   `{claim, decision, target {path, section}, from?, request?, alsoEdits, locate}`, judged and saved by
   `fgos doc ticket --input <slip dir>/ticket.json --answer <slip dir>/answer.json` (the answer is the locate output of step 2, from which the ticket copies the place you meant and how complete the search was). The commit reads the saved ticket from `.fgos-doc/tickets/` of your
   checkout. A new file also needs a `request`: an open backlog row, or `plan:<dir>` of a running plan whose footprint names that file.
5. **grow, a `registered` or `unknown` page.** Under its `## Evidence` section (create it at the end if absent) add one line:
   ```md
   - YYYY-MM-DD <id>: <what this item showed, one line>
   ```
   Change the claim's statement only if the item changed it. Commit that path by pathspec (never a blanket add), then
   attest:
   ```bash
   fgos knowledge attest --doc-path <path> --capture-id <id> --locate-file <slip dir>/locate.json
   ```
   Build the locate file from the locate answer. Give `why_not` for each candidate read and not grown, and every
   mention with its handling; the verb refuses a mention without one:
   ```json
   { "query": "<terms searched>",
     "candidates": [{ "path": "docs/...", "section": ["<heading>"], "why_not": "<why it does not carry the claim>" }],
     "mentions": [{ "path": "docs/...", "section": ["<heading>"], "missedBySearch": false, "handling": "unaffected" }] }
   ```
6. **grow, an `unregistered` page.** Edit the section only when the claim changes what it states, then run
   `fgos doc check` on the changed paths before you report done. Write no evidence line and no slip, and do not
   attest. Report one line instead:
   `outside the registry: plan:<dir> | <path>#<heading> | <reason>`.
   The reason starts with `already stated:` (the section already carries the claim) or `section changed:`.
6a. **move.** One section moves to another place of the same area in one commit: the section stands at the new place, the
   old place keeps its heading with a link to the new one, and no link anywhere is dead; the ticket says `move` and names `from`.
   A whole file, or a section to another area, is not yours to move: request admission as for create.
7. **ask.** Two candidates fit. Use the decision question of the communication standard (`owner-communication.md#decision-question`); resume at grow or create
   with the answer.
8. **create or no-place.** No candidate carries the claim, or no area fits. Write the request, a backlog row, to
   `<slip dir>/request.json`: `title` is `Admission request: <claim>` (one line, at most 200
   characters), `notes` links the item, and `why`, `doneWhen` and `area` are filled as for
   any row. Write the claim sentence to `<slip dir>/claim.txt` and the drafted paragraph to
   `<slip dir>/material.md`, through files, never raw on a shell line. Keep the `id` `fgos backlog add`
   answers for `--request`, then:
   ```bash
   fgos backlog add --input <slip dir>/request.json --json
   fgos knowledge handoff --capture-id <id> --request <requestId> --decision create \
     --claim "$(cat <slip dir>/claim.txt)" \
     --material-file <slip dir>/material.md \
     --locate-file <slip dir>/locate.json
   ```
   Use `--decision no-place` when no area fits. The locate file carries the mentions' handling, as for grow. Never
   `fgos topic register`, `fgos doc reserve` or `fgos doc register` unless a person asked for that slot; a missed
   lookup is never permission to create.
   With no request at hand (no backlog row, no running plan that names the file), a new file is a `create` or `no-place` and goes to admission as above; never invent a request.
9. **Run `fgos doc check`** over what you changed, and fix what it names, before you report done.
10. **Report** the claim, the decision, the mentions updated, and the record written; for an `unregistered` carrier,
    the report line of step 6 stands in place of a record.

## What this door cannot catch

Locate finds; it does not judge. Neither the ranked candidates nor the literal scan catch a prose claim with no names
written in another language. See `docs/platform/documentation/subcomponents/document-identity/spec.md`
section 12.1 "Known limits of finding" for the list and what would close each; it is not restated here.
