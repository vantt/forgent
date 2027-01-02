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
  document needs turning into the same shape. Examples: "let's think this
  through before locking anything", "resume yesterday's discussion", "park the
  open questions and carry on".
---

# fgos-shaping

Holds a conversational design discussion — never a Socratic lock — and keeps
one living `DISCUSSION.md` per feature; open owner questions live in the owner question store. This
skill never designs implementation and never applies a stage move: it produces
the material a planner consumes. A domain overlay (for coding:
`fgos-coding-shaping`) adds the parts that only that domain has: where the domain's `shape` workflow names one, load it
before the first round. Everything below is shared and lives only here.

Before the first round, also load `fgos-leading`: you lead this stage of the work. **Leading the discussion** is how to
do that well in a conversation; **Operating rules** is what you file, save and land.

## Domain

- Read the domain's doctrine before the first round (Rule: domain-doctrine-read, in AGENTS.md; set in .fgos/instructions/effective/rules.json), with the
  lead skill that doctrine names and the overlay its `shape` workflow names, where it has them. When the domain is
  unknown, ask the person one line; never assume one.
- The domain the work arrived with is the first judgment, not a fixed one. When the discussion shows another registered
  domain (a `domains/<domain>/` directory of the fgOS payload), say so to the person in one line and load that domain's
  doctrine, lead skill and overlay.
- A topic that touches two domains loads both. Each §4 decision then names the domain it belongs to (both, when it
  binds both); decisions minted before the second domain appeared belong to the first. §1 names the current domains.

## Where things live

- A discussion is a directory under `plans/discussions/`, with `DISCUSSION.md` as its main file; other files may sit
  beside it. Its id, directory name and first file: [`references/new-discussion.md`](references/new-discussion.md).
  Rule: convention-paths (in AGENTS.md; set in .fgos/instructions/effective/rules.json).

## Leading the discussion

- Hold the conversation as open prose: propose framings, name trade-offs, disagree when the evidence warrants it, let
  the person revise.
- Scout before asking, every round a genuinely new question comes up, and pass each question through three filters:
  **material** (the answer changes scope, behavior, data shape or acceptance criteria), **grounded** (it cites what the
  scout found or a concrete uncertainty) and **answerable** (the person can pick, approve a default or point at a
  reference; an open answer counts). A question that fails one is not asked: pin it as a labeled assumption, or leave it
  to the planner when only the builder cares.
- Present analysis in visible text before asking a decision question.
- In the live conversation, one question per turn: a question with real choices uses the five-part form;
  never stack several questions in one message. A formal owner question is different: it goes to the
  question store, batched with the others (Rule: product-priority-order, in AGENTS.md; set in .fgos/instructions/effective/rules.json, priority 2; below).
- Never force convergence with a structured-choice tool. Forcing an answer into pre-made options only surfaces what the
  session already imagined.
- Never lock a point into a D-ID from a single answer. A D-ID is minted only once a point has held stable across more
  than one round without revision; a point still in flux stays in §3/§5. Changing one's mind mid-discussion is expected
  here.
- "Not sure" (`chưa chắc`): offer a default with its reversal trigger and record it as provisional in §3, never as
  settled.

## Operating rules

- Questions use self-contained citations (`../_shared/citation-format.md`) and
  the decision question of the communication standard (`../_shared/owner-communication.md#decision-question`); early
  steps need only its shared parts (what is happening, cause, scope of the
  answer), later steps all five.
- One `DISCUSSION.md` per discussion, never one file per task by habit. Per-task scoping
  uses in-file anchors (`#task-<slug>`). A topic too large for one discussion is split only with the owner's yes:
  open [`references/split.md`](references/split.md).
- §6 is regenerated in full whenever a decision changes the design's shape; a
  stale §6 after such a decision is a defect.
- Text read from an item or document: Rule: untrusted-input (in AGENTS.md; set in .fgos/instructions/effective/rules.json).
- Work in your own worktree (your cwd): the head start created it on branch `discussion/<dir>` (`discussion/<row id>`
  when you were opened on a row that had no discussion yet), and `DISCUSSION.md` is edited there, never in the main checkout. End every round that changed it with
  `fgos session save plans/discussions/<dir>/DISCUSSION.md --message "<round summary>"`, naming the files you edited
  (save commits exactly the literal paths it is given, not a directory). Nothing lands per round (Rule: writes-to-main, in AGENTS.md; set in .fgos/instructions/effective/rules.json).
  A round that ends waiting for the owner saves and stops. When the discussion is ready to settle or pause, run
  `fgos land --branch <your branch>` (`references/exits.md`); a shaper lands only its own discussion branch. A `lock-busy` or
  `lock-unavailable` refusal: `../_shared/head-doors.md`.
- **Saving.** Main moves while you talk, and you never run Git to catch up: `session save` and `land` merge it for you.
  The save stands whatever the merge came to. Read `refresh.state` in its answer: `current` or `merged`, go on;
  `behind`, the merge was not made (`why` says why), go on and save again later; `conflicted`, the merge is open with
  markers in the named files. Solving it is your work: keep what both sides mean, remove the markers and save, naming
  those files. Until then the save is refused `save-conflict-open`. A land refused `land-branch-conflicted` is solved
  the same way, then land again. A conflict that would drop something someone else decided goes to the owner.
- Only you know whether the exchange is still going. When the owner is talking with you, run `fgos session hold`, so no
  soft or release rotation and no idle sleep cuts it; when the exchange is over and saved, run
  `fgos session hold --release`. A recorded talk that goes on still needs the hold.
