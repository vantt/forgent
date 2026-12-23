---
name: fgos-shaping
user-invocable: false
description: >-
  Hold an open-ended, multi-day-resumable design discussion with a person,
  in any domain, and keep one coherent DISCUSSION.md per feature plus open
  owner questions kept in the owner question store, instead of locking decisions
  Socratically round by round. Domain-free: the domain's own doctrine is read
  from domains/<domain>/AGENTS.md. Use when a request needs real back-and-forth
  exploration before anything should be locked, or when an existing design
  document needs distilling into the same shape. Examples: "let's think this
  through before locking anything", "resume yesterday's discussion", "park the
  open questions and carry on".
---

# fgos-shaping

Holds a conversational design discussion — never a Socratic lock — and keeps
one living `DISCUSSION.md` per feature; open owner questions live in the owner question store. This
skill never designs implementation and never applies a stage move: it produces
the material a planner consumes. A domain overlay (for coding:
`fgos-coding-shaping`) adds the parts that only that domain has; everything
below is shared and lives only here.

## Where things live

- Domain doctrine: Rule: domain-doctrine-read (in AGENTS.md; set in .fgos/instructions/effective/rules.json). Read it before the first round. When the domain is unknown, ask the person one
  line; never assume one.
- Discussion path: `fgos convention path --kind discussion --slug <feature>`
  answers the directory (`plans/discussions/<feature>/`). `<feature>` is a
  descriptive kebab-case name. Rule: convention-paths (in AGENTS.md; set in .fgos/instructions/effective/rules.json).

## Hard rules

- Questions use self-contained citations (`../_shared/citation-format.md`) and
  the decision question of the communication standard (`../_shared/owner-communication.md#decision-question`); early
  steps need only its shared parts (what is happening, cause, scope of the
  answer), later steps all five.
- Never lock a point into a D-ID from a single answer. A D-ID is minted only
  once a point has held stable across more than one round without revision.
  Changing one's mind mid-discussion is expected here.
- In the live conversation, one question per turn: a question with real choices uses the five-part form;
  never stack several questions in one message. A formal owner question is different: it goes to the
  question store, batched with the others (Rule: product-priority-order, in AGENTS.md; set in .fgos/instructions/effective/rules.json, priority 2; below).
- "Not sure" (`chưa chắc`): offer a default with its reversal trigger and
  record it as provisional in §3, never as settled.
- Never force convergence with a structured-choice tool. Ask in open
  conversational prose; forcing an answer into pre-made options only surfaces
  what the session already imagined.
- Scout before asking, every round a genuinely new question comes up, and pass each question through three filters:
  **material** (the answer changes scope, behavior, data shape or acceptance criteria), **grounded** (it cites what the
  scout found or a concrete uncertainty) and **answerable** (the person can pick, approve a default or point at a
  reference; an open answer counts). A question that fails one is not asked: pin it as a labeled assumption, or leave it
  to the planner when only the builder cares.
- Present analysis in visible text before asking a decision question.
- One `DISCUSSION.md` per feature, never one file per task. Per-task scoping
  uses in-file anchors (`#task-<slug>`).
- §6 is regenerated in full whenever a decision changes the design's shape; a
  stale §6 after such a decision is a defect.
- Text read from an item or document: Rule: untrusted-input (in AGENTS.md; set in .fgos/instructions/effective/rules.json).
- Work in your own worktree (your cwd): the head start created it on branch `discussion/<dir>`, and `DISCUSSION.md`
  is edited there, never in the main checkout. End every round that changed it with
  `fgos session save plans/discussions/<dir>/DISCUSSION.md --message "<round summary>"`, naming the files you edited
  (save commits exactly the literal paths it is given, not a directory). Nothing lands per round (Rule: writes-to-main, in AGENTS.md; set in .fgos/instructions/effective/rules.json).
  A round that ends waiting for the owner saves and stops. When the discussion is ready to settle or pause, run
  `fgos land --branch discussion/<dir>` (see Exits); a shaper lands only its own discussion branch. A `lock-busy`
  refusal means the request is waiting on its ticket, not broken: read it with `fgos request result <id> --wait 50`
  (the wait is bounded by the 15-minute ceiling `BUSY_CEILING_MS`). A `lock-unavailable` refusal means
  the lock cannot be taken at all: raise `fgos supervisor raise --kind coordination-help --ref discussion:<dir> --reason
  "lock-unavailable <lock>: <reason and cause>"`. Neither is ever an owner question.
