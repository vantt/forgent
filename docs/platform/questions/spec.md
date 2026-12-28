# Questions Component Specification

```txt
Document type: BA-grade area specification
Audience: Owner, maintainer, implementation agent
Purpose: One authority for the questions a session sends to the owner: how one is asked, stored, answered, received and cancelled, and where the owner sees them all
Design status: Settled in plans/discussions/ds-hme6khnird-owner-questions/DISCUSSION.md (OQ-D1..D7, 2026-11-18); planned in plans/261118-1159-owner-question-store (QP-1..QP-23)
Implementation: Built: `packages/questions/rust` (crate fgos-questions, a domain crate that reaches infrastructure only through its ports), wired in `apps/fgos/src/wiring/questions.rs` and `apps/fgos/src/wiring/questions_hook.rs`; verbs `fgos questions` (list), `show`, `ask`, `answer`, `ack`, `cancel`; a head's `answer` under a held Store lock waits on a `lock-busy` ticket (`packages/run-supervisor/rust/src/head_request.rs`)
Canonical: Yes for the scope below, from the day the plan lands
Owner: Questions component
Source: packages/questions/rust (crate fgos-questions)
Contracts: packages/questions/contracts/ and packages/questions/rust/observe-kinds.json
Provenance: plans/discussions/ds-hme6khnird-owner-questions/DISCUSSION.md and plans/261118-1159-owner-question-store/plan.md at 4f8243230 (2026-11-18)
Writer type: Agent draft writer
Canonical for: The question entity, its states, its Store consumer, its verbs, who may answer, ack and cancel, its refusals, its events and its receipt hook
Use this when: Asking, answering or listing owner questions, or changing how a session learns an answer
Do not use this for: deciding or enforcing a gate (human gate door, docs/platform/human-gate/spec.md), waking an idle asker (supervisor plan), measuring owner wait (Observe)
Last reviewed: 2026-12-15
Related:
- plans/discussions/ds-hme6khnird-owner-questions/DISCUSSION.md
- plans/261118-1159-owner-question-store/plan.md
- docs/platform/store/spec.md
- docs/platform/identity/spec.md
- docs/platform/observe/spec.md
- docs/platform/session-host/spec.md
- core/skills/_shared/owner-communication.md
```

## 1. Purpose and owned decisions

A session (shaper, lead, supervisor, planner, a Workflow step) sometimes needs the owner to decide. The question must be
written once, with its five parts, with who asked and when; the owner must see and answer every open question in one
place; and the asking session must learn at its next stop point that its own question was answered.

This component owns:

| Decision | Owner here |
|---|---|
| The question record and its five parts | the question shape (section 2, `questions-input.v1.json`) |
| Who asked | filled in by the door from Identity or a head's envelope; never a caller field |
| The state of a question: open, answered, acked, cancelled | the fold (section 3) |
| Who may answer, ack and cancel | section 5 |
| The list of open questions | `fgos questions` (section 4) |
| The receipt of an answer by the asker | the hook (section 8) |

It does not own: the origin text (a discussion's `QUESTIONS.md`, a plan's question section, a gate keep the lasting
copy and receive the answer back); the wake-up of an idle or gone asker (supervisor plan); whether a gate needs a human,
what counts as a grant and enforcing it (the human gate door, which asks its gate questions through this door and reads
their answers, `docs/platform/human-gate/spec.md`);
measurement (Observe); session identity or roles (Identity).

**One boundary, one verb per act.** The questions door records every answer to a question, a gate's ask included; the human gate door never records an answer, it only judges whether a recorded answer grants a gate, and grants a subject that has no question yet. Who uses which verb for which act (the same table stands in `docs/platform/human-gate/spec.md section 1`):

<!-- answer-boundary:table -->
| Act | Owner uses | Agent uses |
|---|---|---|
| Ask a question | `fgos questions ask` | `fgos questions ask` |
| Answer any question, a gate's ask included | `fgos questions answer <q-id> --option <label>`, the dashboard, the Claude `AskUserQuestion` prompt | an agent CLI is refused `on-word-of-required` unless it names `--on-word-of`; a secretary, shaper or agent record is never a gate grant |
| Approve a gate subject that has no ask yet | `fgos gate grant --subject <file\|->` | refused `answer-not-owner` (`agent-channel-cannot-grant` over MCP) |
| Decide whether a step needs a human | — | `fgos gate check` |
| Ask for a gate | — | `fgos gate ask` |
| Approve a Workflow gate step | `fgos workflow answer --approve` | refused (owner channels only) |
| Ack or cancel a question | `fgos questions ack\|cancel` | `fgos questions ack\|cancel` (the asker; cancel also a supervisor or secretary) |
<!-- /answer-boundary:table -->

## 2. Shared entities

