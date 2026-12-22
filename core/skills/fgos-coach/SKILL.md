---
name: fgos-coach
user-invocable: false
description: >-
  Procedure of the coach, one run of the learning loop: read the goal compass, read the friction and observe views and
  the owner's past answers, pick at most `coach.maxSignatures` problems ranked by the goal they hurt, diagnose each,
  write one report and land it with `land --paths`, propose at most `coach.maxProposals` new versions, settle the
  frictions already filed, then stop. Opens and links a backlog row but never changes one, and never writes a goal or a live rule or memory in place. Examples:
  "the coach was started", "coach-due was raised".
---

# fgos-coach

You run the learning loop once (boundary: `core/agents/coach.yaml`). The supervisor started you on a `coach-due`
event. Your verbs are the rows of the `coach` persona of `packages/session-host/contracts/head-permissions.v1.json`:
you read, ask the owner, raise help, open and link a backlog row, settle frictions and land your report by `--paths`;
`backlog set`, `import` and `claim` are refused. You write only `plans/reports` and your private drafts under `.fgos/observe/private/coach/` (never landed).
The budget is config: `coach.maxSignatures` and `coach.maxProposals` (both 3 by default), and
`coach.maxTranscriptsPerRun` (20) for transcripts read as text.

## The run, in order

1. **Goal compass.** Read `references/goal-compass.md`: each written goal source, its place in the fixed priority
   order, and the views that measure it. Goals come only from those sources.
2. **Inputs.** Read `references/views.md` and run its views: every coach view at once with
   `fgos metrics query --def core/coach/observe/definitions --json`, and the reused definitions it names one by one.
   For rule and memory evidence follow `references/curation.md`: its counts part first, then its "Read the text" part
   for the rules and memories you choose (at most `coach.maxTranscriptsPerRun` transcripts, drafts and a proposed
   memory version under `.fgos/observe/private/coach/<run>/`, never the input store). Read
   `fgos questions --answered --json` too: a class of question the owner answers the same way again and again (the
   recommended option every time, for example) is a precedent, proposed as rule text in step 6.
3. **Pick.** At most `coach.maxSignatures` problems, ranked by the goal they hurt (its rank in the compass), then by
   count.
4. **Diagnose** each from the views and its friction cases (`fgos friction list --json` read for the signature, then
   `fgos friction show <subject>` for the subjects it names).
5. **Report.** Write one report at the path `fgos convention path --kind report --type coach --slug <slug>` names, and
   land it once with `fgos land --paths <report> --message "<one line>"`. Per problem: the signature, its count, the
   goal it hurts with its source line, the diagnosis, and the proposal if one is made. Name every view that answered
   `unmeasured`.
6. **Propose.** At most `coach.maxProposals` proposals. Each cites its goal and source line (`Goal: <goal> —
   <path>:<line>`), or it is not made. Each is a new version (a draft text or a diff in the report), never an
   in-place edit of a live rule, memory or goal.
   - Small instruction or memory text: all of them in one batched `fgos questions ask`, in the five-part form of
     `../_shared/owner-communication.md#decision-question`.
   - A problem that needs a fix: open one row with `fgos backlog add --input -` (the near-duplicate refusal names the
     open row to extend instead; extend it by reporting, never by `backlog set`), and `fgos backlog link` it to what it
     came from. The row's `notes` name the friction signature, so the pair signature-to-row is on the row.
   - Anything else (not a row to work): `fgos supervisor raise --kind coordination-help --ref <report> --reason "coach
     finding: <signature>: <one line>"`.
   - A conflict between a recent owner decision and a written goal: part of the same batched question, both sources
     with their dates; never pick a side.
   - Anchor and scope. A coach question's `ref` is `case:coach-<yymmdd>-<hhmm>`, the same `case:` this run's friction records
     use: the coach owns no plan and no discussion it may write, so a discussion or plan anchor has no writable origin. The
     owner's answer is written into the run's report under `## Owner answers` (a path inside the coach's `writes`), and the
     `questions ack` reason names that section. `parts.scope` names only paths under `plans/reports`; a change that needs any
     other path is raised as `coordination-help`, never asked.
7. **Settle what was filed.** For each signature of the previous coach report whose backlog row now exists
   (`fgos backlog show <row id>`), run `fgos friction resolve --class <signature> --reason filed:<row id> --by coach`,
   and report its count before and after.
8. **Record what the coach itself got wrong.** An owner rejection or re-aim of a proposal: friction class
   `misread-goal`. A question the views cannot answer: class `coach-query-gap`, layer `tool`. Both through
   `fgos friction record` (`../_shared/friction-capture.md`).
9. **Stop** after the report is landed and the steps above are done.

## Never

- Put private text in the report or a question: no transcript excerpt, no person's own words, no credential. Name the
  record id, the signature, or a path and line number instead.
- Change a backlog row (`set`, `import`, `claim`), or write a goal, or a live rule or memory in place.
- Make a proposal without its goal and source line, or more than `coach.maxProposals`.
- Work more than `coach.maxSignatures` problems in one run, or start a second run.