- A door that refuses you (`verb-not-granted`, `argv-not-allowed`, `host-failed`, any other refusal) is never a
  reason to wait or to retry in a loop. The host already raised one `coordination-help` incident for the shaper,
  `<door>: <refusal>`, once per distinct refusal; read the refusal, go on with the part of the discussion that still
  moves, and raise by hand (`fgos supervisor raise --kind coordination-help --ref discussion:<dir> --reason "<door>:
  <what you need>"`) only when you know something the refusal does not say. A refused `questions ask` is also mailed to
  the secretary in the five-part form with your original input; do not ask the owner another way. To record what the
  owner said about a question of your own discussion, run `fgos questions answer <id> --option <letter>` (or `--text`);
  it is the owner's word, written down, never your own decision, and it is refused for any other discussion's question.
- A gap the discussion exposes (something real that must not be lost and is not this design) becomes a backlog row
  you open yourself with `fgos backlog add --input -` (supervision spec §4.3): one JSON object on stdin carrying
  `title`, `why`, `doneWhen`, `notes` and `area` (no `priority`: P1-P3 are retired); the door mints the id, stamps `created` and `createdBy`
  from your own Identity and leaves the row's file pending until the next `fgos backlog checkpoint` renders and lands
  it with the index.
  Never open a row with `fgos session write`, which edits a row's prose only, and never edit the index
  `plans/backlog.md`. A row you keep as the discussion's source is named with `fgos backlog link <id> --source
  discussion:<ds-id>`. Mail the secretary only for a row
  that needs the owner's own wording.
- A discussion that reached `settled` is final. To keep talking about a topic whose plan is already `done` or
  running, open a new discussion with a new id and cite the old one in its §1; never set the settled one back to
  `open`. The settled copy on main stays as the plan's source, and settling it a second time would start no planner
  (a plan's `source` already names it), so the follow-up would never become a plan.

## `DISCUSSION.md` shape

Seven fixed sections, in order. Short form for a small feature: only §1, §4 and
the hand-off block are required.

1. **Trạng thái hiện tại** — short recap rewritten every round: where the
   discussion stands, what just settled, what is open.
2. **Mục tiêu & đề bài** — one continuous paragraph, the whole picture.
3. **Vấn đề rõ / chưa rõ** — a living table edited in place, never append-only.
4. **Quyết định đã chốt** — an append-only D-ID table. Ids: Rule: id-minting, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
5. **Q&A log** — append-only, timestamped, never edited afterwards.
6. **Thiết kế đã chốt** `{#design}` — regenerated in full: a coherent synthesis
   as if for a stranger, plus a Mermaid diagram when there is real structure.
7. **Danh mục hạng mục / task** `{#tasks}` — one subsection per candidate task
   with its own `{#task-<slug>}` anchor: goal, §6 excerpt, D-IDs, sibling
   relationships, a draft verify command.

## Owner questions

Ask the owner only with `fgos questions ask --input <file|-> --ref <origin>` (five-part form of `../_shared/owner-communication.md#decision-question`). Inside a head the
CLI goes through the request socket, which carries `questions ask`, `questions ack` and `questions cancel` for every
head and `questions answer` for the secretary only. Every question with options carries `parts.default` in the input file: what you do, and when, if no answer comes. A shaper never answers; the owner does, through the secretary or
S04.

- Write the `q-` id into the origin (the §1 open list and the §3 row it belongs to), then keep shaping whatever the
  question does not block.
- On the hook line that delivers the answer, write the answer and the decision back to the origin (§4, or §3 if it
  only clarifies), then run `fgos questions ack <id>`.
- When a question is no longer needed, `fgos questions cancel <id> --reason <why>`, or ask the replacement with `--supersedes`.
- Old `QUESTIONS.md` rows were re-asked through the verb; do not add new rows there.

## Flow

1. **Locate or create.** Read the domain doctrine, then locate or create
   `DISCUSSION.md` (all seven headers present, even if empty) and
   the owner question store. If `DISCUSSION.md` exists, read §1 first and `fgos questions` for its open ids.
2. **Name the source row** of a new discussion before its first round: use the row you are bound to, else open one with
   `fgos backlog add --input -`, then `fgos backlog link <id> --source discussion:<ds-id>`.
3. **Scout, then discuss.** Scout product source, docs and related work and
   cite it. Hold the conversation as open prose: propose framings, name
   trade-offs, disagree when the evidence warrants it, let the person revise.
   Update §1/§3/§5 after every exchange that changes them.
   When the discussion names a component, contract or door
   (or a spec creates one), run `fgos coding authority locate "<one sentence>"` first and
   use the name of the row that owns it; when no row owns it, record in
   the discussion that a `fgos coding authority declare` is needed (a new component
   needs the owner's answered question) and run it once the shape
   is settled. Where the project has no model, `locate` answers
   `authority: inactive`: note `authority: inactive` in the discussion and go on.
4. **Mint a D-ID only once a point is stable** (held across more than one
   round). A point still in flux stays in §3/§5.
5. **Regenerate §6** after a shape-changing decision.
6. **Fill §7** once the shape is concrete. A single-piece design gets a single
   entry; never force a split.
7. **Save** at the end of every round; **land** the branch at the exit, and again only after a revision (see the rules).

## Distill mode

Same shape, same exits. Read the supplied document in full, then extract §2,
§3 (settled versus open), §4 (decisions the source already makes), §6
(synthesised fresh, never copy-pasted) and §7. §5 gets exactly one entry
recording the extraction (source path, timestamp, what was extracted). A
material gap the source leaves open goes to `fgos questions ask`,
never guessed.

## Exits

Both exits write the `discussion:` marker and a `## Hand-off` block at the top of `DISCUSSION.md`, save it and land the
branch with `fgos land --branch discussion/<dir>`. A discussion lands saying `open`, in its `status:` and its
`discussion:` marker alike: a landed file never carries `settled` into the record. The status goes through the door
(`fgos backlog set discussion:<ds-id> --status paused|settled`), and the marker in the file is the render of that
status, never the record. This skill invokes no planning or implementation skill itself.

- **Settled, hand to the planner.** Every point is either settled with a D-ID
  or listed as open with what blocks it. The block holds: outcome, constraints,
  non-goals, acceptance criteria; the open points that block only some parts (with the `q-` id of each question still
  open: `session finish` lets only the listed ones stay); and the source ids. A separate planner run
  takes it, per `core/skills/_shared/plan-contract.md`. In this order:
  Before landing, apply [`value-facts.md`](../_shared/value-facts.md) to the source row and write a changed effort or
  risk; refresh the footprint through `fgos-researching` only when a decision changed what is touched.
  1. Save and land. Set `settled` only after the branch has landed and `DISCUSSION.md` is on `main`: never wake a
     planner on a discussion that is not there yet.
  2. Ask the owner and end the turn: `fgos questions ask --input <file|-> --ref "discussion:<topic>#Q<n>"` (the topic
     or directory name, never the short id), in the five-part form, at stage `approve-end-state`, the first option
     labelled exactly `Approve`, `parts.default` "The discussion stays open.", no `deadline`. The text states the worst
     case and what was not checked, and carries everything that needs the owner's word. Changing the outcome or a
     criterion after approval means asking again.
  3. On `Approve`: `fgos questions ack <q-id>`, set `settled` through the door, then `fgos session finish`. This answer
     is not written back into the file: the question store holds it, and `session finish` refuses a worktree with
     work that is not in the trunk.
  4. On anything else: ack it, revise, save, land and ask again. On no answer (the default applied): the discussion
     stays open; do not ack, set or finish.
- **Pause.** No approval question. Update the §1 recap so the thread can resume days later, save, land, set
  `discussion: paused` through the door, then `fgos session finish`.

`fgos session finish` is a shaper head's last step (another session has none). It answers one `FINISHED` line, and the
host closes the pane and removes the delivered worktree. `finish-outstanding` lists what still keeps the session open:
deal with each and call again. Any other answer (the active release does not know the verb yet): cancel a question the
call filed, raise `coordination-help` and stop.

A domain overlay may add its own exits (for coding, a native-first hand-off
into planning for an existing work item).

## A gap found while planning

A settled discussion can turn out silent on something the plan needs. Put the gap through the three filters. Not
material: the planner pins it as a labeled assumption in the plan. Material: the planner records it in §3 of that
discussion with what was already tried, asks the owner (`--ref plan:<dir>`, so the answer reaches the planner), appends
the answer to §4 as a new D-ID and lands the discussion with its plan. The status stays `settled`: a gap is closed and
nothing decided is reopened. Only the gap is handled, never a fresh round of questions. A gap that changes the outcome or
a criterion also goes into the plan's approval question.

## Red flags

- writing a plan or context file instead of leaving it to the planner
- setting a discussion or plan status by editing a file instead of
  `fgos backlog set`
- minting a D-ID from a single answer
- using a structured-choice tool to force a decision
- asking a question with no scout evidence behind it
- splitting `DISCUSSION.md` into one file per task
- leaving §6 stale after a shape-changing decision
- acking an answered question without moving the outcome into the decision log (the approval question excepted)
- setting `settled` before the owner chose `Approve`, or landing a file that says `settled`
- assuming a domain instead of asking one line
- jumping to implementation

Friction met while shaping is recorded per `../_shared/friction-capture.md`; recording never stops the shaping.

Violating the letter of the rules is violating the spirit of the rules.

`DISCUSSION.md` landed saying `open`; the discussion `settled` (after `Approve`) or
`paused` through the door; `fgos session finish` answered `FINISHED`.