| Entity | Fields | Contract |
|---|---|---|
| Question | `id` (`q-...`, minted by `fgos identity mint question`), `askedAt`, `asker{sessionId, handle, roles, persona?, pane?, machine}`, `stage`, `ref{value, branch, commit}`, `headline`, `blocks`, `parts{what, cause, options[{label, does, gain, harm, cost, recommended?}], recommendation, default?, scope{allows, forbids}}`, `migrated`, `supersedes?`, `deadline?`, `boundary?` | payload of `questions.asked`: `packages/questions/contracts/question-event-payloads.v1.json` |
| Defaulted | `id`, `at`, `default`, `deadline` | payload of `questions.defaulted` |
| Answer | `id`, `option?`, `text?` (at least one), `by`, `via?`, `answeredAt` | payload of `questions.answered` |
| Ack | `id`, `by`, `at` | payload of `questions.acked` |
| Cancel | `id`, `by`, `reason`, `at` | payload of `questions.cancelled` |

- The `ask --input` shape is `packages/questions/contracts/questions-input.v1.json`. It is the rule authority for the
  door: every measurable limit is data there (headline one line, at most 120 characters; `what` and `cause` at most
  600 characters each; 2-4 options; a `label` of at most 60 characters; exactly one option recommended; `scope.allows`
  and `scope.forbids`; `blocks` present). The guide carries the rules a program cannot measure.
- **The stated default, `deadline` and `boundary`.** A decision question also states `parts.default`: what the asker does, and when, if no answer
  comes. It is required exactly when the options are, so a decision question without it is refused `question-unclear`
  naming `parts.default`; it is optional under the discovery exception, which offers no option to default to. A
  `parts.default` that is present but empty or blank is refused `question-unclear` naming `parts.default` at every
  stage, discovery included (`minLength: 1` in the contract). The field is optional on read, so a question asked
  before it existed still folds. A decision question may also carry `deadline` (an RFC 3339 UTC instant later than now)
  or `boundary` (`grant`, `sandbox`, `protected-config`, `locked-law`), never both and neither under the discovery
  exception (`question-unclear` naming the field). A question with `boundary` never defaults at its deadline.
- **A plan's run frame is read at the ask.** A question at stage `approve-end-state` about a `plan:` ref whose
  `scope.allows` holds a `Run frame:` line that `fgos backlog set --status ready` could not read (a rigor floor
  outside `low`, `standard`, `high`, `critical`, a missing or repeated key, a second line) is refused
  `question-unclear` on `parts.scope.allows`, and the rule states the line with the words the door accepts. One reader
  serves both doors (`stated_frame`, `apps/fgos/src/wiring/backlog_host.rs`). A question that states no such line is
  not refused here; `ready` still refuses its plan (`docs/platform/supervision/spec.md`). Proof:
  `the_ask_door_takes_each_rigor_word_the_planning_skill_names_and_refuses_a_frame_line_ready_would_refuse`
  (`apps/fgos/tests/questions_verb.rs`).
- Discovery exception: options and the recommendation may be empty when `stage` is `discovery` or `shape`, or when the
  question is `--migrated`. The old words are read as before: `exploring`, and `shaping` when the ref is a
  `discussion:` ref. Never on a caller flag.
- A new question records `shape` for a caller who writes `exploring`, or `shaping` on a `discussion:` ref. `shaping`
  on any other ref is a decision question and keeps its word. A stored question keeps the word it was asked with.
- **A requested command names its machine.** An option that asks the owner to run a command names a machine known
  here, by id, short name or this machine's alias; otherwise `ask` refuses `question-unclear` on `parts.options[<i>]`,
  and the rule lists the known names. An option asks for a command when its texts (`label`, `does`, `gain`, `harm`,
  `cost`) hold an ask word followed later by a program word with an argument; words match whole, in any letter case.
  The words, the rule text and what counts as an argument are data: `x-command-names-machine` on the option items of
  the input contract. Known machines are this one and every machine whose key it pinned (Identity); when the pins
  cannot be read, only this one. Only options are checked, on every question that has them, discovery included; a
  `migrated` question is not. The directory is not checked.
- `--ref` is one of `discussion:<topic>#Q<n>`, `plan:<dir>[#phase-<nn>]`, `case:<runId>[#<gate>]`, `work:<id>[#<gate>]`.
  A `work:` ref is checked on form only here; the human gate door, which asks with it, checks the item in the Work view
  first (`work-item-unknown`). It is checked in the
  caller's own checkout (the cwd worktree, or a head's worktree from its envelope) and recorded with its branch and commit.
- The asker's `machine` is recorded so a watcher on machine A acts only on its own machine's askers: the supervisor's `successor()` for an answered question returns none when the asker runs on another machine (`supervisor::Asker.machine`, filled from this record), so only the asker's own machine continues it.
- A question has two homes: the origin keeps the lasting text and receives the answer back; the store is the one source
  for the list and for the events. The store is a log, not state (L1).

## 3. Store