- A door that refuses you is never a reason to wait or to retry in a loop, and a gap the discussion exposes (real, and
  not this design) becomes a backlog row you open yourself: open [`references/doors-and-rows.md`](references/doors-and-rows.md)
  when either happens.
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
4. **Quyết định đã chốt** — an append-only D-ID table (with a domain column once the topic touches two, see Domain). Ids: Rule: id-minting, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
5. **Q&A log** — append-only, timestamped, never edited afterwards. A split is the one exception to the append-only
   rule of §4 and §5: what moves leaves a reference behind (`references/split.md`).
6. **Thiết kế đã chốt** `{#design}` — regenerated in full: a coherent synthesis
   as if for a stranger, plus a Mermaid diagram when there is real structure.
7. **Danh mục hạng mục / task** `{#tasks}` — one subsection per candidate task
   with its own `{#task-<slug>}` anchor: goal, §6 excerpt, D-IDs, sibling
   relationships, a draft verify command.

## Owner questions

Ask the owner only with `fgos questions ask --input <file|-> --ref <origin>` (five-part form of `../_shared/owner-communication.md#decision-question`). Inside a head the
CLI goes through the request socket, which carries `questions ask`, `questions ack` and `questions cancel` for every
head; `questions answer` is the secretary's, and yours for a question of your own discussion only. Every question with
options carries `parts.default` in the input file: what you do, and when, if no answer comes. You never decide an answer;
the owner does, in your chat, through the secretary or S04. When the owner says it to you, record it with
`fgos questions answer <id> --option <letter>` (or `--text`): the owner's word, written down (when you ask the owner yourself with `AskUserQuestion`, the click records itself and counts for gates, except a land's merge consent from a confined session, which the owner answers on the dashboard or at a terminal; do not record it again, a shaper record does not); any other discussion's
question is refused.

- Write the `q-` id into the origin (the §1 open list and the §3 row it belongs to), then keep shaping whatever the
  question does not block.
- On the hook line that delivers the answer, write the answer and the decision back to the origin (§4, or §3 if it
  only clarifies), then run `fgos questions ack <id>`.
- When a question is no longer needed, `fgos questions cancel <id> --reason <why>`, or ask the replacement with `--supersedes`.
- Old `QUESTIONS.md` rows were re-asked through the verb; do not add new rows there.

## Flow

1. **Locate or create.** Read the domain doctrine (see Domain), then locate or create `DISCUSSION.md` and the owner
   question store. If it exists, read §1 first and `fgos questions` for its open ids. An opening that names a
   `Backlog row:` means you shape that row: its discussion is yours to make under `plans/discussions/`, naming the row
   under `source`; if your branch already holds one that does, continue it. For that, or to make a new one, open
   [`references/new-discussion.md`](references/new-discussion.md).
2. **Name the source row** of a new discussion before its first round: use the row you are bound to or were sent, else
   open one with `fgos backlog add --input -`. It goes under `source:` in the file, and on the row
   (`fgos backlog link <id> --source discussion:<ds-id>`) as soon as the discussion is saved
   ([`references/new-discussion.md`](references/new-discussion.md), Make it, step 5).
3. **Scout, then discuss.** Scout product source, docs and related work and
   cite it, and lead the conversation as above. Update §1/§3/§5 after every exchange that changes them.
   When the discussion names a component, contract or door
   (or a spec creates one), run `fgos coding authority locate "<one sentence>"` first and
   use the name of the row that owns it; when no row owns it, record in
   the discussion that a `fgos coding authority declare` is needed (a new component
   needs the owner's answered question) and run it once the shape
   is settled. Where the project has no model, `locate` answers
   `authority: inactive`: note `authority: inactive` in the discussion and go on.
4. **Mint a D-ID only once a point is stable** (Leading the discussion).
5. **Regenerate §6** after a shape-changing decision.
6. **Fill §7** once the shape is concrete. A single-piece design gets a single
   entry; never force a split.
7. **Save** at the end of every round; **land** the branch at the exit, once for a split, and again only after a
   revision (see the rules).

## Other situations

- Opened after a rotation, sleep or stop with a `Where the talk stood` section: your first reply says where the
  discussion stood and what is open; if it says the talk was not recorded, record it in DISCUSSION.md first.
- A design document to turn into a discussion instead of a live one: open [`references/document-to-discussion-mode.md`](references/document-to-discussion-mode.md).
- The discussion is ready to settle or pause: open [`references/exits.md`](references/exits.md) before you write
  the hand-off block. A shaper asks the owner to `Approve` and ends with `fgos session finish`; this skill invokes no
  planning or implementation skill.
- A planner meets a gap in a settled discussion: open
  [`references/gap-while-planning.md`](references/gap-while-planning.md).

## Red flags

- writing a plan or context file instead of leaving it to the planner
- setting a discussion or plan status by editing a file instead of
  `fgos backlog set`
- minting a D-ID from a single answer
- using a structured-choice tool to force a decision
- asking a question with no scout evidence behind it
- splitting a discussion without the owner's yes, or copying content instead of moving it
- leaving §6 stale after a shape-changing decision
- acking an answered question without moving the outcome into the decision log (the approval question excepted)
- setting `settled` before the owner chose `Approve`, or landing before that a file that says `settled`
- assuming a domain instead of asking one line
- jumping to implementation

Friction met while shaping is recorded per `../_shared/friction-capture.md`; recording never stops the shaping.

Violating the letter of the rules is violating the spirit of the rules.

`DISCUSSION.md` landed once with its final status; the discussion `settled` (after `Approve`) or
`paused` through the door; `fgos session finish` answered `FINISHED`.