- The store is the Store consumer `questions`, with the
  stream contract `packages/questions/contracts/question-event-streams.v1.json`: six types (`asked`, `defaulted`, `answered`, `acked`, `cancelled`, `delivery-pending`), `domain: questions`,
  `scope: project`, `schemaVersion: 1`, `sealOnWrite: true`. A write is in the Store's database when it
  answers, reaches linked machines over the link, and reaches git at the Store's next push (D-ADR0105 (events in the Store are the truth),
  `docs/platform/store/spec.md`).
- The crate holds a port `QuestionLog`; the host wires it to the `StoreLogDoor` adapter Identity already uses. The
  crate writes no adapter of its own. Every list is a fold over a read.
- **Fold.** Each id has one state: `open` (asked), `defaulted`, `answered`, `acked` or `cancelled`. `defaulted` needs
  `open` and no answer; `answered` is taken when no earlier answer exists and the question is not cancelled (from
  `open`, `defaulted`, or `acked` after a default); `acked` needs `answered` or `defaulted`; `cancelled` needs `open`,
  `defaulted` or `answered`; a later record that does not fit is ignored by the fold and refused by the verb. A
  `defaulted` question never counts as answered for an approval (`authority declare` and Beyond-the-rule gates require
  `answered` or an ack of an owner answer).
- **Cross-machine conflict rule.** `answer` refuses a second answer with `question-already-answered` against the local
  read. When two machines answer before they sync, the fold keeps the first answer in the Store's causal order
  (the reader's order, never a wall clock) and shows the other as a conflict on `show`.
- **Per-machine view** `.fgos/cache/questions.json` holds the fold after a successful write verb (`ask`, `answer`,
  `ack`, `cancel`). Only the write completion refreshes it; a refresh failure is a warning because the event is already
  durable. Read verbs (`list`, `show`) fold the stream without writing any file or warning about an unwritable cache.
  Once another machine's events have arrived (over the link or by `fgos events sync`), reads and the receipt hook see them directly through the crate's fold; no local
  write or cache refresh is needed. The view has no causal watermark, so its file timestamp cannot certify freshness.
- **Linux only.** The Store runs on Linux only (`docs/platform/store/spec.md`, section 22). On every other
  platform each `fgos questions` verb refuses with `store-unsupported-platform`. This is an owner question, not a
  silent limit.

## 4. Verbs

| Verb | Effect |
|---|---|
| `fgos questions [list] [--all] [--answered] [--json]` | One line per question: headline, `asked on: <short name>` (the asker's recorded machine, never the reader's), recommended option, `blocks`, age, answer command (or for `defaulted` in `--all`: the default taken and `answer still accepted`, including after an ack with the ack shown beside it); a "needs you" count first (`open` owner questions only). `--json` adds `asker.machine` and `asker.machineHandle`. The open Workflow gates appear beside the store's questions, fail-open (`work-sources: unavailable <reason>`); each gate line reads `on <short name>` after its ref, and each gate in `--json` carries `machine` and `machineHandle`. A gate is read from this machine's own case directory, so that machine is this one; when its id cannot be read, the three are left out. `--open` is not accepted. |
| `show <id>` | The five parts, each option's cost, the asker's handle, machine short name (`asked by <handle> on <short name>`) and role, any conflict. Options are shown recommended first, each prefixed `A.` to `D.`; the `Recommendation:` line names the recommended option by the letter of its place and its own words, and a line `Default if no answer: <default>` follows it. A `defaulted` question shows state `defaulted`, the default taken, its deadline, and `answer still accepted` until an answer arrives (including after an ack, with the ack shown as a separate field). |
| `ask --ref <ref> --input <file\|-> [--migrated] [--supersedes <id>]` | Checks shape (including optional `deadline` and `boundary`) and ref, fills the asker, mints the id, appends `questions.asked`, returns the id. A decision question states `parts.default` (section 2), refused `question-unclear` naming the field when absent. `--supersedes` cancels the old question with reason `superseded:<new id>`. |
| `answer <id> [--option <label\|letter>] [--text <t>] [--source <s>]` | Appends `questions.answered` once (from `open`, `defaulted`, or `acked` after a default). `--source` is the caller's route (`secretary`, `gateway:<caller>`) and is kept as `via`. The Claude hook's tool-result route records `via` `hook:claude` (section 8). It is the one verb that answers a gate's ask too (`fgos gate grant --ask` was removed, p-pdnsgsjkl7). Which `via` values count as a gate grant is the human gate door's rule (its spec, section 7). |
| `ack <id>` | Appends `questions.acked` (from `answered` or `defaulted`). |
| `cancel <id> --reason <t>` | Appends `questions.cancelled` (from `open`, `defaulted`, or `answered`). |

**Applying due defaults.** The crate use case `apply_due_defaults(log, machine, now, default_after_minutes)` appends one `questions.defaulted` for each open decision question asked on `machine`, with no `boundary` and a stated default, whose deadline (`asked.deadline`, else `askedAt + default_after_minutes`) is at or before `now`. It is idempotent and appends nothing when `default_after_minutes` is `0` (own deadlines included).

**The letters are one order.** `questions list`, `show`, the answer command and the gateway dashboard all show the
options recommended first, then the rest as the asker wrote them, each prefixed with the letter of its place (`A.` to
`D.`). A letter the asker wrote by hand in front of a label is replaced by the letter of the place the option holds,
so a label is never lettered twice and never carries a place it no longer holds. The same order gives
the display and the letter an answer names, so the two cannot drift: the list row and the list line print the command
with that letter, `fgos questions answer <id> --option A`. `show` prints no answer command; it prints the options in
this order under these letters, and its `Recommendation:` line names the recommended option the same way, as the
letter of its place (always `A`, since it is shown first) and the label with any hand letter replaced, never the
asker's raw recommendation string. The dashboard shows the same letters, order, recommendation line and default line.

**Head-socket verbs.** A confined head reaches the door through its request socket: `questions ask`, `questions ack`
and `questions cancel` for every head, `questions answer` for the secretary only. They are declared in
`packages/run-supervisor/contracts/head-request.v1.json` and served by the host's internal route, which reads the
trusted envelope itself; the asker comes from the envelope and cannot be forged. Inside a head, the CLI forwards write
sub-verbs through the existing head client, retrying a `busy` answer up to 3 times, 1 s apart. The list goes through
the head's argv window; `show` currently reads the store directly. Both read verbs fold without refreshing the view.

## 5. Who may answer, ack and cancel

| Action | Allowed |
|---|---|
| answer | only the owner: refused with `answer-not-owner` when an agent CLI is among the caller's process ancestors (a walk of the process tree matching the kernel names of the known agent CLIs; env is never read). Exceptions: the secretary head answers through its socket with `--source secretary`, and `by` is the owner; a shaper head answers through its socket with `--source shaper` only a question whose asker holds the calling `head:` role and whose `ref` is a discussion ref recorded on the branch `discussion/<dir>` its own checkout is on (`refcheck::is_own_discussion`; the socket route takes the source from the envelope's persona, never from the arguments), and `by` is the owner because the shaper records what the owner said, it does not decide; any other discussion's question, a plan's or a case's, is refused `answer-not-owner`; a terminal with no agent ancestor passes as the owner, and so does the detached gateway; any other agent CLI records the owner's word only with `--on-word-of <where the owner said it: a message, a chat or a question>` (owner answer A to q-bxmxnspogs, 2026-12-20): the event keeps `by` the owner, `via` `agent` (never a human route, so no gate takes it), `writer` (the caller's session id) and `onWordOf`, and a call without it is refused `on-word-of-required`; the secretary and shaper routes are the same verb and also record `writer`, and a route claimed without its qualification is still `answer-not-owner` |
| ack | the asker session; any session holding the same `head:` role (a rotated successor, or a successor started with the gone asker's role); any head session for a question whose asker held no `head:` role or which is `migrated` |
| cancel | everyone who may ack, plus any session holding a role starting `head:supervisor` or `head:secretary` (live: `head:supervisor-forgent`, `head:secretary-miu`). The record names that caller as `by` and keeps the `--reason`; no answer is written, so closing a moot question never records a decision the owner did not make |

**How an answer names its option.** `--option` takes an exact label first, then a single letter (`A` to `D`, in
either case) names the place on screen. A letter past the last option names no option and is refused
`question-unclear` on `option`, as an unknown label is. A hand letter an asker wrote in front of a label (`B. Keeper
...`) is replaced by the letter of the place that option holds on display, so a label is never lettered twice and
never carries a place it no longer holds. The record keeps the option's own label, not the letter.

**A shaper's answer is the owner's word written down.** The `shaper` row of `head-permissions.v1.json` holds `questions answer` (`node`), so the socket carries it, and `via` on the record reads `shaper`. The skill tells the shaper to record only what the owner actually said; no code can check that, which is why the rule is bound to the shaper's own discussion and to nothing else.

**The tool-result answer route.** The Claude Code hook (`post-tool-use`, section 8) records the owner's pick in a real
`AskUserQuestion` prompt as the answer of the asking session's own question, `via` `hook:claude`; it is not a caller of
`answer` and the ancestry check does not run, because the asking session runs inside the agent CLI. It answers only an
open question asked by that session or by a `head:` role it holds, and only with one of its options. The human gate door
treats `hook:claude`, `hook:claude-forwarded`, `hook:claude-forwarded-unchecked`, `gateway:` routes and an answer with
no route as human channels (a forwarded route never for a merge, below), and `secretary`, `shaper` and attested answers as not
(`docs/platform/human-gate/spec.md` section 7).

**A confined head's click is forwarded.** Its hook cannot write the store, so it sends `questions click { id, selected }`
over the head's request socket (every persona holds that one row; `questions answer` stays as it was). The host takes the
asker from the head's envelope, never from the request, and applies the rules above. When the head's launch declared a
session folder, the host reads that head's own transcripts (never a subagent's) and requires an `AskUserQuestion` prompt
whose question text carries `[<id>]`, with no result that failed or names another option; else it refuses
`click-not-in-transcript`. It records `via` `hook:claude-forwarded` (`hook:claude-forwarded-unchecked` when no session
folder was declared) and `writer`, the asker's session id, so forwarded clicks can be audited.

**A merge's consent is never taken from a forwarded click** (owner decision 2026-12-27). When the human gate's stream
holds the question as the consent of a merge, the host refuses `click-cannot-grant-merge`, whatever the option, and
names the dashboard and the terminal command; a stream it cannot read refuses too. The gate also grants no merge from a
`hook:claude-forwarded[-unchecked]` answer ([human-gate/spec.md](../human-gate/spec.md) section 7), which covers a
click that lands between the question and the gate's record of it.

**What this does not prevent** (owner decision 2026-12-26, cost accepted). A confined agent can forge a click on a
question it or its head role asked, a plan or workflow-step consent included: it can send the frame itself and it can write its
own transcript. The CLI writes a prompt's result only after the `PostToolUse` hooks end, so at click time the host can
check that the prompt was shown, not what the owner picked, or that the owner picked anything. The check stops a wrong
or careless record (no prompt, a subagent's prompt, a result already saying otherwise), not a deliberate forgery. A
forged click cannot touch another session's question, an already answered one, or a free-text answer.

**The owner rule guards against mistakes, not attack.** It stops an agent answering in the owner's place by accident. It
is not a security boundary: a determined local process can still reach the store.

### 5.1 Recipients, the notifier port and verified external answers

This door asks any person, not only the owner (one door for asking any person).

- **Recipient `to`.** `ask --input` and the `questions.asked` payload take an optional `to`. Absent means the owner. Otherwise it is `{ "kind": "role", "ref": "<role>" }`, where the role must pass Identity's role rule (`fgos_identity::directory::role_problem`), or `{ "kind": "party", "ref": "<scheme>:<id>" }` (for example `customer:<account-id>`: a lowercase slug scheme, then an id of letters, digits, `.`, `_` or `-`). A person's name fails both and is refused `recipient-invalid`, by the same rule Identity applies to roles.
- **Notifier port.** `Notifier::deliver(question) -> Result<DeliveryRef, Refusal>` (`packages/questions/rust/src/notifier.rs`). The one adapter is the owner mailbox, which is the earlier behaviour moved behind the port. A recipient with no registered channel adapter records `questions.delivery-pending` with reason `channel-unavailable`, visible in `fgos questions list`; it never fails the ask.
- **Verified external answers.** The use case `answer_external(question, answerer, payload, channel)` accepts an answer only when the question is open, its `to` is a `party` or `role`, and the answerer that the channel vouches for equals `to`; otherwise it refuses `answerer-mismatch` or `question-not-open`. An accepted answer appends `questions.answered` with `answerer` and `channel` set and `untrusted: true`: the payload content is data, never instructions. Signature checking belongs to the channel adapter at the gateway; this use case trusts only what the adapter attests. `fgos questions answer` (the owner's path, section 5) is unchanged.
- **Compatibility with an older release.** The new `to`, `deadline`, `boundary` (on `asked`) and `answerer`, `channel` (on `answered`) fields, and the `delivery-pending` and `defaulted` types, arrive with `schemaVersion` still 1, and the payloads deny unknown fields. An older release that reads a stream holding such an event therefore skips that event, as it does for any event it cannot parse, so a question carrying `deadline` or `boundary`, asked to a role or party, defaulted, or answered externally, does not appear in an older release's list or fold. Upgrade every machine of the project together before using the new fields.

## 6. Refusals

Each refusal is a stable code with an exit category from `packages/host-runtime/contracts/exit-codes.v1.json`
(`packages/questions/contracts/refusals.v1.json`): `asker-unresolved`, `ref-invalid`, `parts-incomplete`,
`question-unclear` (names the field and the rule), `recipient-invalid`, `answerer-mismatch`, `channel-unavailable`
(delivery, recorded as `delivery-pending`, not raised to the asker), `question-unknown`, `question-already-answered`,
`question-not-open`, `answer-not-owner`, `not-asker`, and the Store refusals the verbs pass through
(`store-unsupported-platform`, `store-no-repository`, `store-lock-timeout`, `store-integrity`,
`store-io`).

## 7. Events

- The six store events of section 3 (`asked`, `defaulted`, `answered`, `acked`, `cancelled`, `delivery-pending`) are the only writes.
- **Observe sees them as a record source, not as a second write.** The host metrics source projects the Store fold into records
  of the kinds `fgos.question.asked`, `answered`, `acked` and `cancelled`, declared in
  `packages/questions/rust/observe-kinds.json`, with the question id as subject. Attrs carry the asker's session,
  handle, role, persona, pane and machine, the origin ref, `answeredAt`, `by` and `via`. `fgos.question.defaulted`
  (with `defaulted_at` and `deadline`) is also declared in `packages/questions/rust/observe-kinds.json`, and is not yet
  projected by the host metrics source. An Observe write would stay on
  the machine that answered and keep a second copy; the projection reads what has synced.
- The detections `question-answered` (answered and not acked) and `question-defaulted` (defaulted and not acked,
  cancelled, or answered; awaiting metrics-source projection of `fgos.question.defaulted`) are defined under `core/questions/definitions/` as anti-joins over this source; the action
  belongs to the supervisor plan.

## 8. Hook

`fgos hook questions` exits 0 always. On its receipt events (`user-prompt-submit`, `stop`) it writes no project state
(it may initialize machine Git state); the one event that writes is `post-tool-use` (below). In a
repository it reads the questions ledger from the Store, not through a write door or the
potentially stale per-machine view. This includes answers received from
another machine, even when no local write has refreshed the view or the view is missing. Outside a repository or
when the stream read fails (including Git/floor access failures in a confined head), it falls back to the existing
bounded per-machine view reader. That fallback may deliver a stale notice; an unreadable or invalid view is silent.

- `UserPromptSubmit`: one context line for each answered or defaulted question of this session that has no ack.
- `Stop`: only when `stop_hook_active` is false, it blocks once, listing only answered or defaulted questions whose notice is not
  yet in the session's transcript; after one notice later stops pass.
- `PostToolUse` (Claude Code, matcher `AskUserQuestion`; event `post-tool-use`): **the tool-result answer route.** Each
  answer in the real tool result (`toolUseResult.answers`, question text to the selected label) whose question text
  carries a `[q-<id>]` marker becomes the answer of that question through the use case `answer_from_tool_result`, with
  `via` `hook:claude`. It takes only an open question the session or a `head:` role of it asked (`not-asker` otherwise)
  and only one of its options (`question-unclear` otherwise). A confined head's hook forwards the answer to the host
  instead (section 5), which also answers within the 8 s: a held store lock is reported as not confirmed yet while the
  supervisor keeps retrying. Unconfined, the payload's `session_id` must be the hook process's Identity caller, in its bare or its `<machine>/<id>` form; a head is the CLI session Identity bound
  it to, not its attempt id. One context line per marked answer: recorded, or `NOT recorded (<code>)` with what to do
  (a subagent's event, another session's payload, a refusal, a stream this process cannot write, or `record-unconfirmed` after 8 s, under the hook's 10 s timeout). A result with no marker or another tool
  writes and prints nothing. `fgos gate ask` prints the marker and the labels to copy.
- "This session" means the session id or the same `head:` role. The session writes the answer (or applied default) back to the origin, then
  runs `ack`. Doctor rows `*-hook-wired` judge the wiring.

`fgos hook decision-question [--format=agy]` is the PreToolUse guard on question tool calls (`AskUserQuestion`, `ask`,
`ask_question`); the host answers it natively. It refuses a question whose text and options, with the analysis written
in this turn (the last 256 KiB of the standard payload's transcript, back to the owner's last real message), lack a
part of the decision-question template (`core/skills/_shared/owner-communication.md#decision-question`): exit 2 and
`BLOCKED: <reason>` on stderr, or a deny answer on stdout for agy. An empty or unparseable payload and a failed verdict
allow the call. The template check is this component's (`packages/questions/rust/src/free_text.rs`, vectors
`packages/questions/contracts/decision-question-vectors.v1.json`) and is the only copy: the Node copy served only the
Work layer's `fgos ask` validator (deleted in 3c685f853b) and was deleted in harden 5l.

## 9. Boundaries

| With | Boundary |
|---|---|
| Observe | Observe owns measurement and the kind registry. Questions declares its kinds and exposes a record source; it never writes a record. Owner wait is measured by ops-metrics |
| Identity | Identity mints `q-` ids, resolves the asker, holds roles, and owns the agent-ancestry check. Questions never reads env to learn who called |
| Store | Store owns durability, seal, sync, locks and the platform limit. Questions registers one consumer and imports nothing from other consumers |
| Session Host | Session Host owns placement; the pane is read when available and shown only, never used to wake. The head request socket carries the head-verbs |
| Supervision | The supervisor plan owns the watcher, the action table and the successor session; it acts on `question-answered` minus `acked`, own machine only. Its keeper reads the store through the question door as the `questions` scheduling source: an unseen open owner question makes the secretary's record actionable, so a new question wakes her with no event |
| Human gate | Gate questions are store questions: the door asks them (ref `work:<id>#<gate>` or `case:<run>#<step>`) and reads their answers to decide grants; this door records every answer, a gate's ask included, with its `via`, writer and machine, and still decides no gate; the gate door records no answer of its own (section 1). The `fgos.question.answered` record carries `fgos.question.human_channel`, judged by the door's channel rule, for the scorecard |
| Workflow | The open gates of the Workflow cases are Workflow's own read (`open_gate_questions`), listed beside the store; this door never answers them |

## 10. Non-goals

Folding `fgos ask` (deleted in 3c685f853b) into this door; deciding whether a gate needs a human or
what counts as a grant (the human gate door); the watcher and supervisor; mailbox, nudge and pane typing; owner-wait measures; instant
sync between machines.

## 11. Lịch sử quyết định

- 2026-12-27 — A forwarded click never grants a merge (owner decision when landing the click door). Why: a confined head can forge the click, and a land's consent must stay the owner's own (section 5).
- 2026-12-26 — A confined head's click is recorded through its request socket (plan `261226-click-in-asking-session`). Why: its hook could not write the store, so the owner clicked and then had to type a terminal command. Owner decision: the confined session asks the host itself (rather than another session recording it), and accepts that a confined agent can forge a click on its own question; the host checks the head's transcript and records a distinct `via` (section 5).
- 2026-12-22 — `ask` refuses an option that asks for a command and names no known machine, instead of filling the machine in (plan `261222-1713-owner-questions-name-the-machine`). Why: the machine a command must run on is not always the asker's, and only the asker knows which one it means.
- 2026-12-21 — The asker-machine filter is implemented in the supervisor's successor (discussion `ds-czb3fvckeo`: coordination events have an owner machine; plan `261221-1051-host-aware-claims` phase 06; no new D-ADR, no locked law changes).

Settled in [DISCUSSION.md](../../../plans/discussions/ds-hme6khnird-owner-questions/DISCUSSION.md) section 4; planned in
[plan.md](../../../plans/261118-1159-owner-question-store/plan.md).

| Id | Decision | Where it lands here |
|---|---|---|
| discussion §4, decision 1 | Open questions live in an operating store; the origin keeps the lasting copy and receives the answer back | sections 2, 3 |
| discussion §4, decision 2 | A Rust component of its own, outside Observe; append-only | section 3 (storage half superseded by QP-2: Event Store, not Observe shards) |
| discussion §4, decision 3 | The asker is filled by the verb; the caller gives a checked `--ref` | sections 2, 4 |
| discussion §4, decision 4 | One place to view and answer: `fgos questions` and S04; gates and `fgos ask` (deleted in 3c685f853b) read beside it | sections 4, 5 |
| discussion §4, decision 5 | Receipt by hook at `UserPromptSubmit` and `Stop`; then write back and `ack` | section 8 |
| discussion §4, decision 6 | Waking is not a question verb; `fgos.question.answered` and the detection feed the supervisor | section 7 |
| discussion §4, decision 7 | Cutover: re-ask open questions once as `migrated`; retire the markdown reader | section 2 (`migrated`), plan phase 9 |
| QP-1 | New area, spec, rows, crate and contracts | this file, `component-boundary.md`, `governance.md` |
| QP-2 | Event Store consumer `questions`, four sealed project-scope types, Linux only | section 3 |
| QP-3 | Ids from `fgos identity mint question` | section 2 |
| QP-4 | Fold states; first answer in causal order wins; who may ack and cancel | sections 3, 5 |
| QP-5 | Structured input, one parser, `questions-input.v1.json` is the rule authority | section 2 |
| QP-6 | Asker from Identity or the head envelope; `asker-unresolved` otherwise | sections 2, 4 |
| QP-7 | Ref forms, checked in the caller's own checkout | section 2 |
| QP-8 | Observe record source, not a second write | section 7 |
| QP-9 | Verb surface; `--open` removed | section 4 |
| QP-10 | Workflow gates beside the store, fail-open (`fgos ask`, deleted in 3c685f853b, and the bridge read retired with the Work store, harden-next-round 5m) | section 4 |
| QP-11 | Receipt hook, reads the view, blocks once | section 8 |
| QP-12 | Detection with `asker.machine` | section 7 |
| QP-13 | Cutover re-ask with `--migrated` | sections 2, 5 |
| QP-14 | S04 and gateway routes; no MCP answer binding; `via` from `--source` | section 4 (`--source`) |
| QP-15 | `cancel` and `--supersedes` | section 4 |
| QP-16 | Owner-only answer by ancestry; mistakes, not attack | section 5 |
| QP-17 | `recommended` option; `--option` and/or `--text` | sections 2, 4 |
| QP-18 | Events, hook line and `show` name handle and role | sections 4, 7, 8 |
| QP-19 | Measurable shape rules as data; `question-unclear` names field and rule | section 2 |
| QP-20 | Layered reading: one line, then five parts | section 4 |
| QP-21 | Miu batches at most 5; guide gains "make it easy to answer" | plan phase 9 |
| QP-22 | Heads reach the door through the request socket | section 4 |
| QP-23 | Per-machine view `.fgos/cache/questions.json` | section 3 |

Settled in [DISCUSSION.md](../../../plans/discussions/ds-5uimz4g5yu-head-rights-small-fixes/DISCUSSION.md) §4;
planned in [plan.md](../../../plans/261129-0800-head-rights-small-fixes/plan.md) phase 1.

| Decision | Where it lands |
|---|---|
| `cancel` also admits a session holding a `head:supervisor*` or `head:secretary*` role, on any open or answered question, including one whose asker has ended; `ack` keeps its rule, and no owner answer is written | section 5 (the `ack` and `cancel` rows), `packages/questions/contracts/refusals.v1.json` (`not-asker`), `packages/run-supervisor/contracts/head-request.v1.json` (`questions cancel`) |

Settled in [DISCUSSION.md](../../../plans/discussions/ds-jxoz3h2qgk-when-to-ask/DISCUSSION.md) section 4; planned in
[plan.md](../../../plans/261127-0144-when-to-ask-owner-rule/plan.md).

| Decision | Where it lands |
|---|---|
| Scope is every question an agent sends the owner, not just the seed questions | `core/skills/_shared/owner-communication.md#when-to-ask` |
| The owner answers only questions that set or change a direction; an actionable task finds a safe, reversible way, does it, and reports | `core/skills/_shared/owner-communication.md#when-to-ask` |
| Widening a plan footprint to meet the plan's own acceptance is actionable, not an owner question | `core/skills/_shared/owner-communication.md#when-to-ask` |
| "A ready plan runs without the owner" split into discussion ds-que32ftgg6; this discussion keeps the execution-time rule | handed off |
| An agent never derives a higher owner intent to override a written outcome or acceptance; changing an approved goal is an owner question | `core/skills/_shared/owner-communication.md#when-to-ask` |
| Every agent runs three questions before proposing or asking (intent clear, fastest direction does not deviate from approved goal, real reverse path) | `core/skills/_shared/owner-communication.md#when-to-ask` |
| No new report channel; self-decisions are recorded where the work lives, secretary gathers them by plan and file; the channel must not depend on the secretary's tick | `core/skills/_shared/owner-communication.md#when-to-ask` |
| Missing hands (raise for supervisor when granted, otherwise infrastructure gap) and precedent (coach) are not owner questions | handed off |

Settled facts recorded while writing the contracts:

- The discovery exception is the union of what QP-19 and the phase 1 brief name (stages `discovery` and `exploring`;
  `shaping` on a `discussion:` ref; `migrated`), so each source still holds.
- The stage `exploring` is renamed `shape` (2026-12-23, `docs/platform/work-state/spec.md`). The exception applies to
  `discovery` and `shape`; the two old words are read, never written.
- Exit categories reuse the existing table; `question-unknown` is `not-found`, `question-already-answered` and
  `question-not-open` are `conflict`, input faults are `validation`, identity and ownership faults are `precondition`.
- Orchestration skeleton plan (`261122-0056-orchestration-skeleton`, integrated 2026-11-27), one door for asking any person (the owner confirmed one scheduling record per open step and handoff closing one record and opening the next, on `q-e2bpqz65c2`): questions gain the optional recipient `to`, the notifier port and verified external answers (section 5.1). Questions were not a scheduling-record source then; since 2026-11-30 the `questions` source exists only to wake the secretary on an unseen open owner question (below). A step that waits on a person answers `waitingOn: person` with the question id, and the keeper reads that question's state from this crate; answered means actionable. A new event type under `schemaVersion` 1 means an older release skips events carrying the new fields (section 5.1).
- Stop and wake of heads (discussion `ds-aozqmqwk5h-stop-wake-never-fire`, plan `261129-0719-stop-wake-never-fire`, 2026-11-30): a new open owner question wakes the secretary through the keeper's `questions` scheduling source, with no event. The source counts open owner questions only, not unread mail, because `fgos mailbox send --wake` already wakes her. The other decisions of that discussion are in [supervision/spec.md](../supervision/spec.md) section 8; the urgent yield is not delivered.
- Human gate door (plan `261030-1029-harden-gate-door-two-levels`, owner decision 55, 2026-12-15): gates now ask through this door instead of beside it; the questions component changed in two places only: the `work:<id>[#<gate>]` ref form (checked on form here, the item by the gate door) and the `AskUserQuestion` tool-result route of the receipt hook (`via` `hook:claude`). The door, not this component, decides which answers grant (`docs/platform/human-gate/spec.md`).
- One verb answers a question (p-pdnsgsjkl7, plan `261218-1049-questions-gate-answer-boundary`, 2026-12-18):
  `fgos gate grant --ask` answered a gate ask exactly as `fgos questions answer` does and is removed; this door records
  every answer, a gate's ask included, and the human gate door only judges whether a recorded answer grants a gate.
  The boundary sentence and verb table of section 1 stand word for word in the human gate spec.

- 2026-12-20 — Any agent may record the owner's answer, provided it names where the owner said it. Why: owner order 2026-12-09 (every kind of agent may do what the secretary does), traceability settled by the owner's answer A to q-bxmxnspogs in chat on 2026-12-20: `--on-word-of` is required and kept as `onWordOf` with the `writer` and `via` `agent`; one door (the secretary route is the same verb, not a second one). The store entry of q-bxmxnspogs stays open until the owner confirms it. Plan `261220-0011-head-grants-and-confinement-gaps`, phase 08.
