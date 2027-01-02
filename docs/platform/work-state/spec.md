# Work State Specification

```txt
Document type: Spec
Audience: Human reviewer, architect, maintainer, implementation agent
Purpose: Own the observable behavior, state model, records, stages, verbs and rules of the work state area.
Design status: Accepted at atomic cutover; the work item record (section 1a) supersedes the frozen Work store for structured facts
Last reviewed: 2026-12-12
Related:
- Source coordinate (provenance only; not a reader destination): `docs/specs/work-state.md` at `8c4d3280eb8893acca785e27285fadecb12a4ba6`
- docs/platform/work-state/contracts/cli-io-contract.md
- docs/platform/work-state/architecture/implementation-pointers.md
- docs/platform/work-state/decisions/retired-decision-history.md
- docs/platform/work-state/history/multi-role-harness-distill-record.md
- docs/platform/work-state/README.md
- docs/platform/work-state/contracts/cli-io-contract.md
Implementation: The current model is the work item record of section 1a (`packages/work-item/`, the `fgos backlog` door). The sections after 1a describe the frozen Work store (D-ADR0082 §6, `docs/platform/runner/decisions/h-36d872fbb0e5.md`) and are carried source material: read them for history, not as the current portfolio model
Provenance: Retained work-state source text from `docs/specs/work-state.md` at `947dc310396071a4d530216d5c06d05993d63bf5`; existing Related references retained
Writer type: Original writer attribution not recorded; retained source provenance
Canonical for: The stated document scope; source implementation limits remain explicit
Use this when: Own the observable behavior, state model, records, stages, verbs and rules of the work state area
Do not use this for: Authority beyond the declared scope or implementation truth without the cited verification
Supersedes: The mapped source location; source provenance is retained
Superseded by: None recorded
```

## 1. Purpose And Scope

Bộ nhớ công việc tự quản của forgent: nơi duy nhất ghi nhận "đang có việc gì, việc nào ở trạng thái nào, quyết định nào đã chốt". Người dùng: người vận hành repo và agent làm việc trong repo — cả hai thao tác qua đúng một cửa lệnh `fgos`. Sự thật nằm ở **nhật ký sự kiện** append-only trong **Store** (changeset niêm phong lên `refs/fgos/events/<machine-id>`, chia sẻ giữa các máy bằng `fgos store sync`; `docs/platform/store/spec.md`), không còn là file tracked trong cây làm việc; **bản chiếu trạng thái** hiện hành chỉ là dẫn xuất (`.fgos/cache/state.json`), xóa đi dựng lại được nguyên vẹn.

Work-state holds the facts triage ranks work by; it does not decide when a session starts or what a piece of work does
next. The boundary of triage, orchestration and Workflow is stated once, in the
[workflow spec, section 5.0](../workflow/spec.md#50-ba-hệ-điều-phối).

## 1a. The Work Item Record

Component `work-item` (the former `work-state` row; `work-state` stays as an alias and keeps its decision kind). It owns the record of a backlog item, the one write door, the view and the queries. Prose stays markdown; structured facts live in the Store. This section is the current model; sections 2-16 describe the frozen Work store.

**Facts in the Store.** An item's structured facts (status, stage, `workType`, layer-c name, links `source`/`dependsOn`/`waitsFor`/`related`/`supersedes`/`discoveredFrom`/`parent`/`mergedInto`, goal rank, `reviewed`, `active`, `ceiling`, `notBefore`, `waitingOn`, priority keys) are events sealed on the machine's own ref `refs/fgos/events/<machine>`, written by the Rust crate `packages/work-item/rust`. No write commits to main. The event and refusal vocabularies are `packages/work-item/contracts/work-item-events.v1.json`, `work-item-event-streams.v1.json`, `work-item-vocabulary.v2.json` and `work-item-refusals.v1.json`. The authored text of a row (why, done-when, notes) is markdown held in the same events, and the row files on the trunk are printed from it; a row whose text is not copied into the record yet is still read from its file (`textSource`). Every plan, discussion and spec body stays a markdown file and stays the truth for its prose. A widen of a plan's footprint is a fact of the plan (supervision spec 4.2).

**The door.** One verb family, `fgos backlog`, with the contract `packages/work-item/contracts/backlog-door.v1.json` (arguments, answers, refusal codes):

| Verb | Does |
|---|---|
| `add` | Creates a row: one `created` event, one facts event when the input has a `value` block (`mission`, `tier`, `effort`, `risk`, each with its evidence); the `created` event carries the row's text and no file is made; adds wait for one another over the near-duplicate search and the record step, and the record lock is held for the record step alone; a fact `set` would refuse refuses the whole add and creates no row; no commit, and `plans/backlog.md` is untouched until the next print |
| `set` | Changes facts (status, `--reason`, `--lifts` (parking a phase takes only owner question ids, plan directories and backlog rows; free text is refused `lifts-not-checkable`), layer c, `--work-type`, `--ceiling`, `--intent` (the owner's intent, below), goal rank, `--reviewed`, `--active`/`--inactive`, `--not-before`, `--waiting-on`, and the value facts `--mission`, `--tier`, `--effort`, `--risk` with `--evidence` and `--fact-source`, and `--done-when-facet`), one event per fact; the stage is derived, never set; also addresses `plan:<dir>`, `plan:<dir>#phase-<id>` and `discussion:<ds-id>` for their status. A row's text is written by `--replace <section>` (`{"old","new"}` on stdin), `--append-note` or `--rewrite <section>`, one per call and never with another change, the text always on stdin; a sentence that is gone or occurs twice is refused `text-moved` or `text-ambiguous` with the current section shown. A backlog or todo row goes to `done` only under the condition `plan-closed`: a plan whose status is `done` cites it under `source` and does not list it under `keepOpen`. `set plan:<dir> --status done` closes the plan and those rows in one write, reading `source` and `keepOpen` from `plan.md` at origin's trunk tip (`trunk-unreadable` when a repository with a remote has no known tip); one row that cannot close refuses them all (`plan-rows-not-closable`, naming each row and the command that settles it), and the same command on a `done` plan closes the rows still open. The event's reason is `closed by plan:<dir>` when the caller gives none |
| `link` | Adds or, with `--remove`, drops relations; a cycle is refused |
| `show` | One item's facts, version and text (`--section` for one section, `--history` for its earlier texts, `notApplied` for a text change that lost to another write), or an artifact's facts and claim |
| `query` | `ready`, `order`, `what-if`, `stale-blocked`, `top-unblock`, `goal`, `goals`, answered from the view; `ready` and `order` answer in the one value order with each row's reasons, and `order --lens <criteria> [--area\|--component\|--domain\|--stage <v>]` orders by the caller's criteria over the same vectors and writes nothing; `deviations [--since <ts>]` lists the recorded takes that differed from the advice |
| `import` | `import <path>` takes the edits made in one row file: each edited field is classified against the view and the valid ones become events, and a changed section is written over the record's unless it holds a text the record has since changed. `import --text` (`--check` to rehearse) copies the text of every row file into the record once, never replacing text the record holds |
| `claim` | `plan:<dir>` or `discussion:<ds-id>` with `--holder <role>`: the cross-machine exclusion (see "Claim ref") |
| `print` | Prints the record to the row files and `plans/backlog.md` on the trunk and lands them (see "Print and import"); the scheduler runs it, and the supervisor and the secretary may. Takes no argument and answers `printed`, `nothing-to-print`, `skipped` or `text-not-copied`, with the files left alone and the rows warned |

Every write carries the caller's identity (from the host), the item's base version (`--base`, the key of the last accepted event) and an idempotency key (`--key`); a stale base, a replayed key or a failed check is refused with a reason code. There is no second door and no separate portfolio verb family. The goal-focus verbs and the goal tier are retired: a goal is an item of `workType: goal`, ordered by `--goal-rank`, with a `reviewed` date, at most N `active`.

**View and queries.** The view is derived from the events (rebuildable, never authority). It answers `ready` and `order` in the one value order (the owner lens: one P0 expedite, flow-blockers, the owner's goal order, then inside a goal and the goal-less tail mission, tier, Done-when facet and unblocks, waiting, effort then risk, age; no numeric score, nothing ranked is stored, a judged criterion under 80% coverage is off), each row with its reasons on one line, and stale-blocked, top-unblock, what-if and goal scope. Cycle, component, critical-path and layer questions stay with `fgos-graph`.

**What a read costs.** The Store keeps the folded `project:work-item` rows beside the events and updates them in the same commit as each write (Store spec §9, D-ADR0105 (events in the Store are the truth)), so `show` and `query` read rows and start no Git child. A read folds only when the rows are absent, damaged or older than the events. No claim port is opened except by `claim`.

**Print and import.** A write renders nothing and commits nothing: the record is the truth at once, on every machine that synced. The row files and `plans/backlog.md` on the trunk are a dated copy that `fgos backlog print` makes; the scheduler job `backlog-print` runs it (`backlog.print.intervalSec`, default 14400 seconds; `backlog.print.enabled`), nobody waits for it, and the supervisor and the secretary may also run it by hand. It takes no path and no text. It works in a private worktree on a branch `backlog-print/<machine>-<operation>` cut from origin's tip, writes every recorded row's file, moves closed rows to the archive, renders the index with the plans and discussions not ended, and lands that commit with the ordinary squash branch land, with its own check in place of the merge consent (land spec, section 5). It never moves the local trunk or the main checkout and never touches a `plan.md` or a `DISCUSSION.md`. The index carries a marker with the print's instant and the record positions it was made from: a clone whose record does not cover them skips, and content that differs in the marker alone prints nothing. A print never overwrites what it did not write. At the first print (no marker) nothing is printed while a file's text still waits for `import --text` (`text-not-copied`), and a file is written only when it says the record's text. After that a file is written only when its bytes are what the last print wrote; one changed by hand is left alone and listed in the index until the record holds everything changed in it (`fgos backlog import <path>` takes it in). A broken row is printed with a warning in its own file and stops no other. A run first discards the worktree and branch a dead run left. Doctor's `backlog-print` row reads the age of the last print, the files left alone and the rows not copied. Nothing imports a file by itself, and the prose of a plan or discussion is never imported. The guide for other agent systems is the work-item-door block of AGENTS.md plus the JSON schema in the contract; an agent with none of it still reads the printed files.

**Locks.** The record lock (`work-item-record`) covers the read, the checks and the append of one write and is never held while git, the network or a merge slot is waited on. The slow parts have their own mutexes: `work-item-print` for one print at a time, held from before it clears a dead run's leftovers to the removal of its worktree (ranked below the merge slot, since it is held across the print's land; a second print answers `skipped`), and `work-item-effect--<key>` for one claim-ref verb of a plan or discussion, or the near-duplicate search of `add`. A claim verb gives the record lock up around every ref or presence call; the caller's `--base` is checked before the ref moves, and the claim fact of a moved ref is recorded on the version then current. The door queues behind a held lock for 30 s; a `lock-busy` refusal then names `holder_verb`, `holder_pid` and `held_ms`. Each hold of the record and effect locks appends `{at, pid, verb, heldMs}` to `.fgos/locks/<lock>.lock.holds.jsonl` of the main checkout (rotated once at 1 MiB): `jq -s 'map(.heldMs)|max' .fgos/locks/work-item-record.lock.holds.jsonl*` is the longest record hold.

**Archive folder.** An item file stays in `plans/backlog/` while open, whatever its stage. Once its status is `done` or `wontfix`, the next print moves the file to `plans/backlog-archive/`. Path links that point at the old place are not rewritten.

**Claim ref.** `fgos backlog claim plan:<dir>|discussion:<ds-id> --holder <role>` pushes a claim commit to `refs/fgos/claims/<kind>/<id>` on origin through the Git Remote port, create-only for a first claim. Its message is one JSON document `{holder, host, handle, epoch, base, at, nonce, sig}`: `handle` is the taking session's Identity handle (resolved by the door, never given), `epoch` is the claim's generation (a first claim writes 1, `--advance` keeps it, a ref written before epochs reads as 0 and an unsigned one as legacy), and `sig` is the machine key's signature (`fgos_identity::signing`) over the canonical document, which must be by the `host` machine, or by the machine named in `from` for a handoff. A lost race reads the winner from the remote ref and refuses `held-other-machine:<host>` (same machine, other holder: `held-claimed:<role>`); one text builder (`held_other_machine_text`) serves every refusal. On success the door writes the claim fact (`lead` or `planner`, `host`, `epoch`) as an event; the ref holds exclusion and ownership, the facts live in the store. It is released when the artifact reaches `done` or `withdrawn`. Lead start, admission, the planner claim and the fast lane all read and write this one ref. **Handoff and takeover.** `claim --handoff --to <machine-id>` is the holder giving its claim to another machine one epoch higher (`item-pinned` when the item is pinned to another machine). `claim --take-over` takes the claim of a holder whose presence is stale past `supervisor.claimTakeoverAfterSec` (default 1800, measured on the observer's own clock) or retired, one epoch higher, with the taker racing on the ref's tip (the loser is told who won); it refuses `holder-fresh` for a fresh or never-seen holder and `item-pinned` for a pinned item. The watcher tick does it by itself for unpinned claims (identity spec section 5b). **Fencing.** `fgos land` of a branch serving a running plan and `claim --advance|--release` refuse `claim-lost` when origin names another machine, or a higher epoch than this machine recorded (land spec, section 4); a status fact carries the epoch its writer saw, and the fold holds one written under an older epoch by a machine that is not the claim's holder out of the view and lists it as `staleEpochEvents` in `backlog show`. **Pin and hint.** `set <row|plan:<dir>|discussion:<id>> --host <machine>|--no-host` records a pin (hard: only that machine is given it or claims it, nothing takes it over) and `--prefer-host <machine>|--no-prefer-host` a hint (soft: the allocator takes it while that machine has a room free, and it never refuses; supervision spec 1.5). `<machine>` is the short name or the machine id; the id is what is recorded. A name no known machine has is refused `host-unknown` (the refusal lists the `known` ones), one two machines share `host-ambiguous` (their `ids`), and nothing is written. The pin in force is the one of the address being worked at (the plan's or discussion's own), else the row's, so a pin on a row covers its discussion, plan and later phases; a plan neither claimed nor running is also pinned by a `host` written in its `plan.md` (supervision spec, Placement). **Placement answer.** A `set` that set or cleared a pin or preference, and a `show` of an item pinned, preferred or listed, carry `placement`: in words, the machine of the next phase and its room or silence, the items ahead there, why it is not starting, what still runs elsewhere and the undo command. **Holds.** A plain claim of work under an owner hold is refused `held-by-hold`; a person or the secretary passes and the answer's `hold` field says which hold (supervision spec 1.5). **Claims of a head.** A keeper discovery claims its row (`discussion:<row>`, holder `discover:<row>`) before any case or worker, a shaper claims its open or paused discussion (a paused one reopens), and a planner its settled discussion or row; a shaper's claim ends when the discussion settles or pauses, a planner's when every plan naming it left the planner's hands.

**Plan and discussion facts.** A plan's `status`, `lead`, `host` and phase progress, and a discussion's `status`, `planner` and `host`, are facts of their artifact in the same store, written directly by the door. Nothing prints them into `plan.md` or `DISCUSSION.md`: the author writes only the final status line in their last land, readers that decide take the state from the record, and the print's index shows the live state of every plan and discussion not ended.

**Owner approval before the end state.** A head the workflows bind to the owner (the runner of a workflow that puts out that end state and closes on the owner's approval, as the planner and the shaper are shipped; every head while a workflow file is in doubt, [workflow spec](../workflow/spec.md)) moves a plan to `ready` or a discussion to `settled` only with the owner's approval; without it `set` refuses `end-state-not-approved` and writes nothing. An approval question is an owner question at stage `approve-end-state` whose ref names the artifact (`plan:<dir>`, or `discussion:<id>#Q<n>` naming the discussion by its topic, directory or short id; the question door itself takes the topic or the directory). Only the newest one that is not cancelled counts. It approves when the owner answered it with the option labelled `Approve`, not through an agent's or a shaper's record of the owner's word; free text, another option or a default does not. It must be asked after the artifact last left an end state, so a reopened plan or discussion needs a new one. A head's call whose persona does not resolve is checked too. A phase address, a `paused` discussion and the writes of other callers are not checked. A landed file never moves a plan or a discussion in the record, whoever landed it: nothing reads a state from `plan.md` or `DISCUSSION.md` into it, so the move is always `fgos backlog set`.

**Approval of a discussion on its branch.** The head asks after it saved the text on its branch and before it lands. A question asked from a worktree carries the digest of the discussion's directory as the fixed line `Approved text: sha256:<hex>` of `parts.scope.allows` (the door writes it and refuses one the asker wrote; the status line and the `discussion:` marker are blanked before hashing). `settled` is then accepted only when the directory on the trunk is the approved one. The one difference ignored is the log line of the exact form `- YYYY-MM-DD, <q-id>, Approve`; a merge of the trunk that does not touch the directory changes nothing, and any other difference is refused with the changed file, to be asked again. A question with no digest is judged by the rules above alone.

**Three-layer status model (wording kept verbatim).**

1. **Lớp a, category gốc.** Nền tảng sở hữu, đóng. Đã có.
2. **Lớp b, bộ status chuẩn của domain.** Tech có một bộ, marketing có một bộ khác, mỗi bộ ánh xạ lên lớp a. Hiện chỉ tồn tại dưới dạng 11 status chung cộng một ánh xạ.
3. **Lớp c, status chi tiết theo loại việc (workflow).** Mỗi status ánh xạ lên lớp b. Chưa có.

Board người ngoài ngành đọc lớp a. Board người trong domain đọc lớp b. Người làm đúng loại việc đó đọc lớp c.

Layer a is coarse and for the machine: what the machine does with the item now. With stage and step it is the whole machine state, and it is one set for every domain. Layers b and c are for people; the chain is c, then b, then layer a, then category, each step pointing only to the one above. A domain with no layer b uses the layer-a names; a `workType` with no layer c uses layer b. Each stores the layer-a status, category, wait reason, stage, step, the layer-c id (a stable id, never a label, validated at write only) and the accompanying facts (waiting on whom, `notBefore`, outcome). Layer-b and display names are read from c at view time. Adding a layer-a status needs evidence that the machine must act differently (pull, stop or wake differently); the owner keeps that door.

Layer-a statuses (the category is fixed at layer a and is a snapshot, never used to decide):

| Status | The machine | Category |
|---|---|---|
| `backlog` | does not pull: not committed | backlog |
| `todo` | may pull, waits for an agent | todo |
| `doing` | an agent is working; derived from the claim, never written | in-progress |
| `awaiting-human` | waits on a person's answer | in-progress |
| `awaiting-approval` | work done, waits on an approver or a gate | review |
| `blocked` | a system fault, starts a repair | in-progress |
| `paused` | a person stopped it on purpose, no date; resumes only on a person's word | in-progress |
| `wontfix` | dropped | canceled |
| `delivered` | result delivered; the optional Retrospective and Cleanup stages still run when the workflow declares them | completed |
| `done` | finished | completed |

`retrospective` and `cleanup` are no longer statuses: after delivery the status stays `delivered` through both stages. The workflow declares its after-delivery recipe (both, one or none, each with an optional delay written as `notBefore`); `done` follows the last declared stage, or delivery itself when none is declared.

**Root stage list.** A closed list stored per item: Init, Discover, Exploring (after Discover, only when it ends incomplete; skippable), Plan, Execute (ends at `awaiting-approval`; merge stays human), Retrospective, Cleanup. Clarify happens at intake before the item exists and is not stored. Each workflow maps its stages onto this list; a workflow that declares none sits wholly in Execute. Hierarchy: Stage > Step > Unit (one run). A wait between two stages belongs to the next stage, queued. `phase` stays only for a plan's own breakdown.

**Transition table.** One shared table; no domain edits it. `doing` is never written, so every old "from doing" edge is an edge from `todo` that only the claim holder may take.

| From | To | Condition |
|---|---|---|
| `backlog` | `todo`, `wontfix` | |
| `todo` | `awaiting-human`, `awaiting-approval`, `blocked`, `paused`, `wontfix` | |
| `todo` | `delivered` | only the claim holder (shown as `doing`) |
| `awaiting-human` | `todo`, `paused`, `wontfix` | |
| `awaiting-approval` | `delivered` | |
| `awaiting-approval` | `todo`, `blocked` | a reason is required (returned) |
| `awaiting-approval` | `paused` | |
| `blocked` | `todo`, `awaiting-approval`, `paused`, `wontfix` | |
| `paused` | `todo`, `wontfix` | only on a person's word |
| `delivered` | `done` | after the last declared stage, or at delivery when none is declared |
| `done`, `wontfix` | none | terminal; reopening creates a new linked item |

Releasing a claim is not a status change: the item stays `todo` and stops showing `doing`. Leaving `paused` always goes to `todo`; the engine reads the stored stage and step to resume. Compared with the frozen Work table, `paused` and `backlog` to `wontfix` are added, and `retrospective`, `cleanup` and the `blocked` to `delivered` edge are removed. `done` stays terminal (RUL50 (done is terminal) kept).

**Goals and ceiling.** A goal is an item of `workType: goal` with a measurable Done-when. The owner's commitment is a `ceiling` on the item: the last stage it may finish (inclusive), checked before entering the next stage; person and system stops win over any ceiling.

**The owner's intent.** An item may carry what the owner wants done with it: `fgos backlog set <row> --intent <word>`, where the word and the stage it reaches are the `intents` of `work-item-vocabulary.v2.json` (`discuss` reaches `shape`, `investigate` reaches `discover`, `plan` reaches `plan`); an empty value clears it. Only a person, or the secretary passing on the owner's word (the same test that lets a caller open a `P0` row), may write it: every other caller is refused `intent-owner-only` with nothing written, and the permission table also refuses `--intent` to every head but the secretary. The intent is kept as `{word, by: owner}` in the optional `intent` field of the `work-item.facts-set` event, so a release older than the field ignores it; when it was said and who wrote it down are the event's own. The same call then raises the item's `ceiling` to the word's stage when the ceiling is lower or absent, and never lowers it; the intent is written first, so a call that stops between the two is completed by running it again. `plan` on a row whose text has no `Done when` is refused `intent-needs-done-when`, an unlisted word `intent-unknown`, and a plan or discussion address `intent-item-only`. The row file shows it as a store-owned `intent:` line and `backlog show` answers it; `backlog import` refuses a file that adds, changes or drops the line.

**Root stages.** The closed, ordered list is `init`, `discover`, `shape`, `plan`, `execute`, `retrospective`, `cleanup` (`packages/work-item/contracts/work-item-vocabulary.v2.json`). `shape` was named `exploring`; the contract's `renamedStages` map holds that old word and one function of the vocabulary reads it, so a recorded stage, ceiling or workflow stage under `exploring` is ordered and compared as `shape`, and a stored record keeps validating. A new write stores `shape`, whether the caller wrote `shape` or `exploring` (`backlog set --ceiling`, `backlog import` of an edited row, the derived stage). Step names are not renamed by this.

A row names the goal it serves with `fgos backlog set <row> --goal <goal-id>` (an empty value clears it); the id must be an item of `workType: goal`, otherwise the door refuses `not-a-goal`. `fgos backlog query goal <goal-id>` lists the rows that name the goal and what they depend on, and the pull order already places a row under its goal and checks its `ceiling`. **Value facts.** An item may carry four judged facts the value order reads: `mission` (`project`, `workflow`, `self`), `tier` (`ship-faster`, `release-humans`, `dod`, `polish`, the order of `product-priority-order`), `effort` (`S`, `M`, `L`) and `risk` (`low`, `medium`, `high`); a row that serves a goal may also carry a free-label Done-when facet. `fgos backlog set <row> --mission|--tier|--effort|--risk <v> --evidence <text> [--fact-source decide]` writes each fact with its evidence and source (`set` unless the caller names `decide`), and a later `set` replaces the earlier fact of its field. The door refuses an unknown value (`value-fact-unknown`, naming field and value), a fact with no evidence (`value-fact-evidence-required`), a fact on a goal item (`value-fact-on-goal`) and `--done-when-facet <label>` on a row that serves no goal (`facet-needs-goal`); an empty facet clears it. The facts ride the facts event as an optional `value` record, so every event already in the store still folds; `backlog show` prints them; `backlog add` takes them in an optional `value` block, each fact with its evidence and source `set`. **Who writes them.** The stage that knows a fact writes it, by the one shared fragment `core/skills/_shared/value-facts.md`, which holds the vocabularies, the mapping and the write rules. Intake (`fgos-clarifying`) writes `mission` and `tier` through `backlog add`. Discover judges `effort` and `risk` on a clear verdict, and the session that dispatched it writes them with `backlog set` (a session that runs discover and can write the store writes its own); an unclear verdict writes none. Exploring refreshes them. `--fact-source decide` is only for the one-time backfill of mission and tier on old rows; the one-time backfill of 2026-12-23 wrote mission and tier on the old rows where the model was sure, and left the rest unknown. The decision model (`docs/platform/choice/spec.md`) is only a prior for mission and tier at intake, and is not asked for effort or risk. A later `set` replaces an earlier fact, whatever its source. A goal may name one strategic theme with `fgos backlog set <goal-id> --strategic-theme <id>` (an empty value clears it): an optional fact, accepted only on a goal and only for an id on the project's strategic theme list, otherwise `not-a-goal` or `strategic-theme-unknown`. The theme never enters pull order. `fgos backlog query goals` shows each goal's `strategicTheme` and adds two groups: `withoutStrategicTheme` (goals that name none) and `strategicThemesWithoutGoal` (active themes no active goal names). The list and its format belong to `docs/platform/project-direction/spec.md`; the door reads the file `fgos convention path --kind strategic-themes` names, and a missing or malformed file refuses only a write that names a theme.

**The frozen store.** Work's Node store and status machine (store.mjs and status-fsm.mjs under src/state/; the 11 statuses and the verbs of sections 2-16) were deleted, not ported, by harden 5m (plan 261124-1026-harden-next-round), with the `rebuild` verb, the Work view `.fgos/cache/state.json`, its history checkpoint and the `state` hot mutex record. Nothing writes those files any more; a copy an older release left stays on disk untouched. Sections 2-16 record what that store did.

## 2. Entry Points And Triggers

- `fgos init` → khởi tạo kho work-state rỗng tại thư mục làm việc hiện hành (mã máy và thư mục khóa mà Store cần để mở + bản chiếu rỗng; chưa có sự kiện nào, và không có file nhật ký nào được tạo); đồng thời quét READ-ONLY project tìm marker của harness agent khác đã có mặt (thư mục dấu ấn `.claude/`, `.codex/`, `.cursor/`; khối của tool khác trong `AGENTS.md` do quét outside-text lo, không phải bước này), ghi kết quả phát hiện ra output + vào manifest `.fgos/coexistence.json`; lỗi phát hiện không bao giờ chặn `init` (fail-safe), re-init lặp lại ghi manifest nhất quán (idempotent) — doctrine đầy đủ: `docs/platform/coexistence/spec.md`
- `fgos submit "<mô tả tự do>" [--async|--unattended] [--deps <id1,id2,...>]` (retired before 468c61e7a6) → **cửa vào công khai duy nhất** cho việc mới: khai một work item từ một câu mô tả văn xuôi duy nhất — id, title, kind, risk, size đều TỰ SUY (không cần người submit tự đặt); toàn văn mô tả gốc được giữ nguyên trên trường `description` (Data Dictionary #17, per discovery-context STR30) — nguồn ngữ cảnh đầy đủ cho context-discovery đọc lại sau, không bị cắt gọn như `title`; `verify` nhận placeholder cố định chờ bổ sung sau; `--deps` (tùy chọn, mirror hệt `add`'s `deps` sẵn có) ghi trực tiếp danh sách id phụ thuộc, đi qua ĐÚNG cửa ghi/kiểm chu trình mà mọi verb khác dùng — vắng cờ này thì `deps` rỗng, byte-identical hành vi trước đây (per str83-fgos-slash-commands / 757e5dd7); kết quả in ra bọc trong một phong bì máy-đọc chuẩn (xem "Phong bì output" dưới)
- `fgos move` (retired before 468c61e7a6) → chuyển trạng thái một item, kèm `--expect` (kỳ vọng, chống ghi đè mù); cạnh từ-chối-đề-xuất bắt buộc `--reason`
- `fgos decision --text "..."` (retired before 468c61e7a6) → ghi một quyết định vào nhật ký
- `fgos ask <id> --text "..."` (retired before 468c61e7a6) → đưa một item vào chờ người (`awaiting-human`), kèm **câu hỏi** người phải quyết; item rời tập việc-sẵn-sàng cho tới khi được trả lời; nếu item có `parent`, `ask` còn chụp thêm một ảnh `{id, title, status}` của gốc lúc này làm mốc so sánh sau (per str61-chat-context-continuity — xem RUL45 (awaitingContext — neo gốc cho cổng chờ-người, dẫn xuất đọc-thời-điểm))
- `fgos answer <id> --text "..." [--approve]` (retired before 468c61e7a6) → **trả lời** câu hỏi của một item đang chờ; ghi câu trả lời vào nhật ký rồi đưa item rời `awaiting-human` về `todo`, thành việc actionable trở lại. `--approve` không còn ghi cờ `approved` nào: nó grant từng câu hỏi gate đang chờ của item qua human gate door (`docs/platform/human-gate/spec.md`), nên chỉ owner trên kênh người làm được (agent bị từ chối `answer-not-owner`)
- `fgos list` (retired before 468c61e7a6) → đọc danh sách item từ bản chiếu hiện hành; item đang `awaiting-human` hiện kèm câu hỏi của nó (không cần lệnh đọc riêng); item `awaiting-human` có `parent` còn kèm thêm `awaitingContext` — gốc hiện tại để neo ngữ cảnh, cộng phần đổi-từ-lúc-hỏi nếu có (per str61-chat-context-continuity — xem RUL45 (awaitingContext — neo gốc cho cổng chờ-người, dẫn xuất đọc-thời-điểm)), khóa này vắng mặt hoàn toàn khi không có item nào thuộc diện đó
- `fgos ready` (retired before 468c61e7a6) → đọc frontier: mọi item `todo` có toàn bộ deps đã ngã-ngũ, đang ở stage `executing`, VÀ không còn hậu duệ nào (qua `parent`) dang dở, thứ tự đúng thứ tự khai — thao tác ĐỌC thuần; item `awaiting-human`, còn ở stage `discovery`/`exploring`/`planning`, hoặc còn con dang dở KHÔNG BAO GIỜ xuất hiện trong tập này. "Ngã-ngũ" ở đây tính từ `delivered` trở đi (`delivered`/`retrospective`/`cleanup`/`done`), cộng item bị hủy — nghĩa là code đã vào cây chính là đủ mở dep, không phải chờ hết cả phần đuôi tổng-hợp/thu-hồi (xem RUL12 (frontier dẫn xuất))
- `fgos discover <id> [--verdict clear|unclear]` (retired before 468c61e7a6) → chạy context-discovery cho một item đang ở stage `discovery` hoặc `exploring`, mang theo verdict của chính người gọi — đọc gì trước "Giai đoạn Soi-rõ (stage discovery) và Đào-sâu (stage exploring)" dưới; item ở stage lập-kế-hoạch dùng `plan`, không dùng verb này
- `fgos plan <id> [--verdict pass-through|decompose|need-human] [--children <json>]` (retired before 468c61e7a6) → chạy phán chia-việc cho một item đang ở stage `planning` (hoặc bí danh di sản `decompose`) — verb RIÊNG, tách bạch khỏi `discover`, xem "Giai đoạn Lập-kế-hoạch" dưới
- Verb dựng lại bản chiếu Work → ĐÃ GỠ ở harden 5m cùng store Work (mục 1a): không còn consumer nào giữ bản chiếu để dựng lại.
- `fgos repair` (53523a917) → ĐÃ GỠ cùng cutover Store: verb này chỉ vá dòng cuối bị cắt của file nhật ký tracked, mà Store tự kiểm tra và khôi phục log mở của nó ở lượt kích hoạt kế tiếp (spec Store §9), nên không còn dòng cuối dở dang để vá và không còn verb nào ghi đè nhật ký bằng tay. Lịch sử hỏng thật (hash, tính liên tục, chuỗi ref) dừng đọc bằng `corrupt-log` (mã thoát 5), không tự sửa
- `fgos metrics outcomes [id]` → đọc bản chiếu, in cặp dự đoán/thực tế (outcome) đã gộp cho một item, hoặc cho mọi item đang có dữ liệu nếu không truyền id — thao tác ĐỌC thuần
- `fgos rollup <id>` (retired before 468c61e7a6) → đọc bản chiếu, in một item gốc (title/status) kèm đếm con theo status (`k/n done`) và liệt kê từng con trực tiếp (qua `parent`, dựng từ STR16 decompose) cùng status của nó; item không con in `0/0 done` + ghi rõ "không có con"; id không tồn tại báo lỗi `validation` — thao tác ĐỌC thuần, không sự kiện mới
- `fgos triage` (retired before 468c61e7a6) → đọc bản chiếu, xếp hạng mọi item CHƯA `done` theo số item khác (cũng chưa `done`) đang phụ thuộc vào nó qua đồ thị hợp nhất `deps` + `parent` (`blocks`; một parent được tính cả từ con còn mở, không chỉ `deps`), giảm dần rồi id tăng dần (tie-break); mỗi dòng còn kèm `blockedBy` — chiều ngược lại, danh sách id mà CHÍNH dòng này còn đang chờ (unmet `deps`, cộng con còn mở nếu dòng là parent); backlog-triage impact ranking (STR21), tách bạch khỏi phân loại rủi ro/lane lúc intake (STR14 `classify.mjs`) — thao tác ĐỌC thuần, không sự kiện mới
- `fgos take [--id <id>] [--role human|session]` (retired before 468c61e7a6) → **cửa pull giao–nhận việc** (bên ngoài vòng runner): một tác nhân ngoài (người mặc định, hoặc một phiên đang sống) cầm đúng một item từ ĐÚNG tập frontier runner dispatch-được — xem "Cửa pull giao–nhận việc" dưới
- `fgos return <id> [--timeout <ms>]` (retired before 468c61e7a6) → trả kết quả cho một item đã `take` — verb tự đo tiến độ thật (tree sạch + HEAD tiến + verify thật), KHÔNG tin lời người gọi — xem "Cửa pull giao–nhận việc" dưới
- `fgos pick [id]` (retired before 468c61e7a6) → **cửa pull giao–nhận việc CỘNG dựng workspace**, một lệnh kết hợp `take` + tạo/tái dùng worktree cho item claim được: không truyền `id` thì cầm đầu frontier (giống `take`), truyền `id` thì cầm đúng item đó (kể cả đường tái claim `blocked→doing` mang nhánh sống, giống `take`) — role LUÔN `session`, không có cờ `--role` (khác `take`); sau khi claim thành công, dựng (hoặc tái dùng) một worktree + nhánh `fgw/<id>` qua CHÍNH `createWorktree` mà vòng tự hành dùng (xem spec Runner Data Dictionary #2) — xem "Cầm việc + dựng workspace (pick)" dưới
- `fgos retrospective` (retired before 468c61e7a6) → quét cơ học MỌI item đang `delivered` và chuyển từng cái sang `retrospective` — không nhận id, không phán xét, chạy lại nhiều lần vẫn ra cùng kết quả; đây là cửa vào của chặng tổng hợp sau-thi-công
- (đã gỡ 2026-12-15, không còn caller) retired `compound <id>` → GẮN NHÃN tài liệu lên bản ghi capture của một item đang ở status `retrospective` — item ở status khác bị từ chối rõ lý do, không sự kiện nào ghi thêm. Verb này KHÔNG còn chuyển stage: stage `compound-learn` mà nó từng mở lối vào đã rút, nên nó chỉ ghi outcome. Cờ tùy chọn `--doc-type <quadrant>` ghi nhãn Diataxis, cờ tùy chọn `--doc-path <path>` ghi con trỏ nguồn↔tài liệu (linkage) lên cùng outcome — xem RUL51 (verb compound — nay là cửa gắn nhãn, không còn là cửa chuyển stage)/RUL52 (nhãn Diataxis docType — trường capture cộng-thêm, trực giao và tùy chọn)/RUL53 (con trỏ tài liệu docPath — trường linkage cộng-thêm trên outcome)
- `fgos cleanup <id>` (retired before 468c61e7a6) → đóng chặng cuối: đòi item đang ở status `cleanup`, chạy phép kiểm thu-hồi (TTL theo item đã trôi qua: leaf dùng `cleanup.leafTtlDays` mặc định 0 ngày, item khác dùng `cleanup.ttlDays` mặc định 7 ngày; và merge của item vẫn còn giải được) rồi mới cho `cleanup → done`; TTL chưa trôi qua thì item giữ `cleanup` với kết quả noop; chỉ phép kiểm thất bại mới đưa item sang `cleanup → blocked` nêu rõ lý do. Là harness thuần — KHÔNG skill nào nạp cho chặng này
- `fgos docs-index` → sinh chỉ mục đọc-theo-tag máy-đọc-được của tài liệu người-dùng-cuối (manifest `docs/enduser-docs-index.json`) — verb ĐỌC-THUẦN (quyền `read`): không ghi sự kiện, không đổi trạng thái item, không sửa tài liệu nào; enumerate các quadrant Diataxis trên đĩa và truy ngược mỗi tài liệu về capture đã sinh nó — chi tiết hành vi + hình dạng manifest ở area `enduser-docs-index` (per bước-3 compound-learn-enduser-docs)
- `fgos review <id>` (retired before 468c61e7a6) / `fgos approve <id> [--timeout <ms>]` / `fgos reject <id> --reason "..."` → cổng duyệt PR nội bộ, MỘT cổng cho mọi đề xuất `awaiting-approval` bất kể nguồn (runner hay pull-door) — bề mặt CLI này sống ở đây (cửa lệnh `fgos` một cửa), nhưng cơ chế merge/verify đầy đủ được đặc tả ở spec Runner "Cổng duyệt PR nội bộ"
- Bản ghi dự đoán/thực tế (outcome) không có verb ghi riêng qua cửa lệnh: nó được ghi từ bên trong vòng tự hành (xem spec Runner) — nửa dự đoán lúc nhận việc, nửa thực tế lúc việc tới trạng thái cuối (thành công lẫn thất bại); cửa pull `take`/`return` ghi hai nửa này trực tiếp, cùng khuôn

## 3. Work Item Data Dictionary

| # | Element | Meaning | Values | Required | Default |
|---|-------|---------|--------|----------|---------|
| 1 | id | Định danh bền của work item, dạng kebab-case chữ thường, mở đầu bằng chữ cái; không trùng. KHÔNG mang nội dung title (title lưu ở field riêng #2) — item gốc mới nhận id `tsk-<10 base32>` từ cửa mint Identity (50 bit ngẫu nhiên, không suy từ title); id gốc cũ giữ nguyên; item con (sinh qua chia-việc) mang id `<id-của-gốc>-<n>` (n = thứ tự trong lứa con, đệ quy nếu con lại bị chia tiếp) | ví dụ `tsk-e5i0f2` (gốc), `tsk-e5i0f2-1` (con thứ 1) | yes | — |
| 2 | title | Tên việc người đọc hiểu; nhận mọi ký tự unicode | free text | yes | — |
| 3 | kind | Loại việc (trả lời "việc này thuộc loại gì" — câu 2 của sáu câu) | free text | yes | — |
| 4 | status | Trạng thái vòng đời; schema từ chối giá trị ngoài **mười** trạng thái này (phạm trù `validation`) kể cả qua tầng thư viện. Chuỗi chính chạy `todo → doing → awaiting-approval → delivered → retrospective → cleanup → done`, cộng ba nhánh rẽ `blocked`/`awaiting-human`/`wontfix`. Bốn chặng ĐUÔI (`delivered`/`retrospective`/`cleanup`/`done`) là chuỗi dùng chung mọi domain đi y hệt nhau, không domain nào được đặt nhãn lại. **Phân biệt durable status vs effective status:** Trạng thái bền (**durable status**) là view gộp từ nhật ký sự kiện `work.move`. Trạng thái hiệu lực (**effective status**) là trạng thái bền được phủ bởi bản ghi runtime claim đang hoạt động (`.fgos/runtime/claims/<id>.json`), theo công thức `effectiveStatus(item) = activeClaim(item.id) ? 'doing' : durableStatus(item)`. Mọi claim mới KHÔNG BAO GIỜ ghi bền giá trị `doing` vào nhật ký sự kiện (*new claims do not durably write into doing*); `doing` đóng vai trò trạng thái hiệu lực khi claim đang hoạt động, và vẫn giữ giá trị FSM hợp lệ cho dữ liệu di sản hoặc đường phục hồi fallback | `todo` — chưa bắt đầu · `doing` — đang làm · `blocked` — kẹt vì lỗi/runner-park, hai chiều với todo/doing; nhận thêm một cạnh vào từ `awaiting-approval` (per pr-lifecycle / 1359ab5e) khi cổng duyệt gãy — merge conflict hoặc verify đỏ sau merge — mang `reason` bắt buộc, cùng khuôn enforce với `awaiting-approval→todo`; xem spec Runner "Cổng duyệt PR nội bộ"; và một cạnh RA thẳng tới `awaiting-approval` (per fan-out-parallel) khi một lần đồng bộ-lại (catch-up) sạch — cạnh này KHÔNG mang `reason` (mirror khuôn cơ học của `blocked→todo`/`blocked→doing`, khác khuôn bắt-buộc-lý-do của `awaiting-approval→todo`/`awaiting-approval→blocked`) và KHÔNG BAO GIỜ đi qua `doing`; xem spec Runner "Đồng bộ lại một việc đỗ (catch-up)" · `awaiting-human` — đậu chờ người quyết, mang một câu hỏi; runner/frontier KHÔNG BAO GIỜ pick; rời khi người trả lời (một lối vào từ `todo` hoặc `doing`, một lối ra về `todo`); đậu vô thời hạn, không timeout · `awaiting-approval` — goal-check đạt, đề xuất nằm trên nhánh chờ duyệt · `delivered` — code ĐÃ được nhận vào cây chính; đây chính là nghĩa hẹp mà `done` từng mang không chính thức cho phép kiểm "dep đã mở chưa" (RUL12 (frontier dẫn xuất)), nay tách ra thành một chặng riêng có tên · `retrospective` — chặng tổng hợp/học sau-thi-công theo lô, chỗ ở mới của bước Compound-learning sau khi nó thôi làm một stage (xem "Mô hình domain" dưới) · `cleanup` — chặng thu-hồi worktree có hạn TTL; một item đỗ ở đây chỉ đi tiếp khi TTL đã trôi qua và phép kiểm thu-hồi đạt, nếu không thì rẽ `cleanup→blocked` · `done` — TERMINAL, nay chỉ còn ĐÚNG MỘT lối vào `cleanup→done`, không bao giờ ra; hai lối vào cũ `doing→done`/`awaiting-approval→done` KHÔNG còn tồn tại — chúng đã được thay bằng `doing→delivered`/`awaiting-approval→delivered`, và phần đuôi nói trên chạy tiếp từ đó · `wontfix` — TERMINAL thứ hai (per fsm-wontfix-terminal-status), cho item bị đóng CHỦ Ý mà không xây (superseded/duplicate/quyết định hành chính), khác `done` (đã hoàn thành thật); ba lối vào — `blocked→wontfix`/`todo→wontfix`/`doing→wontfix` (mirror hai lối vào của `awaiting-human` cộng thêm `blocked`) — không lối ra; KHÔNG bắt buộc `reason` cơ học (cùng khuôn `todo→blocked`/`doing→blocked`), lý do đóng ghi ở decision log của item; `hasOpenDescendant` (`frontier.mjs`) coi `wontfix` là đã-giải-quyết ngang `done` — một con `wontfix` vĩnh viễn không neo gốc ngoài frontier mãi (khác lỗ hổng cũ của `blocked`) | yes | `todo` |
| 5 | deps | Các id item phải xong trước; mọi id phải tồn tại, cấm tự trỏ; "epic" chỉ là một item thường được deps trỏ vào. **Bất biến phi-chu-trình (per work-graph-intelligence S1):** đồ thị `deps` không bao giờ được phép khép vòng — cửa ghi duy nhất (qua verb `add` và `edit`) chặn MỘI lần ghi (thêm mới hoặc sửa `deps`) mà kết quả sẽ tạo một chu trình (A→B→A hoặc dài hơn), ngay sau bước kiểm tồn tại và TRƯỚC khi sự kiện được ghi; lần ghi bị chặn trả lỗi phạm trù `validation` (mã thoát 4). Chu trình được đo qua đúng một đường kiểm tra dùng chung, không có đường thứ hai. Vì id của một item mới phải trỏ tới các id đã tồn tại, một chu trình nhiều-nút chỉ có thể phát sinh khi SỬA `deps` của item đang có; lần ghi thêm mới chỉ có thể tự-trỏ (đã bị chặn từ trước ở bước kiểm hình dạng). Trước bất biến này, một lần sửa `deps` có thể tạo chu trình A↔B mà lọt qua âm thầm (phép kiểm deps khi đó chỉ xét sự tồn tại của id) — lỗ hổng đó nay đã đóng. **Mở rộng (per work-graph-intelligence S2a / record ADR0012 (đồ thị typed-edge derive trên work item — deps→blocks, parent→parent-child, bảo đảm acyclic hợp nhất)):** bất biến phi-chu-trình nay phủ ĐỒ THỊ CẠNH-ĐỊNH-KIỂU HỢP NHẤT (`blocks` từ `deps` + `parent-child` từ `parent`), không chỉ riêng `deps` — xem quy tắc RUL44 (đồ thị cạnh-định-kiểu hợp nhất — bất biến phi-chu-trình toàn đồ thị) và Data Dictionary #13 | danh sách id | yes (rỗng được) | `[]` |
| 6 | risk | Mức rủi ro của việc (câu 4) | free text | yes | — |
| 7 | refs | Đọc gì trước / chạm contract nào (câu 1 + 3) | danh sách tham chiếu | yes (rỗng được) | — |
| 8 | verify | Proof gì thì xong (câu 5) | free text | yes | — |
| 9 | learn | Link bài học để lại (câu 6 — chỗ cắm vòng học sau này) | text | no | — |
| 10 | size | Độ lớn, công sức của việc ('light' · 'standard' · 'heavy') để ước lượng và chia việc, không bao giờ dẫn tới model (Phase 3 tách từ tier cũ; event cũ có tier được map thành size lúc đọc ở một chỗ duy nhất) | `light` · `standard` · `heavy` | no | `standard` |
| 10b | rigor | Độ nghiêm của việc (cùng thang với step và unit), chỉ quyết số checker và độ độc lập giữa các ghế, không quyết tier ([Seat Binding](../seat-binding/spec.md) mục 5.2); discovery phán từ bằng chứng thật | `low` · `standard` · `high` · `critical` | no | vắng mặt (dispatch dùng mặc định `standard`, trừ `risk: heavy` dùng `high`) |
| 11 | mode | Chế độ submit đã dùng khi item được tạo qua `submit` — quy ước NGƯỜI-GỌI-NÀO-NÊN-CHẠY-DISCOVERY-TRƯỚC (agent đang sống hay runner tự hành), KHÔNG phải điều kiện mà code rẽ nhánh (xem RUL17 (mode là quy ước gọi, không phải điều kiện code)) | `sync` (mặc định — người submit tương tác ngay) · `async` (người submit rời đi ngay) | no | `sync` (khi tạo qua `submit`; vắng mặt trên item tạo qua `add`) |
| 12 | workflowStep | Bước của item trong Workflow của domain nó (`domains/<domain>/workflows/*.yaml`) — chiều VĨ MÔ của vòng đời, song song với `status` (chiều vi mô, không đổi). Quyết định loại tác vụ/persona nào xử lý item ở thời điểm hiện tại; `status` vẫn áp dụng như cũ BÊN TRONG mỗi bước. Danh sách bước hợp lệ, cạnh chuyển bước hợp lệ (`transitions`), skill và operation của mỗi bước nằm trong định nghĩa Workflow — KHÔNG có bản chép nào ở dispatch hay ở Work. Với domain `coding` (Workflow `coding/feature`): `discovery` — chưa qua kiểm chất lượng thông tin, context-discovery còn phải chạy · `exploring` — context-discovery thấy chưa đủ rõ, cần một vòng đào sâu cùng người để khóa quyết định sản phẩm · `planning` — đã qua kiểm, đang chờ/qua phán chia-việc trước khi vào executing · `executing` — sẵn sàng cho vòng thi công. `decompose` KHÔNG còn là giá trị hợp lệ: nó là tên cũ của `planning`, được Workflow khai là bí danh (`aliases`) và replay đọc lại thành `planning` ở MỘT chỗ duy nhất (xem "Đường đọc dữ liệu cũ" dưới). `clarify` và `compound-learn` cũng không còn — cái trước dời về bước Init trước khi item tồn tại, cái sau dời sang chiều `status` (`retrospective`) | no | bước thỏa pha `execute` của Workflow (`executing` với coding) khi vắng mặt (item tạo qua `add` không kèm `--step`... xem [Add Verb](#add-verb)); `discovery` — bước đầu của Workflow — khi tạo qua `submit` |
| 13 | parent | Lineage: id của item GỐC mà item này là hậu duệ; chỉ sinh ra qua phán chia-việc, không phải trường người tự điền qua `add`/`submit`. **Mô hình cạnh-định-kiểu (per work-graph-intelligence S2a / record ADR0012 (đồ thị typed-edge derive trên work item — deps→blocks, parent→parent-child, bảo đảm acyclic hợp nhất), supersede ADR0002 (mô hình việc phẳng — một loại work item, một FSM, epic là item thường)):** `parent` là cạnh `parent-child` trong MỘT đồ thị cạnh-định-kiểu hợp nhất cùng `deps` (cạnh `blocks`) — hai quan hệ vẫn TÁCH BẠCH về lưu trữ và về điều-phối (con của một lần chia-việc KHÔNG BAO GIỜ được ghi vào `deps` của gốc — RUL24 (lineage parent tách bạch với deps về lưu trữ và điều-phối) giữ nguyên), nhưng là MỘT đồ thị cho phép kiểm phi-chu-trình: `parent` nay tham gia bất biến acyclic ở cửa ghi (xem RUL44 (đồ thị cạnh-định-kiểu hợp nhất — bất biến phi-chu-trình toàn đồ thị)). Trước S2a, một chu trình `parent-child` (A cha B, B cha A) lọt qua âm thầm vì id của `parent` không được kiểm tồn tại — nay bị cửa ghi từ chối | id của một work item đã tồn tại, hoặc vắng mặt | no | vắng mặt (item gốc, hoặc mọi item tạo trước tính năng chia-việc) |
| 14 | claimRole | Ai đang cầm claim hiện tại của item — lưu trên bản ghi runtime claim (`.fgos/runtime/claims/<id>.json`), hoặc cộng-thêm (fold) từ `role` trên sự kiện di sản; phân biệt claim của cửa pull (`human`/`session`) với claim của runner (`runner`/`system`). Runtime claim phủ trạng thái hiệu lực `doing` lên item trong lúc hoạt động (xem "Cửa pull giao–nhận việc" dưới) | `runner` · `human` · `session` · `system` — vai thứ tư (per str46-io-contract): cạnh do máy sinh ra như hệ quả của một verb, không do ai quyết định (dùng trên cạnh park nội bộ, xem RUL29 (cạnh awaiting-approval→blocked — gate duyệt gãy)/spec Runner RUL29 (cạnh awaiting-approval→blocked — gate duyệt gãy)) | no | vắng mặt (nhật ký di sản không mang `role` trên cạnh claim) |
| 15 | headAtTake | Vị trí commit (HEAD) của host repo tại đúng thời điểm cửa pull `take` cầm item — cộng-thêm trên CÙNG sự kiện `work.move` đưa item vào `doing`; CHỈ `take` ghi trường này, claim của runner không bao giờ mang nó | mã commit (string), hoặc vắng mặt | no | vắng mặt (claim của runner, hoặc item chưa từng qua cửa pull) |
| 16 | headAtReturn | Vị trí commit (HEAD) của host repo tại đúng thời điểm `return` đo verify XANH — cộng-thêm trên CÙNG sự kiện `work.move` đưa item `doing→awaiting-approval`; đối xứng `headAtTake` nhưng ghi ở đầu RA thay vì đầu VÀO (per pr-lifecycle / 1359ab5e); nguồn diff trung thực cho cổng duyệt tính dải `headAtTake→headAtReturn` của một đề xuất pull-door (xem spec Runner "Cổng duyệt PR nội bộ") | mã commit (string), hoặc vắng mặt | no | vắng mặt (đề xuất của runner không qua `return`, hoặc mọi đề xuất tạo trước pr-lifecycle) |
| 17 | description | Toàn văn mô tả gốc người submit gõ — nguồn ngữ cảnh đầy đủ để context-discovery đọc lại (xem "Giai đoạn Soi-rõ" dưới), không bị cắt gọn/phân loại như `title` (per discovery-context STR30 / cfae0120) | free text (không rỗng khi có mặt) | no | vắng mặt (item tạo qua `add`, hoặc mọi item tạo trước tính năng này) |
| 18 | reason | Lý do từ-chối/đỗ MỚI NHẤT của item — fold từ trường `reason` trên sự kiện `work.move` gần nhất mang nó (reject `awaiting-approval→todo`, hoặc gate-gãy `awaiting-approval→blocked`), KHÔNG phải trường người tự điền. GHI ĐÈ mỗi lần fold (latest-wins) — khác khuôn "cộng thêm không đè" của outcome/friction/settlement/discovery, vì đây là ngữ cảnh SỐNG cho lần dispatch kế tiếp (worker prompt, xem spec Runner RUL23 (hợp đồng con — verify thật, không placeholder)), không phải một chuỗi lịch sử cần giữ mọi lần. Khi item đạt trạng thái kết thúc (`done` hoặc `wontfix`), trường `reason`/`parkReason` tồn dư từ đợt đỗ cũ có thể được xóa khỏi view phát lại qua verb `fgos resolve-park-reason <id> --note "..."` (retired before 468c61e7a6) (bỏ khóa `reason`/`parkReason` trên view và ghi nhận note vào `view.parkResolutions[id]`) | free text | no | vắng mặt (item chưa từng bị đỗ/từ chối, hoặc đã được xóa qua resolve-park-reason) |
| 19 | branchHeadAtTake | Vị trí commit (HEAD) của CHÍNH NHÁNH đề xuất (`fgw/<id>`) tại đúng thời điểm `take` cầm một item `blocked` mang nhánh sống — cộng-thêm trên CÙNG sự kiện `work.move` đưa item `blocked→doing`; KHÔNG BAO GIỜ cùng mặt với `headAtTake` trên một item (RUL34 (branchHeadAtTake/branchHeadAtReturn — cặp marker nguồn-nhánh)) | mã commit (string), hoặc vắng mặt | no | vắng mặt (claim main-based, hoặc claim của runner) |
| 20 | branchHeadAtReturn | Vị trí commit (HEAD) của CHÍNH NHÁNH tại đúng thời điểm `return` đo verify XANH trên một item nguồn-nhánh — cộng-thêm trên CÙNG sự kiện `work.move` đưa item `doing→awaiting-approval`; KHÔNG BAO GIỜ cùng mặt với `headAtReturn` trên một item (RUL34 (branchHeadAtTake/branchHeadAtReturn — cặp marker nguồn-nhánh)) | mã commit (string), hoặc vắng mặt | no | vắng mặt (return main-based, hoặc đề xuất của runner) |
| 21 | domain | Domain nào chi phối Workflow (bộ bước + chuyển-bước) và bảng vòng đời Work (status labels, parkReason, classification, role graph) của item — chiều thứ BA, song song `workflowStep` (vĩ mô, "loại tác vụ nào") và `status` (vi mô, "đang ở đâu"). `domains/<domain>/registry.yaml` khai phần vòng đời Work; các bước, `phase` (`clarify`/`discover`/`plan`/`execute` — vai trò của bước, để pool và verb chọn đúng bước), skill, operation và `transitions` nằm ở Workflow của domain; domain KHÔNG BAO GIỜ chi phối bảng chuyển-status (`fsm.mjs`) (per base-workflow-model / 2ae492d8) | `coding` (bước `discovery`/`exploring`/`planning`/`executing`) · `synthetic` — fixture minh họa/dùng-một-lần, đúng MỘT bước, chỉ thỏa pha `execute` · `triage` — fixture ba bước mang tên riêng không trùng coding, thỏa pha clarify/plan/execute · `fixture-marketing` — fixture khai bộ nhãn status và skill tổng-hợp của riêng nó (xem "Mô hình domain" dưới) | no | `coding` khi vắng mặt (mặc định lazy, cùng khuôn mặc định lazy của `workflowStep`); `add`/`submit` đều nhận `--domain <tên>` tùy chọn (xem [Add Verb](#add-verb)/[Submit Verb](#submit-verb) dưới) |
| 22 | discoveredFrom | Dòng dõi PHÁT-HIỆN: id của item mà trong lúc thi công nó, việc này lộ ra — cạnh `discovered-from` của mô hình cạnh-định-kiểu (xem #13/RUL44 (đồ thị cạnh-định-kiểu hợp nhất — bất biến phi-chu-trình toàn đồ thị)), khác `parent` (dòng dõi CHIA-VIỆC): `discoveredFrom` không sinh từ một phán chia-việc, mà từ việc thi công item nguồn phát hiện thêm việc mới. KHÔNG BAO GIỜ chặn — loại trừ khỏi phép kiểm phi-chu-trình theo đúng thiết kế (chỉ `blocks`/`parent-child` tham gia acyclic, xem RUL44 (đồ thị cạnh-định-kiểu hợp nhất — bất biến phi-chu-trình toàn đồ thị)); tồn tại của id nguồn KHÔNG được kiểm (cùng khuôn `parent` — một id treo vẫn được chấp nhận, degrade an toàn). Hai nguồn sinh: (a) người tự khai tường minh lúc `add`/`submit` một item mới; (b) tự động — khi trợ lý thi công một item báo có việc mới lộ ra, runner (bên duy nhất được ghi) tự tạo item đó và đóng dấu trường này trỏ về item đang thi công (xem spec Runner "Báo việc-phát-hiện từ trợ lý") | id của một work item đã tồn tại, hoặc vắng mặt (tồn tại không được kiểm) | no | vắng mặt (item không có dòng dõi phát-hiện, hoặc mọi item tạo trước tính năng này) |
| 23 | docsRef | Con trỏ CEREMONY-STATE tới artifact quyết định của tính năng đã tạo ra item này — đường dẫn tương đối trỏ vào `docs/history/<feature>/` (nơi CONTEXT.md/plan.md của tính năng đó thực sự sống). Item chỉ mang CON TRỎ; nội dung quyết định ở nguyên trong file markdown git-hoá đó — không có sự kiện/contract mới (`work.add`/`work.edit` payload đã đủ chỗ, C2 không đổi) (per p50-workflow-induct / 28e6184b). Cùng khuôn optional-additive với `description`/`parent` ở trên: kiểm hình dạng (chuỗi không rỗng) khi có mặt, KHÔNG kiểm tồn tại trên đĩa lúc ghi — một `docsRef` trỏ tới đường dẫn chưa tồn tại hoặc đã dời đi vẫn được chấp nhận, degrade an toàn cùng khuôn `parent`/`discoveredFrom` | đường dẫn tương đối dạng chuỗi (không rỗng khi có mặt), ví dụ `docs/history/<tên-thư-mục>/` | no | vắng mặt (item tạo qua `add` không kèm field, hoặc mọi item tạo trước tính năng này) |
| 24 | acceptance | Danh sách clause điều-kiện-hoàn-thành (CoS) TÙY CHỌN của item, mỗi clause `{text, evidence}` — mirror discipline per-clause CoS mà bee tự áp cho backlog PBI của chính nó, port sang tầng work-item fgOS (per str73-done-flip-cos-check). `text` bắt buộc chuỗi không rỗng khi một clause tồn tại trong mảng; `evidence` tùy chọn — chuỗi không rỗng khi có mặt, hoặc vắng mặt/`null` khi clause đó chưa có bằng chứng. Khi TOÀN BỘ trường vắng mặt hoặc `null`, item hoàn toàn không bị chạm bởi gate RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done) dưới — KHÔNG BAO GIỜ tự mặc định về mảng rỗng, cùng khuôn optional-additive với `docsRef`/`parent` ở trên. Sửa được qua `edit --acceptance '<json>'` — GHI ĐÈ TOÀN MẢNG mỗi lần (latest-wins), cùng khuôn `refs`/`deps`, KHÔNG có cửa sửa-từng-clause riêng | mảng `{text: string, evidence: string \| null}`, hoặc vắng mặt | no | vắng mặt (item tạo qua `add`/`submit` không kèm cờ, hoặc mọi item tạo trước tính năng này) |
| 25 | priority | Khóa sắp-xếp frontier CHÍNH — người hoặc một tác nhân tự khai qua `edit --priority <n>`, KHÔNG BAO GIỜ picker tự suy ra (giữ đúng RUL42 (runner spec — picker cơ học vĩnh viễn, trí tuệ vào hệ qua field trên item) dưới: picker cơ học vĩnh viễn). Số CÀNG NHỎ càng ưu tiên (ASC). Vắng mặt xếp SAU mọi item có `priority` tường minh, bất kể trị số — không coi vắng mặt là 0 (xem "Đọc (list / ready)" — thứ tự sẵn-sàng v2) | số nguyên không âm | no | vắng mặt (mọi item trước tính năng này, hoặc item không truyền cờ) **Từ 2026-12-20:** hàng backlog chỉ giữ `P0` của owner hoặc không có priority; P1-P3 đã retired (`backlog add` từ chối `priority-retired`, sự kiện cũ gấp thành không-priority) và thứ tự việc kế tiếp là thứ tự giá trị duy nhất (owner lens) chứ không phải khóa priority/intent. |
| 27 | writer | Danh tính CÁ THỂ của tiến trình ghi lần gần nhất (fold không điều kiện, ghi đè mỗi lần) — object lồng hai trường con `id`/`source`, tách bạch khỏi `role` (#14/#S2, xem "Danh tính người ghi" dưới) | `{id, source}`, `source` một trong `registry`/`env`/`pid`/`unresolved` | no | vắng mặt (nhật ký di sản không mang `writer`, hoặc mọi item tạo trước tính năng này) |
| 26 | intent | Khóa sắp-xếp frontier PHỤ (tie-break sau `priority`) — điểm mức-độ-nên-làm-ngay do giai đoạn soi-rõ (stage `discovery`) TỰ TÍNH mỗi lần soi một item, đọc metrics đồ thị (STR43) + xếp hạng tác động (STR21) làm tín hiệu cơ học rồi tự quyết field cuối qua cửa ghi chuẩn — KHÔNG BAO GIỜ do người hay chat ghi thẳng (nếu STR38 sau này thêm gợi ý qua chat, gợi ý đó vẫn chỉ là tín hiệu đầu vào cho bước tính này, không tự nó là giá trị cuối). Ghi cả khi item CHƯA đủ rõ để rời `discovery` (đậu `awaiting-human` vẫn được chấm điểm) — không gắn với kết quả rõ/chưa-rõ của lần soi đó. Số CÀNG LỚN càng ưu tiên (DESC, ngược chiều `priority`). Vắng mặt xếp SAU mọi item có `intent`, cùng khuôn absent-last với `priority`. Cũng sửa được thủ công qua `edit --intent <n>` (không có ràng buộc dấu/khoảng — khoảng 0-100 chỉ là quy ước trong prompt phán, không phải ràng buộc schema) | số nguyên (không ràng buộc dấu) | no | vắng mặt (item chưa từng qua giai đoạn soi-rõ dưới tính năng này, hoặc mọi item trước tính năng này) **Từ 2026-12-20:** hàng backlog chỉ giữ `P0` của owner hoặc không có priority; P1-P3 đã retired (`backlog add` từ chối `priority-retired`, sự kiện cũ gấp thành không-priority) và thứ tự việc kế tiếp là thứ tự giá trị duy nhất (owner lens) chứ không phải khóa priority/intent. |
| 28 | mergedSha | Mã commit merge THẬT đã đưa item này vào `mergedInto` — cộng-thêm trên CÙNG sự kiện `work.move` đưa item `→delivered`, chỉ do `approve`'s các đường merge thật (local root-into-main, local leaf-into-root, GitHub PR merge) ghi; đây chính là bằng chứng kiểm-chứng-được thay cho việc phải suy luận từ git xem "việc này đã lên main chưa" (per tsk-5dk, đóng lớp sự cố "việc xong nằm ngoài main mà không ai biết" — tsk-4b2/tsk-64h/tsk-2t5). Một `move --to delivered` gõ tay, hoặc một đề xuất pull-door chỉ verify-only (không có merge commit thật nào), KHÔNG BAO GIỜ mang trường này — vắng mặt CHÍNH LÀ tín hiệu "không có bằng chứng merge", không phải một lỗ hổng ghi thiếu | mã commit (string), hoặc vắng mặt | no | vắng mặt (351 item lịch sử trước tsk-5dk, một move gõ tay, hoặc một delivery verify-only) |
| 29 | mergedInto | Tên nhánh mà `mergedSha` thực sự nằm trên đó — `main` (root-into-main hoặc GitHub PR merge) hoặc `fgw/<rootId>` (leaf-into-root) — cộng-thêm trên CÙNG sự kiện với `mergedSha` (#28), luôn cùng có-mặt/vắng-mặt với nhau trên một sự kiện | tên nhánh (string), hoặc vắng mặt | no | vắng mặt (cùng điều kiện vắng mặt với `mergedSha` #28) |
| — | Sự kiện (không hiển thị) | Đơn vị ghi của nhật ký; mỗi thao tác ghi đúng MỘT sự kiện, số thứ tự tăng dần + thời điểm + phiên bản schema `v` (hiện hành: 3; sự kiện di sản không có `v` vẫn đọc được) | `work.add` — khai item (luôn mang tier tường minh từ v2) · `work.move` — chuyển trạng thái (from/to; cạnh từ-chối `awaiting-approval→todo` VÀ cạnh gate-gãy `awaiting-approval→blocked` (per pr-lifecycle) đều mang `reason` bắt buộc; cạnh vào chờ mang `ask`, cạnh rời chờ mang `answer`; mọi ngã-ngũ có thể mang thêm `role` tùy chọn — xem "Bản ghi settlement" dưới; ngã-ngũ vào chặng đóng cũng tự mang thêm một bản ghi học — xem "Bài học lúc đóng" dưới; cạnh claim `todo→doing` qua cửa pull `take` mang thêm `headAtTake`, xem Data Dictionary #15 (hoặc `branchHeadAtTake` thay vào đó khi claim là nguồn-nhánh, cạnh `blocked→doing`, Data Dictionary #19); cạnh `doing→awaiting-approval` qua cửa pull `return` (verify xanh) mang thêm `headAtReturn`, xem Data Dictionary #16 (hoặc `branchHeadAtReturn` cho nguồn-nhánh, Data Dictionary #20, xem RUL34 (branchHeadAtTake/branchHeadAtReturn — cặp marker nguồn-nhánh))) · `decision` — quyết định kèm chữ · `work.outcome` — dự đoán HOẶC thực tế cho một item (mỗi nửa là một sự kiện riêng, cùng id; xem "Bản ghi kết quả" dưới) · `work.friction` — một lần thất bại tự-quy-tội tại park/halt (xem "Bản ghi friction" dưới) · `work.stage` — chuyển stage (from/to; có thể kèm `verify` khi rời `discovery`/`exploring` — xem "Giai đoạn Soi-rõ" dưới; ngã-ngũ đó cũng có thể mang `role` tùy chọn) · `work.discovery` — một lần context-discovery soi (xem "Bản ghi cổng discovery" dưới) | — | — |
| — | Phạm trù lỗi (không hiển thị) | Hợp đồng cho consumer: rẽ nhánh theo mã thoát, không theo thông điệp | `precondition` → mã 2 · `conflict` (kỳ vọng lệch) → mã 3 · `validation` → mã 4 · `corrupt-log` → mã 5 · bất ngờ → mã 1 · thành công → 0 | — | — |

## 4. Capture And Evidence Records

Subsections: Outcome Record, Friction Record, Settlement Record, Close Lesson Record, Human Gate Record, Discovery Gate Record.

### Outcome Record

Ngoài bảng trường của work item, một item có thể mang thêm một **bản ghi outcome**: hai nửa
đến ở hai thời điểm khác nhau trong đời của một lần chạy, gộp theo id — nửa đến sau CỘNG
THÊM vào bản ghi, không bao giờ đè mất nửa đã có.

| # | Nửa | Element | Meaning | Values | Ghi khi nào |
|---|-----|---------|---------|--------|-------------|
| O1 | dự đoán | tier dự kiến | Hạng nặng-nhẹ dự kiến của việc tại thời điểm nhận việc | `light` / `standard` / `heavy` | lúc nhận việc (claim) |
| O2 | dự đoán | số dep | Số lượng việc phụ thuộc của item tại thời điểm nhận việc | số nguyên ≥ 0 | lúc nhận việc |
| O3 | dự đoán | số lần nhận trước đó | Item này đã từng được nhận (chuyển sang "đang làm") bao nhiêu lần trước lần này | số nguyên ≥ 0 | lúc nhận việc |
| O4 | thực tế | kết cục (disposition) | Kết cục cuối của lần chạy | `awaiting-approval` — goal-check đạt, thành đề xuất chờ duyệt · `parked` — dừng lại theo lẽ thường (hết trần thử lại, hoặc lỗi không thử lại được), item bị đỗ · `halted` — cầu dao chấm-trượt-liên-tiếp cắt cả vòng chạy, item bị đỗ trước khi vòng dừng hẳn | lúc item tới trạng thái cuối |
| O5 | thực tế | đạt goal-check | Phép đo goal-check của chính vòng tự hành có đạt hay không | boolean | lúc item tới trạng thái cuối |
| O6 | thực tế | số lần thử | Số lần thử trong đúng lần chạy này | số nguyên ≥ 1 | lúc item tới trạng thái cuối |
| O7 | thực tế | lớp lỗi | Lớp lỗi (theo bảng phục hồi của spec Runner) nếu thất bại; rỗng nếu thành công | free text hoặc rỗng | lúc item tới trạng thái cuối |
| O8 | thực tế | số commit | Số commit mà item để lại trên nhánh đề xuất | số nguyên ≥ 0 | lúc item tới trạng thái cuối |
| O9 | thực tế | số lần nhận (đến giờ) | Item này đã từng được nhận bao nhiêu lần tính đến hết lần chạy này | số nguyên ≥ 0 | lúc item tới trạng thái cuối |
| O10 | — (trực giao) | phân loại tài liệu (docType) | Nhãn Diataxis TÙY CHỌN gắn trên bản ghi — chiều AUDIENCE/loại-tài-liệu, TRỰC GIAO với chiều type-axis kỹ sư (pattern/decision/failure), một chiều CỘNG THÊM chứ không thay thế. Kiểm hình dạng khi CÓ MẶT (phải là đúng một trong bốn quadrant); vắng mặt/`null` = chưa gắn nhãn, luôn hợp lệ, không bao giờ bắt buộc — cùng khuôn optional-additive với `docsRef` (Data Dictionary #23). Đi ké payload thô của sự kiện capture nên sống sót replay qua chính spread-fold sẵn có, không đổi cơ chế | `tutorial` / `how-to` / `reference` / `explanation` (bốn quadrant Diataxis; giá trị khác khi có mặt bị từ chối `validation`) | tùy — bên sản xuất `compound --doc-type` (RUL51 (verb compound — nay là cửa gắn nhãn, không còn là cửa chuyển stage)/52) hoặc bất kỳ bên ghi capture nào cung cấp |
| O11 | — (trực giao) | con trỏ tài liệu (docPath) | Con trỏ TÙY CHỌN tới tài liệu người-dùng-cuối mà bản ghi outcome này sinh ra — chiều LINKAGE nguồn↔tài-liệu, đứng CẠNH `docType` (O10) chứ không thay thế: `docType` nói "loại tài liệu", `docPath` nói "đúng tài liệu nào". Ghi lúc `compound --doc-path <path>` (RUL53 (con trỏ tài liệu docPath — trường linkage cộng-thêm trên outcome)); không kiểm hình dạng (đường dẫn tự do), vắng mặt/`null` = chưa gắn linkage, luôn hợp lệ, không bao giờ bắt buộc — cùng khuôn optional-additive với `docType`/`docsRef`. Đi ké payload thô của sự kiện capture nên sống sót replay/rebuild qua chính spread-fold sẵn có, tầng lưu không đổi một byte. Là móc để chỉ mục đọc-theo-tag truy ngược tài liệu về capture (area `enduser-docs-index`), đảm bảo dựng lại tài liệu không mất chi tiết/cấu trúc (per bước-3 compound-learn-enduser-docs) | chuỗi đường dẫn tài liệu (vd `docs/how-to/<tên>.md`); vắng/`null` khi chưa gắn | tùy — bên sản xuất `compound --doc-path` (RUL53 (con trỏ tài liệu docPath — trường linkage cộng-thêm trên outcome)) |

Item chưa từng chạy không mang bản ghi outcome nào — vắng mặt hoàn toàn, không phải bản ghi
rỗng. Nhật ký ghi trước khi bản ghi này tồn tại replay lại nguyên vẹn, không sinh ra outcome
nào cho item nào (tương thích ngược, theo luật tiến hóa schema RUL11 (tiến hóa schema)).

### Friction Record

Mỗi lần một item kết thúc thất bại (`parked` hoặc `halted`) sinh thêm một **bản ghi
friction**, ghi cùng lúc với nửa thực tế của outcome, tại cùng một điểm trong runner.
Khác outcome (hai nửa gộp làm một theo id), friction là **chuỗi lần xảy ra** — mỗi
record CỘNG THÊM vào danh sách của id, không bao giờ gộp/đè lên record trước.

| # | Element | Meaning | Values | Ghi khi nào |
|---|---------|---------|--------|-------------|
| F1 | disposition | Kết cục của lần thất bại này | `parked` / `halted` | lúc item tới trạng thái cuối (park/halt) |
| F2 | lớp lỗi | Lớp lỗi theo bảng phục hồi (spec Runner) | free text | lúc item tới trạng thái cuối |
| F3 | lớp friction | Runner tự quy tội — 5 lớp cơ học suy ra từ lớp lỗi: `task-spec` · `context` · `environment` · `verification` · `state` | một trong 5 lớp | lúc item tới trạng thái cuối |
| F4 | số lần thử | Số lần thử của lần chạy dẫn tới thất bại này | số nguyên ≥ 1 | lúc item tới trạng thái cuối |
| F5 | chi tiết | Thông điệp lỗi cụ thể (vd nội dung goal-check miss) | free text | lúc item tới trạng thái cuối |
| F6 | phân loại tài liệu (docType) | Nhãn Diataxis TÙY CHỌN, cùng nghĩa và cùng khuôn với O10 của bản ghi outcome (trực giao với type-axis kỹ sư, kiểm khi có mặt, vắng/`null` = chưa gắn) — đi ké payload thô của sự kiện friction, sống sót replay không đổi cơ chế | `tutorial` / `how-to` / `reference` / `explanation` | tùy — bên sản xuất `compound --doc-type` (RUL51 (verb compound — nay là cửa gắn nhãn, không còn là cửa chuyển stage)/52) hoặc bất kỳ bên ghi capture nào cung cấp |

Item chưa từng thất bại không mang bản ghi friction nào — vắng mặt hoàn toàn (tương
thích ngược, RUL11 (tiến hóa schema)). `fgos check` (đã gỡ trong c36f8d746) in mục friction: đếm theo lớp trên TOÀN BỘ record,
kèm tối đa 5 record gần nhất (không xả vô hạn); và nhắc mọi item đã tới trạng thái
cuối (`awaiting-approval`/`blocked`/`done`) mà chưa có nửa outcome thực tế — hai cảnh báo này
đọc từ view, không sự kiện mới nào sinh ra khi chạy `check` (vẫn là read thuần).

### Settlement Record

Mỗi lần một item đi qua một **ngã-ngũ** — một điểm quyết-xong cụ thể trong
vòng đời của nó — sinh thêm một **bản ghi settlement**, cùng khuôn "cộng thêm
không đè" với friction/discovery: mỗi lần ngã-ngũ là một lần xảy ra, APPEND
vào danh sách của id, không bao giờ gộp/đè lên lần trước.

| # | Element | Meaning | Values | Ghi khi nào |
|---|---------|---------|--------|-------------|
| S1 | loại ngã-ngũ (kind) | Loại điểm quyết-xong | `clarify-pass` — context-discovery cho qua, item RỜI stage ĐẦU CHUỖI của domain nó (`discovery` với `coding`; khóa theo cạnh RỜI nên đích `planning` hay `exploring` không đổi phép kiểm, nhưng một verdict `clear: false` thì KHÔNG ngã-ngũ). Tên kind là nhãn DI SẢN đã ghi vào nhật ký, không phải tên stage — xem RUL27 (settlement clarify-pass theo cạnh RỜI stage đầu chuỗi, có điều kiện verdict) · `answer` — người trả lời một câu hỏi đang chờ · `close` — item tới `done` | lúc chính ngã-ngũ đó xảy ra |
| S2 | role | Ai/cái gì đã ngã-ngũ | `runner` — vòng tự hành tự động (quét soi-rõ, nhận việc, đề xuất, đỗ) · `session` — phiên đang sống gọi tay context-discovery · `human` — người qua lệnh CLI (`move`, `answer`) · `system` — cạnh do máy sinh ra như hệ quả của một verb, không do ai quyết định (vai thứ tư, per str46-io-contract) · vắng mặt (rỗng) — ngã-ngũ không kèm role (nhật ký cũ hơn tính năng này, hoặc lời gọi không khai) | lúc ngã-ngũ xảy ra, tùy chọn |
| S3 | chi tiết | Nội dung đi kèm ngã-ngũ này — verify thật (clarify-pass), câu trả lời (answer), hoặc rỗng (close) | free text hoặc rỗng | lúc ngã-ngũ xảy ra |

Bản ghi settlement không sinh event mới: nó là một **bề mặt đọc dẫn xuất** từ
ba ngã-ngũ đã có sẵn trong nhật ký — không thêm một loại sự kiện "settlement"
riêng, tránh ghi-đôi cùng một sự thật (nguyên tắc sự-thật-một-nguồn). `role`
là trường tùy chọn cộng-thêm trên chính ngã-ngũ đó (`work.move`/`work.step`)
— item chưa từng mang role (nhật ký cũ) vẫn fold bình thường, chỉ với role
rỗng.

**Bảo vệ tương thích ngược:** ngã-ngũ `answer`/`close` chỉ sinh bản ghi
settlement khi sự kiện gốc mang phiên bản schema hiện hành — một sự kiện nhật
ký thật sự tiền-phiên-bản (trước khi khái niệm phiên bản schema tồn tại) giữ
nguyên hình dạng bản chiếu lịch sử của nó, không tự nhiên "mọc thêm" một bản
ghi settlement mà nó chưa từng có (cùng luật tiến hóa schema RUL11 (tiến hóa schema)).

Item chưa từng qua ngã-ngũ nào không mang bản ghi settlement — vắng mặt hoàn
toàn (tương thích ngược, RUL11 (tiến hóa schema)). `fgos check` (đã gỡ trong c36f8d746) in mục settlement: đếm theo
kind+role trên TOÀN BỘ record, kèm tối đa 5 record gần nhất (cùng cap-5 của
friction) — đọc từ view, không sự kiện mới nào sinh ra khi chạy `check`.

### Close Lesson Record

Đúng lúc một item tới `done` — qua BẤT KỲ lối vào nào (thao tác tay
`doing→done`, hoặc duyệt đề xuất `awaiting-approval→done`) — hệ thống tự động soạn
thêm một **bản ghi học**, trả lời câu-6 của sáu câu hỏi harness ("learning gì
để lại?"). Soạn cơ học hoàn toàn từ dữ liệu item đã tích lũy — không có phán
xét bên ngoài, không gọi model, không spawn — và không bao giờ chặn việc đóng
item nếu soạn lỗi (best-effort, cùng tinh thần fail-safe của context-discovery).

| # | Element | Meaning | Values | Ghi khi nào |
|---|---------|---------|--------|-------------|
| L1 | kết cục (outcome) | Nửa thực tế của bản ghi kết quả tại thời điểm đóng — kết cục/số lần thử/lớp lỗi | object, hoặc rỗng nếu item chưa từng chạy | lúc item tới `done` |
| L2 | friction theo lớp | Đếm các bản ghi friction của item, theo lớp | map lớp→số lượng, rỗng nếu item chưa từng thất bại | lúc item tới `done` |
| L3 | settlement theo loại/role | Đếm các bản ghi settlement của item — kể cả chính ngã-ngũ đóng vừa xảy ra — theo cặp loại+role | map loại/role→số lượng | lúc item tới `done` |

Item đóng mà KHÔNG có outcome/friction/settlement nào trước đó vẫn nhận một
bản ghi học tối thiểu nhưng thật — không nổ, không im lặng bỏ qua. Ngược lại,
soạn bài học không bao giờ là điều kiện chặn đóng item: nếu việc soạn lỗi,
item vẫn đóng thành công, chỉ bản ghi học bị bỏ qua lần đó.

Item chưa từng đóng không mang bản ghi học nào — vắng mặt hoàn toàn (tương
thích ngược, RUL11 (tiến hóa schema)). `fgos check` (đã gỡ trong c36f8d746) in mục học: mỗi item đã đóng một dòng tóm tắt
kết cục + friction + settlement của nó, kèm tối đa 5 record gần nhất.

### Human Gate Record

Một item từng đi qua cổng chờ-người mang thêm một **bản ghi cổng**: câu hỏi/câu trả lời/ảnh
chụp gốc đến ở các thời điểm khác nhau, gộp theo id — hệt khuôn bản ghi outcome. Câu hỏi ghi
lúc item vào chờ; câu trả lời ghi lúc người trả lời; nửa đến sau CỘNG THÊM, không đè mất nửa
đã có.

| # | Nửa | Element | Meaning | Values | Ghi khi nào |
|---|-----|---------|---------|--------|-------------|
| G1 | hỏi | câu hỏi (ask) | Điều người phải quyết trước khi việc đi tiếp (vd "OAuth hay mật khẩu?") — nhãn trạng thái đơn thuần không nói được "chờ gì" | free text (không rỗng) | lúc item vào `awaiting-human` |
| G2 | trả lời | câu trả lời (answer) | Quyết định của người; ghi xong thì item rời `awaiting-human` | free text (không rỗng) | lúc người trả lời |
| G3 | ảnh chụp gốc | `parentSnapshotAtAsk` | Ảnh `{id, title, status}` của gốc (`parent`) tại đúng lúc item vào chờ — mốc so sánh cho RUL45 (awaitingContext — neo gốc cho cổng chờ-người, dẫn xuất đọc-thời-điểm)'s "đổi-từ-lúc-hỏi"; KHÔNG BAO GIỜ tự sửa lại sau khi ghi (per str61-chat-context-continuity) | `{id, title, status}` | lúc item vào `awaiting-human`, CHỈ KHI item có `parent` giải được lúc đó |
| G4 | status trước hỏi | `statusAtAsk` | Status do bên gọi cung cấp ngay trước hỏi, dùng cho audit; cửa ghi chụp riêng `durableStatusAtAsk` từ status bền để `answer` chọn resume. Log cũ thiếu trường bền mới fallback sang `statusAtAsk`; giá trị `doing` luôn clamp về `todo`; KHÔNG BAO GIỜ tự sửa lại sau khi ghi, cùng khuôn G3 | `'todo'` \| `'doing'` | lúc item vào `awaiting-human`, LUÔN CÓ (không điều kiện như G3) |

Item chưa từng vào cổng chờ-người không mang bản ghi cổng nào — vắng mặt hoàn toàn, không phải
bản ghi rỗng. Item đang chờ có G1 mà G2 chưa tới (đang chờ trả lời). Item không có `parent`
(hoặc `parent` không giải được lúc `ask`) không mang G3 — vắng mặt, không phải `null`. Log cũ
ghi trước claim-lock cũng không mang G4 — `answer` đọc vắng mặt là `todo` (tương thích ngược
byte-for-byte với hành vi trước §5.1). Một lần `ask` mới trên item vừa được `answer` xong ghi
lại G3/G4 mới, GHI ĐÈ ảnh cũ (không gộp hai ảnh). Nhật ký không có sự kiện cổng nào replay lại
không sinh bản ghi cổng nào (tương thích ngược, cùng khuôn RUL11 (tiến hóa schema)/RUL13 (bản ghi outcome, cộng thêm không đè)).

**Bản ghi cổng chỉ là câu hỏi và câu trả lời của chỗ đậu, không phải consent (2026-12-15).** G1-G4 giữ nguyên nghĩa. Work
không còn ghi hay đọc một cờ duyệt nào: cờ `approved` trên `work.move`, verb `fgos gate-approve` (xoá ở `7c71fc5633`; sự kiện
`work.gate-approve`) và `fgos move --approve` (retired before 468c61e7a6) đã bỏ; sự kiện cũ mang `approved: true` replay như một câu trả lời thường,
sự kiện `work.gate-approve` cũ bị bỏ qua khi replay (loại vẫn đăng ký để Store đọc được lịch sử). Grant và
quyết định "bước này có cần người không" thuộc human gate door (`docs/platform/human-gate/spec.md`); Work chỉ hiển thị:
`fgos show` (retired before 468c61e7a6) luôn mang trường `gate: {pending[{ref, askId}], granted[{ref, source, via?, askId?, at}]}`, `fgos list` chỉ
thêm nó cho item có trạng thái gate; door không trả lời được (không host, không repo) thì trường vắng mặt. Không code nào
quyết từ trường này.

### Discovery Gate Record

Mỗi lần context-discovery soi (dù đủ rõ hay chưa) sinh thêm một **bản ghi
discovery**, ghi CẢ hai kết cục — cùng khuôn "cộng thêm không đè" với bản
ghi friction: mỗi lần soi là một lần xảy ra, APPEND vào danh sách của id,
không bao giờ gộp/đè lên lần trước. Bản ghi không đổi hình dạng khi phán-quan
lồng bên trong rút đi: nó ghi verdict thật sự đã được áp dụng, bất kể verdict
đó do người gọi cung cấp hay do tín hiệu tin-cậy suy ra.

| # | Element | Meaning | Values | Ghi khi nào |
|---|---------|---------|--------|-------------|
| C1 | đủ rõ | Kết quả soi của lần này | boolean | mỗi lần context-discovery chạy |
| C2 | câu hỏi | Điều cần người làm rõ (chỉ có khi chưa đủ rõ) | free text | khi đủ rõ = false |
| C3 | verify đề xuất | Lệnh proof thật người gọi cung cấp (chỉ có khi đủ rõ) | free text | khi đủ rõ = true |

Item chưa từng qua context-discovery không mang bản ghi discovery nào — vắng
mặt hoàn toàn (tương thích ngược, RUL11 (tiến hóa schema)).

## 5. Workflow Step And Stage Model

Subsections: Workflow Step Replaces Stage, Discovery And Exploring Stages, Planning Stage.

### Workflow Step Replaces Stage

Một item KHÔNG mang `stage`. Nó mang `workflowStep` — id một bước trong Workflow
của domain nó. Mọi thứ về bước (danh sách bước, `phase` của mỗi bước, skill và
operation mỗi bước cho phép, `transitions` hợp lệ, `aliases` tên cũ, `statusSkills`)
nằm trong định nghĩa Workflow (`domains/<domain>/workflows/*.yaml`,
`src/workflow/definition.mjs` (deleted after e7cb13c089)), đọc qua `src/state/domain-registry.mjs`. Dispatch
không tra bước nào cả: tầng Work tra operation/skill/executor của bước rồi TRUYỀN
vào (xem spec Runner).

Phiên bản view: `VIEW_SCHEMA_VERSION` = 7 (view không còn `stage`; thêm `origins`, bỏ `precondition`
khỏi payload đã fold; thêm `conflicts` — sự kiện đã ghi nhưng không áp dụng, xem "Bố cục dữ liệu, thứ tự và xung đột" — cùng các đầu chuỗi `streamHeads`/`preconditionHeads` mà fold dùng để quyết định). Snapshot cũ lệch phiên bản → fold lại từ đầu log; reader Rust
(`packages/work-state/rust`) chỉ đọc đúng phiên bản của writer Node (một test Rust đối
chiếu hằng số với `src/state/replay.mjs` (deleted in c59e306753)) và bỏ qua view cũ.

**MỘT đường đọc dữ liệu cũ** (`src/state/replay.mjs` (deleted in c59e306753), `foldLegacyStage`/`canonicalStep`):
sự kiện `work.add`/`work.edit` mang `stage`, và sự kiện `work.stage` (một binary cũ ở
project khác vẫn có thể ghi) đều được đọc thành `workflowStep`; tên bước cũ `decompose`
đọc thành `planning` qua `aliases` của Workflow. Cửa ghi từ chối `stage` (`work.stage is
retired`). Sự kiện mới ghi là `work.step`.

Tên đã đổi trên bề mặt: field `workflowStep` (thay `stage`), `workflowStepEffective`
(thay `stageEffective`), `stepByItem` (thay `stageByItem`), `fgos add --step` (retired before 468c61e7a6),
`fgos ready --phase clarify|plan|execute` (retired before 468c61e7a6) (thay `--step Clarify|Divide|Execute`),
kiểm doctor `work-step-vocabulary` (`fgos workflow operations --step` đã xoá, D-R15).

### Discovery And Exploring Stages

Song song với `status` (vi mô, không đổi), mỗi item mang trường `workflowStep`
— trả lời "loại tác vụ nào đang cần cho item này ngay lúc này trong Workflow của
domain". Chuỗi bước SỐNG của domain `coding` hôm nay có bốn bước một item mới
đi qua được: `discovery` (soi phần còn mơ hồ, máy tự làm một mình), `exploring`
(đào sâu cùng người, khi máy tự soi thấy chưa đủ), `planning` (lập hình dạng +
phán chia-việc — xem "Giai đoạn Lập-kế-hoạch" dưới), và `executing` (đã qua các
bước trên, hoặc chưa từng cần qua). `status` vẫn vận hành y hệt BÊN TRONG mỗi
bước — một item ở bước `discovery` vẫn có thể là `todo` hay
`awaiting-human`, ý nghĩa của hai status đó không đổi.

**`clarify` KHÔNG còn là một stage.** Việc làm-rõ ý định của một câu mô tả tự
do nay xảy ra ở bước Init — TRƯỚC khi item tồn tại: cửa nộp gọi một trợ thủ
làm-rõ đọc thẳng văn bản gốc, chỉ hỏi người khi thật sự còn khoảng trống, rồi
mới khai item. Với domain `coding`, cửa khai từ chối `stage: clarify` trên
bất kỳ item mới nào — không phải bằng một luật riêng cho cái tên đó, mà vì
cửa chỉ nhận stage nằm trong danh sách stage của chính domain, và `coding` đã
gỡ tên đó khỏi danh sách. Một domain KHÁC còn khai `clarify` thật (hôm nay:
`fixture-marketing`) vẫn nhận bình thường — quy tắc là "stage phải còn đăng
ký", không phải "cấm chữ clarify". Toàn bộ item `coding` từng đỗ trên tên đó
đã được di trú THẬT sang chuỗi mới (khác `decompose` dưới, vốn được giữ lại
làm bí danh), nên không còn gì mắc kẹt; từ nay một item mở đứng ở stage
domain của nó không còn đăng ký sẽ bị `fgos doctor` gọi tên qua phép kiểm
`work-step-vocabulary`.
`stage` đầu tiên của một item mới là `discovery`.

Item vào stage `discovery` đi qua **context-discovery**: một lần soi xem
thông tin đã đủ để bắt tay lập kế hoạch chưa. Phép soi này KHÔNG còn tự gọi
một phán-quan lồng bên trong: người gọi — một phiên đang sống, vốn đã tự đọc
và tự lập luận — phải TỰ đưa ra verdict và truyền vào; engine không bao giờ
tự đoán hộ. Chỉ hai lối thay thế còn lại: một artifact quyết định đã commit
dưới `docsRef` được coi là tín hiệu tin-cậy rằng người đã chốt xong, và lượt
quét cơ học của vòng tự hành degrade an toàn về không-làm-gì thay vì đoán bừa.

- **Đủ rõ (`clear`)** — item chuyển thẳng `discovery → planning`, BỎ QUA
  `exploring`; MỘT sự kiện `work.step` vừa đổi stage vừa gắn lại `verify`
  bằng một lệnh chạy được thật, thay cho placeholder cố định `submit` đã điền
  lúc tạo — không bao giờ để placeholder giả sống sót qua khỏi bước này.
- **Chưa đủ rõ (`unclear`)** — item chuyển `discovery → exploring`: phần còn
  mơ hồ cần một vòng đào sâu cùng người, khóa lại các quyết định sản phẩm,
  trước khi có gì để lập kế hoạch. Chốt xong, item đi tiếp `exploring →
  planning`. Hai đường này là toàn bộ lối ra của `discovery` — không có cạnh
  nào đi thẳng từ đây tới `executing`.
- **Cần người quyết** — item đậu vào `awaiting-human` (như mọi cổng chờ-người
  khác — xem "Bản ghi cổng-người" trên), mang đúng một câu hỏi cụ thể; người
  trả lời xong, item về `todo` (GIỮ NGUYÊN stage), và phép soi chạy lại — lặp
  tới khi đủ rõ. Không có cơ chế "quay lại" riêng; đây là hành vi tự nhiên
  của vòng lặp.

**Ngữ cảnh soi (per discovery-context STR30 / cfae0120):** phép soi không chỉ
đọc title/kind/refs/deps — nó còn đọc toàn văn `description` (Data
Dictionary #17; item không có description, vd tạo qua `add`, đọc ra
"(không có)" — degrade, không nổ), cặp hỏi-đáp MỚI NHẤT của cổng chờ-người
nếu item từng qua đó ("Bản ghi cổng-người" trên), và toàn bộ các lần soi
trước đó của chính item ("Bản ghi cổng discovery" dưới). **Câu trả lời của
người ở đây là quyết định CUỐI CÙNG — không bao giờ hỏi lại một chủ đề đã
được trả lời**; một câu trả lời đủ để thi công phải ra verdict đủ rõ kèm một
`verify` chạy được thật. Known limitation: bản ghi cổng chỉ giữ cặp hỏi-đáp
MỚI NHẤT (gộp-mới-nhất theo id, không phải một mảng lịch sử) — nếu một vòng
làm-rõ cần nhìn lại nhiều vòng hỏi-đáp trước đó, đó là mở rộng sau (xem Open
Gaps).

**Ai chạy context-discovery, khi nào:** hai điểm gọi cùng một phép soi —
(a) lệnh `fgos discover <id>` (retired before 468c61e7a6) (gọi tay/agent đang sống, dùng khi người submit
còn ở đó — mode `sync`), mang theo verdict của chính người gọi; (b) vòng tự
hành, MỖI lần chạy, quét TOÀN BỘ item đang ở stage `discovery` và status
`todo` — BẤT KỂ giá trị `mode` mang gì, TRƯỚC khi giao bất kỳ việc thi công
nào trong cùng lượt chạy đó (xem spec Runner). Vòng tự hành là lưới đỡ: dù
phiên sống (mode `sync`) không kịp gọi `discover` — chết giữa chừng, hay
người rời đi không dùng `--async` — lượt chạy kế tiếp vẫn tự quét, không item
nào kẹt vô hình; lượt quét cơ học đó không tự phán hộ mà để item nguyên tại
chỗ. `mode` chỉ là quy ước NGƯỜI-GỌI-NÀO-NÊN-LÀM-TRƯỚC, không phải điều kiện
mà code rẽ nhánh (RUL17 (mode là quy ước gọi, không phải điều kiện code)).

### Planning Stage

Mọi item RỜI `discovery` — dù đi thẳng (verdict đủ rõ) hay vòng qua
`exploring` (verdict chưa đủ rõ) — đều hẹn nhau ở `planning` trước khi thi
công: item đã qua kiểm chất lượng thông tin nhưng còn phải qua đúng một phép
phán chia-việc. Không có cạnh nào đi thẳng từ `discovery`/`exploring` sang
`executing`; `planning → executing` là lối vào duy nhất của bước thi công.

**`decompose` là bí danh di sản, CHỈ để tháo cạn (drain-only).** Stage này
từng là tên của chính bước lập-kế-hoạch và đã được đổi tên thành `planning`.
Cái tên cũ được GIỮ LẠI dưới dạng bí danh workflow `decompose: planning`;
workflow coding không có step `decompose` hay hai cạnh `exploring →
decompose` và `decompose → executing`, mà phân giải tên cũ sang `planning`
khi đọc item di sản. Nhưng KHÔNG item mới nào còn tới được đây:
`decompose` cố ý không mang mục step-mapping nào, nên phép tra "stage nào thỏa
bước Chia-việc" luôn trả về `planning`. Bí danh này biến mất khi số item còn
đỗ trên nó về 0 (lúc viết lại mục này: 5 item còn mở). Mọi điều mục này nói về
`planning` áp dụng nguyên vẹn cho một item còn đỗ ở `decompose`.

Item vào stage `planning` đi qua **phán chia-việc**: xem item có cần tách
thành các việc con độc lập hay không. Cùng khuôn với context-discovery, phép
phán này KHÔNG còn tự gọi một phán-quan lồng bên trong — người gọi tự lập
luận rồi truyền verdict vào qua verb `plan`.

- **Pass-through** (item đơn giản, hoặc không có gì để chia) — item chuyển
  thẳng `planning → executing`, GIỮ NGUYÊN `verify` đã gắn từ lúc rời
  `discovery`/`exploring` — không có bước gắn lại verify riêng ở đây.
- **Chia (decompose)** — phán sinh ra n ≥ 1 item con ĐỘC LẬP, mỗi con mang:
  field `parent` trỏ về item gốc (lineage — xem Data Dictionary #13), `deps`
  giữa các con nếu phán đề xuất (dùng nghĩa `deps` sẵn có, không phải trường
  mới), một `verify` THẬT — con thừa hưởng ngữ cảnh đã chốt của gốc và vào
  thẳng `planning`, không chạy lại vòng soi-rõ của riêng nó, nên chính phán
  chia-việc là nơi duy nhất sản xuất verify đó, không bao giờ để lại
  placeholder — và tùy
  chọn một `footprint` (cùng nghĩa `footprint` sẵn có ở trên, feed cố-vấn
  `fgos conflicts` (retired before 468c61e7a6)) khi phán đề xuất đường-dẫn file con đó dự kiến chạm; phán
  không nêu, hoặc nêu sai hình dạng (không phải mảng chuỗi) → con đó ghi
  KHÔNG có `footprint` (vắng, không phải mảng rỗng), không bao giờ làm hỏng cả
  verdict chia. Sinh đủ con xong, gốc chuyển `planning → executing` ngay —
  gốc KHÔNG tự động `done`; nó chỉ dispatch-được khi mọi con đã `done` (xem bộ
  lọc frontier lineage dưới).
- **Cần người quyết (need-human)** — rơi vào cổng khi (a) phán tự báo mơ hồ
  không tách được rành mạch, hoặc (b) trước khi ghi con đầu tiên, human gate
  door không có grant cho subject `plan` `work:<id>#validateApprove` (ghi =
  footprint của item cộng footprint từng con). Risk `heavy` theo từ khóa không
  còn là điều kiện (D-ADR0091 (keywords leave every gate; risk from facts)).
  Door hỏi MỘT lần qua cửa questions (lần gọi sau dùng lại câu đang chờ, kết
  quả mang `askId`); item đậu `awaiting-human` (như mọi cổng chờ-người khác)
  mang câu hỏi nêu id `q-` — CHƯA ghi con nào vào queue. Verdict
  `pass-through` và nhánh bỏ-qua tiny/small không ghi con nên không bị gác ở
  đây; diff thật của chúng do merge consent gác (`docs/platform/human-gate/spec.md`
  mục 8).
  Người trả lời xong, item về `todo` (vẫn ở stage `planning`), phán chia-việc
  chạy lại từ đầu ở lượt quét sau (không giữ lại đề xuất cũ, cùng khuôn lặp
  của context-discovery).
- **Verdict KHÔNG HỢP LỆ** — verdict chia sinh ra ít nhất một con THIẾU
  verify thật, hoặc người gọi không cung cấp được verdict nào đọc hiểu được:
  item ở nguyên trạng thái/stage hiện tại, không con nào được ghi, không
  pass-through ngầm; lượt sau thử lại (fail-safe, không bao giờ throw, mẫu hệt
  context-discovery). Một lượt quét cơ học của vòng tự hành tới đây cũng dừng
  ở đúng chỗ đó thay vì đoán bừa một verdict.

**Ai chạy phán chia-việc, khi nào:** verb riêng `fgos plan <id>` (retired before 468c61e7a6) (gọi
tay/phiên sống, mode `sync`) — TÁCH BẠCH khỏi `fgos discover` (retired before 468c61e7a6), vốn chỉ phục
vụ `discovery`/`exploring`: gọi nhầm verb cho một item ở stage sai bị từ chối
rõ lý do chứ không âm thầm dispatch chéo. Vòng tự hành cũng quét bước này mỗi
lượt chạy, NGAY SAU lượt quét soi-rõ và TRƯỚC khi giao việc thi công — cùng
lưới đỡ: dù phiên sống chết giữa chừng, lượt chạy kế tiếp vẫn tự quét, và khi
không có verdict nào được cung cấp thì để item nguyên tại chỗ.

**Lineage (`parent`) tách bạch khỏi `deps`:** `parent` trả lời "item này là
hậu duệ của gốc nào", `deps` trả lời "việc nào phải xong trước việc này" —
hai quan hệ không bao giờ trộn; con của một lần chia-việc TUYỆT ĐỐI KHÔNG bao
giờ được ghi vào `deps` của gốc. Bộ lọc frontier (tập việc sẵn-sàng) chặn một
item gốc khi bất kỳ hậu duệ nào của nó (dẫn xuất qua chuỗi `parent`, đệ quy
xuống mọi tầng) chưa `done` — chặn này DẪN XUẤT thuần từ `parent`, không thêm
cơ chế mới, không đụng `deps`. Khi hậu duệ cuối cùng đóng, gốc tự nhiên lọt
frontier ở lượt kế tiếp như một item thường: KHÔNG có bước "đóng bộ" ghi
riêng — `verify` của chính gốc (mang từ lúc rời `discovery`/`exploring`) đóng
vai trò phép kiểm tích hợp cho toàn bộ hậu duệ, và gốc đi hết đường thường
`todo → doing → awaiting-approval → delivered → retrospective → cleanup →
done` như mọi item khác (xem Data Dictionary #4). Một con bị `blocked`
hoặc đỗ giữa chừng không sinh ra một trạng thái "bộ khẩn" riêng — nó dùng
đúng cơ chế `blocked`/friction sẵn có như mọi item; gốc đơn giản vẫn bị chặn
dispatch cho tới khi con đó (và mọi hậu duệ khác) thật sự `done`.

Item được tạo trước tính năng chia-việc, hoặc tạo qua `add`, không mang
`parent` — vắng mặt hoàn toàn, không lọt vào bộ lọc lineage (tương thích
ngược, RUL11 (tiến hóa schema)).

## 6. Domain Model

Song song với `stage` (chuỗi sống của coding: `discovery`/`exploring`/
`planning`/`executing`, xem hai mục trên), mỗi item còn thuộc về một
**domain** — chiều thứ ba, trả lời "bộ stage nào áp dụng cho item này". Một
domain khai: (a) danh sách stage có thứ tự của nó, (b) mỗi stage đó thỏa bước
nào trong 5 bước của chu trình nền base-workflow (Init/Làm-rõ/Chia-việc/
Thực-thi/Compound-learning — `work-item-lifecycle-vision.md` §2), (c) cạnh
chuyển-stage hợp lệ (`{from,to}`) riêng của domain đó, và (d) skill hướng dẫn
(nếu có) ứng với mỗi stage của nó — `null` nghĩa là "không skill, thi công
máy móc thuần" (str89-fgos-domain-skills). Từ khi vòng đời mọc thêm
phần đuôi sau merge, một domain còn khai thêm ba thứ NGOÀI chiều `stage`:
(e) `worktreeBacked` — item của domain này có đi qua worktree/merge git thật
hay không, (f) nhãn phạm-trù cho từng status ĐẦU chuỗi của nó, để một bên đọc
không-biết-domain vẫn phân loại được "việc này đi tới đâu rồi", và (g) bộ giá
trị `kind`/`risk` hợp lệ khi khai việc. Bảng chuyển-status (`fsm.mjs`) vẫn
KHÔNG BAO GIỜ thuộc về domain — domain được quyền ĐẶT NHÃN cho status, không
được quyền đổi cạnh.

Hôm nay sổ đăng ký có **bốn** domain. `coding` là domain sản xuất thật duy
nhất (xem hai mục trên). Ba domain còn lại đều là fixture minh họa, dùng
một lần, KHÔNG phải sản phẩm marketing/HR/tài-chính thật — mỗi cái đóng đúng
một khoảng trống chứng minh:

- `synthetic` — đúng một stage (`assembling`), chỉ thỏa bước Thực-thi, không
  cạnh chuyển-stage nào (một stage thì không có gì để chuyển): chứng minh mô
  hình chạy được với một domain KHÁC coding.
- `triage` — ba stage mang tên KHÔNG trùng chữ nào với coding
  (`triage`/`shaping`/`assembling`), thỏa lần lượt Làm-rõ/Chia-việc/Thực-thi:
  chứng minh một domain đi qua được các bước đó dưới tên riêng, để mọi lần
  quay lại hard-code tên stage của coding vỡ to thay vì lặng lẽ qua.
- `fixture-marketing` — mượn nguyên hình dạng stage của coding nhưng khai bộ
  nhãn status của RIÊNG nó và một skill tổng-hợp riêng: chứng minh phần khai
  báo per-domain ở (f)/(d) thật sự được đọc từ bảng của chính domain đó, chứ
  không âm thầm rơi về bảng của `coding`.

Cả bốn dispatch qua đúng MỘT sổ đăng ký chung và đúng MỘT đường thi công
(vòng tự hành/CLI) — chứng minh trực tiếp acceptance criterion "domain thứ
hai chạy trên cùng base FSM, chỉ thêm stage riêng, không fork chu trình"
(backlog STR18). Một domain sản xuất thật thứ hai vẫn chưa có (xem Open Gaps).

**`compound-learn` KHÔNG còn là một stage.** Nó từng là stage thứ tư của
`coding`, chèn sau `executing`, giữ chỗ cho bước Compound-learning. Bước tổng
hợp/học sau-thi-công vẫn còn nguyên và vẫn quan sát-được — nhưng nay nằm trên
chiều `status` chứ không phải `stage`: status `retrospective`, một chặng thật
giữa `delivered` và `cleanup` mà mọi item đều đi qua (xem Data Dictionary #4).
Đổi trục như vậy vì phần đuôi sau merge vốn không còn "loại tác vụ" nào để
`stage` phân biệt — chỉ còn "đang ở đâu", đúng câu hỏi `status` trả lời.

Từ str89-fgos-domain-skills, lớp hướng dẫn (P50, xem spec Runner) không còn
giả định ngầm domain `coding`: nó đọc trường `domain` của item rồi tra đúng
sổ đăng ký này để biết skill nào ứng với mỗi stage, thay vì một bảng
skill/stage hard-code cố định. Với `coding` hôm nay: `discovery` →
`fgos-coding-discovering`, `exploring` → `fgos-coding-exploring`, `planning` →
`fgos-coding-planning` (mặc định điểm-vào; phán shaping/proving giữa
`fgos-coding-planning`/`fgos-coding-validating` vẫn là xét-đoán phía phiên của
entry skill, không phải một mục sổ đăng ký thứ hai — `fgos-coding-validating`
KHÔNG có mục riêng nào ở đây, nó chạy như pha thứ hai của chính
`fgos-coding-planning`), `executing` → `fgos-coding-implement`. Bí danh di sản
`decompose` trỏ về CÙNG skill mà `planning` trỏ tới, để một item còn đỗ trên
tên cũ vẫn tra ra một skill có thật.

Cùng BẢNG ĐÓ còn mang thêm một khóa không phải tên stage: **`retrospective`**
— một tên `status` — trỏ tới `fgos-coding-compounding`, skill tổng hợp
sau-thi-công. Hai bộ từ vựng không bao giờ đụng nhau (không stage nào của
coding tên `retrospective`), và "khóa này thuộc bảng tra nào" là việc của bên
gọi, không phải của bảng. `cleanup` cố ý KHÔNG có mục nào: nó là harness
thuần, không skill nào từng nạp cho nó.

**Một domain không bắt buộc thỏa cả 5 bước base-workflow — và việc THIẾU một
bước có hệ quả vận hành thật, không chỉ là khai báo suông (R-domain-1, per
1cd895e1/38160a70).** Nếu một domain không có stage nào thỏa bước Làm-rõ,
item của nó KHÔNG BAO GIỜ được quét vào context-discovery dù đang ở vòng tự
hành — tương tự cho Chia-việc và phán chia-việc. Đây là chủ đích, không phải
khiếm khuyết: một domain không map bước nào tới đó thì item của nó không bao
giờ chạm hai bộ máy này — an toàn, nhưng cũng có nghĩa domain đó KHÔNG dùng
được context-discovery/chia-việc, dù muốn.

Giới hạn này đã HẸP LẠI một bậc so với lúc luật được ghi. Hai bộ máy đó
không còn cố định theo tên stage của `coding` nữa: chúng hỏi sổ đăng ký "stage
nào của domain NÀY thỏa bước Làm-rõ / Chia-việc" rồi dùng đúng tên trả về, nên
một domain khai các bước đó dưới tên riêng (vd `triage` với
`triage`/`shaping`) đi qua được thật. Điều còn lại đúng nguyên văn là mệnh đề
mở đầu: KHÔNG khai bước nào thì không bao giờ chạm bộ máy nào — cái quyết định
là step-mapping, không còn là tên stage.

Item KHÔNG mang trường `domain` đọc ra `coding` — mặc định lazy, cùng khuôn
mặc định lazy của `stage`; `add`/`submit` đều nhận `--domain <tên>` tùy chọn, mặc định
`coding` khi không truyền (xem [Add Verb](#add-verb)/[Submit Verb](#submit-verb) dưới). Một giá
trị `domain` không nhận diện được tới điểm đọc nóng của vòng dispatch (bộ lọc
frontier, vòng tự hành, bảng chuyển-stage) KHÔNG BAO GIỜ làm vỡ đường đó: cả
ba rơi về `coding` kèm một cảnh báo, không throw — khác với lúc KHAI
(`validateWork`), nơi một giá trị `--domain` hoặc `stage` không hợp lệ với
domain của item vẫn bị từ chối `validation` như trước (có chủ đích: một bên
là đường nóng không được vỡ, một bên là cửa khai chỉ chạy một lần, sai thì
báo ngay).

## 7. Pull Door Take And Return

Song song với vòng tự hành (runner tự dispatch việc — xem spec Runner), một
**cửa pull** đơn giản cho phép một tác nhân NGOÀI runner — người vận hành,
một phiên đang sống, hay một runner thứ hai — cầm đúng một item và tự trả
kết quả, không qua bất kỳ tiến trình điều phối nào đứng giữa (không
registry/heartbeat/push/lease — tầng đó, khi cần, đắp sau trên cùng nhật ký,
xem Open Gaps). Khi không truyền id, `take`/`pick` cầm đầu frontier mà runner tự
dispatch (`fgos ready` (retired before 468c61e7a6)); với id tường minh, lớp CLI của `pick` không kiểm frontier/stage, nhưng chốt claim vẫn kiểm status và deps chưa giải quyết của leaf; `take` kiểm deps và lineage khi item đang `todo`, không kiểm stage.

- **`fgos take [--id <id>] [--role human|session]` (retired before 468c61e7a6)** (mặc định `human`) —
  cầm đúng một item: không truyền `--id` thì cầm đầu frontier; truyền
  `--id` thì item đó phải ở `status: 'todo'` nếu còn là status đó (một id đã bị
  cầm/đỗ/kẹt rơi thẳng xuống kỳ vọng (CAS) của pre-claim status, báo `conflict`
  thật (mã 3), không phải một thông điệp tùy biến trùng lặp). Claim nhận một bản
  ghi claim runtime (`.fgos/runtime/claims/<id>.json`, gitignored) qua `claimWork`/
  `acquireClaim`. **Mọi claim mới KHÔNG BAO GIỜ ghi bền giá trị `doing` vào nhật ký sự kiện**
  (*new claims do not durably write into doing*); trạng thái bền (**durable status**)
  giữ nguyên giá trị pre-claim (`todo`, hoặc `blocked` đối với đường tái claim nguồn-nhánh),
  còn `doing` là trạng thái hiệu lực (**effective status**) do lớp phủ runtime (`buildEffectiveView`)
  dẫn xuất: `effectiveStatus(item) = activeClaim(item.id) ? 'doing' : durableStatus(item)` khi claim đang hoạt động.
  (Nếu một claim bị stale — `preClaimStatus` không còn khớp trạng thái bền hiện tại — `buildEffectiveView`
  bỏ qua claim đó và giữ nguyên trạng thái bền). Bản ghi claim lưu `role` (người cầm), `headAtTake`
  (HEAD hiện tại của host repo, hoặc `branchHeadAtTake` cho nguồn-nhánh), `preClaimStatus` và `preClaimRevision`.
  **Lưu ý (claim-lock):** `take` kiểm frontier nếu item còn `todo` (frontier = executing-stage items), nhưng `pick --id` không
  — `pick` mở cửa claim cho item đang ở `discovery`/`exploring`/`planning` cũng được (status chỉ là
  một trục độc lập từ stage, fsm.mjs; frontier-guard là một hard-check tại tầng verb, không phải luật FSM).
- **`fgos return <id> [--timeout <ms>]` (retired before 468c61e7a6)** — trả kết quả, KHÔNG BAO GIỜ tin
  lời người gọi: verb tự đo đủ ba điều kiện, mirror TRUNG THỰC contract
  `awaiting-approval` của chính runner — (a) working tree của host repo phải SẠCH
  (mọi việc đã commit, loại trừ `.fgos/` — store sống tự mutate bởi chính
  take/return/approve nên không bao giờ tính là bẩn), (b) HEAD phải tiến so `headAtTake` (tiến bộ THẬT,
  không phải commit rỗng hay chưa commit gì), (c) verb TỰ CHẠY `verify`
  thật của item (goal-check — cùng một hàm runner dùng, xem spec Runner)
  tại HEAD đó, ngay trong thư mục làm việc hiện hành. Thiếu (a) hoặc (b) →
  từ chối `validation` (mã 4), item giữ nguyên trạng thái hiệu lực `doing`, KHÔNG ghi sự kiện
  nào. Settlement (`settleClaim`) chuyển THẲNG từ `preClaimStatus` ghi trên claim sang `finalStatus`
  ngay trong cùng giao dịch: Verify xanh → `settleClaim` chuyển bền từ `preClaimStatus → awaiting-approval`
  (không qua trạng thái trung gian bền `doing`) + nửa THỰC TẾ của outcome + giải phóng claim file (KHÔNG
  sinh settlement ở đây — settlement thuộc cạnh `→done`, xem "Bài học lúc đóng" trên; nếu `finalStatus === preClaimStatus`,
  `settleClaim` chỉ ghi `work.attempt` mà không ghi `work.move` bền nào). Verify đỏ → `settleClaim`
  chuyển bền từ `preClaimStatus → blocked` (lý do `verify-fail`) + nửa thực tế + một bản ghi friction lớp `verification` —
  mirror đúng đường đỗ của runner.

`return` chỉ hoàn tất một `take`: một item có trạng thái hiệu lực `doing` nhưng KHÔNG mang
`claimRole` là `human`/`session` (nghĩa là claim của chính runner, hoặc một
claim di sản không role) bị `return` từ chối `validation` — cửa pull không
bao giờ đụng vào claim của runner.

### Branch Proposal Completion

Một item `blocked` mang một nhánh đề xuất còn sống (`fgw/<id>` — vd bị đỗ do
chạm trần chống-lặp, xem spec Runner RUL29 (cạnh awaiting-approval→blocked — gate duyệt gãy)) cũng đi qua CÙNG hai verb `take`/
`return` ở trên, không phải verb riêng — chỉ khác Ở NGUỒN được ghi lại:

- **`take`** trên một item `blocked` mang nhánh `fgw/<id>` sống: claim qua
  bản ghi runtime claim mang `preClaimStatus: 'blocked'`, trạng thái bền giữ `blocked`,
  trạng thái hiệu lực hiện `doing`, ghi **`branchHeadAtTake`**
  — HEAD của CHÍNH NHÁNH lúc take, KHÔNG phải HEAD của host repo — thay vì
  `headAtTake`. `branchHeadAtTake` là discriminator DUY NHẤT phân biệt một
  claim nguồn-nhánh với một claim main-based ở bước `return`; nguồn không
  được suy ra từ việc nhánh có tồn tại hay không tại thời điểm return (nhánh
  có thể tồn tại vì lý do khác, xem spec Runner "Cổng duyệt PR nội bộ" —
  phân loại nguồn `runner`/`pull`/`legacy` của cổng duyệt).
- Người commit thêm việc lên NHÁNH (không đụng cây làm việc chính của host
  repo).
- **`return`** kiểm `item.branchHeadAtTake` TRƯỚC ba điều kiện main-based ở
  trên — một claim nguồn-nhánh không mang `headAtTake` nên kiểm main trước
  sẽ từ chối oan. Đo: nhánh phải có commit MỚI kể từ `branchHeadAtTake`, và
  verify của item phải chạy XANH — nhưng chạy trong một **worktree tạm,
  DETACHED tại đúng SHA của nhánh** (không bao giờ checkout theo tên nhánh,
  không dùng cơ chế đòi-lại-worktree-mồ-côi của runner) — cây làm việc chính
  của người đứng KHÔNG BAO GIỜ bị đọc hay đụng tới, kể cả khi người đang
  đứng trên chính nhánh đó ở một worktree khác. Worktree tạm luôn được dọn
  sau khi đo xong, thành công hay thất bại như nhau. Sạch + xanh →
  `settleClaim` chuyển bền từ `preClaimStatus` (`blocked`) sang `awaiting-approval` mang **`branchHeadAtReturn`** (HEAD nhánh tại lúc đo) —
  **TUYỆT ĐỐI không ghi `headAtReturn`** (trộn hai marker cho `reviewDiff`
  của cổng duyệt một dải vô nghĩa). Không có commit mới, hoặc verify đỏ →
  từ chối rõ lý do (nguồn-nhánh: `verify-fail` + friction lớp
  `verification`), item giữ nguyên trạng thái hiệu lực `doing`, nhánh không đổi tip.
- Một đề xuất hoàn tất theo đường này đọc nguồn là `runner` ở cổng duyệt như
  bình thường (nhánh `fgw/<id>` còn sống) — không cần thay đổi cách phân
  loại nguồn của cổng duyệt.

## 8. Tool Registry

Subsections: Registry Projection And Registration Standard, Tool Registry Verbs.

Cập nhật 2026-11-14: registry công cụ chỉ còn MỘT đường hỏi. Verb `fgos tool` (đã gỡ trong bf1a44f8d)
(`register`, `remove`, `check`, `query`), mô-đun `tool-registry` và file overlay
cục bộ `.fgos/runtime/tool-status.local.json` đã gỡ; `fgos dispatch decide --for
<capability>` trả lời bằng một lần probe sống. Quyết định và lý do: spec
Seat Binding §15 (`docs/platform/seat-binding/spec.md`, mục 2026-11-14, câu trả
lời Q1 của chủ sở hữu). Hai mục con dưới đây ghi trạng thái hiện hành; nguồn gốc
distillery (tsk-1dj, `docs/distillery/deep-dives/tool-registry.md`) giữ làm lịch sử.

### Registry Projection And Registration Standard

Nguyên tắc ported từ repository-harness giữ nguyên: bất kỳ bước nào cần một
capability **hỏi** registry thay vì hardcode tên tool ("core consults
capabilities, never tools" — US-027). Registry không còn là một kho riêng:

- **Khai báo:** một tool là một entry `runner.executors.<id>` có `kind: tool` và
  `for: [<capability>, ...]`; MỌI phần tử của `for` đều phục vụ (một executor
  phục vụ nhiều capability). Tên capability được so sau khi chuẩn hóa kebab-case.
  `invocations` cho biết `command` hoặc `mcpTool` để gọi, và cách probe:
  `cli`/`binary` tìm trên PATH; `mcp`/`skill` quét `scanTarget` trên đĩa (hai
  kind này không nằm trên PATH), `stale` khi `meta.json` của chính tool có
  `lastCommit` lùi sau `HEAD`; không khai probe nào thì `unknown`.
- **Một người đọc:** `toolProvidersOf` (`src/runner/dispatch/tool-providers.mjs`) (retired; last at `85760c6f2`)
  là nơi duy nhất đọc `for` của executor và là lần probe duy nhất; `decide`, hàng
  doctor `tool-registry-configured` và cảnh báo của `executor-profile-warnings`
  đều hỏi nó. Hàng `doors` trong `packages/component-authority/model/` chặn đường thứ hai.
- **Trạng thái là sự thật về máy này, không được lưu:** `present`, `stale`,
  `missing`, `unknown` được tính lúc hỏi, không ghi file, không qua event-log.
  "Chưa từng probe" không còn tồn tại như một trạng thái riêng. Phân biệt cốt lõi
  của US-027 vẫn giữ: không có provider nào = `inactive` (vô hại); có khai báo mà
  probe ra missing/stale/unprobeable = `degraded` (gap thật).
- `prefer` trên một capability do tool phục vụ bị bỏ qua (tool không chạy qua
  Seat Binding); doctor cảnh báo `executor.<id>.tool-purpose-prefer-ignored.<cap>`.
- `register`/`remove` đã gỡ từ tsk-in1-1; sự kiện `tool.register`/`tool.remove` cũ
  trong lịch sử bị fold bỏ qua.

### Tool Registry Verbs

Không còn verb nào. `fgos tool <register|check|query|remove>` (bf1a44f8d) đã gỡ.

- **Hỏi:** `fgos dispatch decide --for <capability> --json`. Provider tốt nhất
  theo trạng thái sống (`present`, rồi `stale`, rồi `missing`/`unknown`) quyết
  định `mechanism`: `present` → `in-process` kèm `mcpTool` hoặc `command`;
  `stale` → `in-process` kèm `stale: true`; `missing`/`unknown`/không có tên để
  gọi → `unavailable` kèm `blockedReason` (mã `tool.missing`, `tool.unprobeable`,
  `tool.unnamed`). Câu trả lời liệt kê `providers` (tập provider, bổ sung lẫn nhau
  — không loại trừ). Đây cũng chính là câu trả lời một dispatch nhận.
- **Không ghi gì:** không file overlay, không sự kiện. File
  `.fgos/runtime/tool-status.local.json` cũ vô hại, không còn được đọc hay ghi, xóa được.
- **Side effects:** probe thật qua PATH hoặc đĩa — không mock; chi phí đo được
  tối đa 3,6 ms ở p95 mỗi lần `decide`.
- **Prose contract:** skill/AGENTS.md của một project muốn "hỏi trước khi làm X" tự
  chèn câu gọi `decide --for` vào đúng chỗ cần; KHÔNG có hook cấu trúc nào tự gọi hộ.

## 9. Behaviors And Operations

### Init Verb

- **Runs when:** người/agent gọi `fgos init` tại thư mục làm việc — bước đầu
  tiên trước khi bất kỳ verb nào khác dùng được kho work-state.
- **Blocked when:** `init` bị từ chối trong linked worktree; kết quả quét
  phát hiện harness không chặn `init` (per install-coexistence / f1715488).
- **What changes:** tạo `.fgos/` rỗng (nhật ký rỗng + bản chiếu rỗng) tại cwd
  nếu chưa có; quét READ-ONLY project tìm marker của harness agent khác đã có
  mặt (thư mục dấu ấn — `.claude/`, `.codex/`, `.cursor/` là tập khởi
  đầu, mở rộng được; khối của tool khác trong `AGENTS.md` do quét outside-text
  lo, không phải bước này); ghi kết quả phát hiện vào `.fgos/coexistence.json` (manifest v1:
  `territory` {data, worktrees {descriptor, resolved}, branches} +
  `detected_harnesses`), và in ra output những gì phát hiện được.
- Cộng thêm, phi-chặn: `init` còn tự kiểm project directory có phải một repo
  git với HEAD resolve được hay không (`git rev-parse --verify --quiet HEAD`,
  bọc try/catch fail-safe — git vắng mặt hay repo chưa có commit nào đều rơi
  cùng một nhánh, không phân biệt); khi KHÔNG resolve được, kết quả trả về
  mang thêm trường `gitHeadless: true` — một trường dữ liệu cộng-thêm trên
  phong bì `fgos.v1` sẵn có, không banner riêng, không đổi mã thoát, không
  chặn `init` (per D ecfd0d1a). Repo có ≥1 commit: không mang trường này
  (vắng mặt, không phải `false`) — hành vi/hình dạng output không đổi cho case
  đã có từ trước.
- **Side effects:** không ghi/sửa/xóa bất kỳ file nào thuộc harness khác —
  host không có `AGENTS.md` thì `init` bỏ qua bước đó, không tự tạo.
  Lỗi đọc một marker (vd `AGENTS.md` hỏng quyền) không chặn `init` — ghi nhận
  lỗi vào manifest, `init` vẫn thành công (fail-safe).
- **Afterwards:** re-init trên cùng project ghi lại manifest nhất quán
  (idempotent — không tích lũy/trùng lặp entry qua nhiều lần chạy). Doctrine
  đầy đủ (lãnh địa, một-nhạc-trưởng-mỗi-phiên, Known Gaps): `docs/platform/coexistence/spec.md#coexistence`.

### Add Verb

`add` không còn là cửa vào của câu chuyện public (đó là `submit`, per stage-intake) — vẫn hoạt động nguyên vẹn cho test/tooling nội bộ, đòi người
gọi điền đủ các cờ bắt buộc `--title`, `--description`, `--kind`, `--risk` và `--verify`; `--id` tùy chọn, khi vắng thì cửa mint Identity (`src/identity/identity-mint.mjs` (deleted in c59e306753))
sinh id `tsk-<10 base32>` ngẫu nhiên, không suy từ title, khác UX "nộp rồi đi" của `submit`. **Đã quyết (STR22, per work-item-verb-surface): giữ `add`
làm bề mặt nội bộ, không xóa** — bộ test hiện dùng `add` để tự điền id/field
trực tiếp trong nhiều file tiếp tục dùng nguyên trạng (ví dụ `test/cli/fgos-intake-7.test.mjs` (deleted before 468c61e7a6) và `test/e2e/pr-gate.test.mjs`); tài liệu/spec không giới thiệu
`add` như một cửa vào public ở bất kỳ đâu khác.

- **Blocked when:** thiếu trường bắt buộc, id sai dạng kebab-case, id trùng, dep trỏ id không tồn tại, `--domain` không khớp domain nào trong sổ đăng ký — tất cả trả phạm trù `validation` (mã 4), KHÔNG sự kiện nào được ghi.
- **What changes:** một sự kiện khai-item vào nhật ký, item xuất hiện trong bản chiếu ở `todo`.
  - **domain** — tùy chọn qua `--domain <tên>`; vắng mặt đọc ra `coding` (mặc
    định lazy). `add` KHÔNG truyền `--stage` — vắng mặt `stage` tự đọc ra
    stage thỏa bước Thực-thi của domain đó (per "Mô hình domain" trên), nên
    một item `add --domain synthetic` (domain chỉ có một stage, thỏa Thực-thi)
    sẵn sàng dispatch ngay, không cần qua context-discovery/chia-việc.
  - **acceptance** — tùy chọn qua `--acceptance '<json>'` (mảng `{text,evidence}`,
    Data Dictionary #24); giá trị hỏng dạng (không parse được, không phải
    mảng, một clause thiếu/rỗng `text`) bị chặn ở `validation` (mã 4) trước
    khi merge, cùng khuôn mọi trường khác của `add`; vắng cờ thì
    `item.acceptance` vắng mặt hoàn toàn, không mặc định mảng rỗng (RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done)).
- **Side effects:** không.
- **Afterwards:** người/agent thấy item trong `list`; clone khác thấy sau khi nhận commit chứa nhật ký.

### Submit Verb

- **Runs when:** người/agent gọi `fgos submit "<mô tả>" [--async|--unattended] [--domain <tên>] [--deps <id1,id2,...>] [--size <cỡ>] [--rigor <độ nghiêm>] [--kind <loại>] [--risk <mức>]` (retired before 468c61e7a6) —
  song song với `add`, không thay thế; dùng khi người submit không muốn/không
  thể tự điền các trường tách rời của `add`.
- **Blocked when:** thiếu mô tả (không truyền văn bản nào) — `validation` (mã
  4), KHÔNG sự kiện nào được ghi; `--deps` trỏ một id không tồn tại —
  `validation` (mã 4) qua ĐÚNG cửa kiểm `add` đã dùng, KHÔNG sự kiện nào được
  ghi. Không có điều kiện chặn nào khác — mọi mô tả không khớp từ khóa phân
  loại nào vẫn tạo item thành công (rơi về mặc định an toàn), đúng tinh thần
  "không bao giờ chặn vì không đoán được loại".
- **What changes:** một sự kiện khai-item (đúng loại `work.add` như `add`,
  không phải sự kiện mới) vào nhật ký. Các trường được suy tự động từ mô tả:
  - **title** — câu/dòng đầu tiên của mô tả, hoặc một đoạn cắt gọn nếu mô tả
    không có ranh giới câu tự nhiên.
  - **id** — lấy từ cửa mint Identity (`src/identity/identity-mint.mjs` (deleted in c59e306753)): `tsk-<10 base32>` (50 bit ngẫu nhiên), không suy từ title; id cũ giữ nguyên.
  - **size, kind, risk** — mặc định suy bằng cách đếm các từ khóa rủi ro/loại-việc
    xuất hiện trong mô tả (quy tắc cơ học, không dùng model/AI) — không khớp
    từ khóa nào thì `size`/`risk` về mặc định `standard`, `kind` về mặc định
    `task`. Ba cờ tùy chọn `--size`/`--kind`/`--risk` (str51-llm-assist-classify)
    GHI ĐÈ suy luận cơ học TỪNG TRƯỜNG MỘT khi có mặt — cờ nào vắng thì
    trường đó vẫn suy như cũ, không phụ thuộc các cờ khác có mặt hay không;
    `--rigor` tùy chọn, vắng cờ thì không khai `rigor`
    (per RUL60 (submit — cờ phân loại hiện hành) dưới). Luôn ghi đè được bằng một sửa (`edit`) sau đó dù trường
    đến từ suy luận hay từ cờ tường minh.
  - **verify** — một giá trị placeholder cố định, đánh dấu "chưa xác định" —
    một stage sau bổ sung proof thật.
  - **mode** — `sync` nếu không truyền cờ; `async` nếu truyền `--async` hoặc
    `--unattended` (hai cờ cùng nghĩa). Chỉ được GHI lại ở bước này, chưa có
    hành vi nào khác đi kèm — không có gì tự động đậu chờ người ở bước submit,
    kể cả với `--async`.
  - **deps** — tùy chọn qua `--deps <id1,id2,...>`, mirror HỆT cách `add` đã xử
    lý deps từ trước: mỗi id được kiểm tồn tại + kiểm chu trình qua ĐÚNG cửa
    ghi `addWork` mọi verb khác dùng, không cửa ghi mới; vắng cờ → `deps: []`,
    y hệt hành vi `submit` trước khi cờ này tồn tại (per str83-fgos-slash-commands / 757e5dd7).
  - item xuất hiện trong bản chiếu ở `todo` — y hệt `add`, ngay lập tức actionable
    nếu deps rỗng (mặc định của submit).
  - **domain** — tùy chọn qua `--domain <tên>`; vắng mặt đọc ra `coding`.
  - **acceptance** — tùy chọn qua `--acceptance '<json>'`, mirror HỆT `add`
    (Data Dictionary #24, RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done)): cùng kiểm hỏng-dạng, cùng khuôn vắng-cờ-là-
    vắng-mặt, không mặc định mảng rỗng.
  - **stage** — stage của domain đó thỏa bước Làm-rõ, nếu domain đó có (per
    "Mô hình domain" trên); với `coding` (mặc định/vắng mặt) là `discovery`,
    stage đầu chuỗi (xem "Giai đoạn Soi-rõ" dưới) — item từ `submit`
    KHÔNG BAO GIỜ xuất hiện trong `ready` cho tới khi context-discovery cho
    qua, dù deps đã rỗng. Một domain KHÔNG có stage nào thỏa bước Làm-rõ (vd
    `synthetic`) nhận stage đầu tiên trong danh sách khai của domain đó thay
    thế — bỏ qua context-discovery hoàn toàn (per R-domain-1 trên); `submit`
    cho một domain như vậy chưa có proof thật (`verify` vẫn là placeholder
    của `submit`, không ai điền lại) — dùng `add --domain <tên> --verify ...`
    cho một domain bỏ-qua-discovery thay vì `submit`.
- **Side effects:** không.
- **Afterwards:** kết quả in ra là work item vừa tạo, bọc trong phong bì máy-đọc
  (xem dưới); item xuất hiện trong `list` ngay (ở stage `discovery`); chỉ xuất
  hiện trong `ready` sau khi qua context-discovery VÀ phán chia-việc.

### Discover Verb

- **Runs when:** người/agent gọi
  `fgos discover <id> [--verdict clear|unclear] [--size <cỡ>] [--rigor <độ nghiêm>] [--kind <loại>] [--risk <mức>]` (retired before 468c61e7a6)
  — điểm gọi tay/phiên-sống (mode `sync`). Verb này phục vụ ĐÚNG hai stage đầu
  chuỗi (`discovery`, `exploring`); item ở stage lập-kế-hoạch dùng verb `plan`
  riêng bên dưới, KHÔNG dispatch chéo. Vòng tự hành cũng quét đúng hai stage
  này mỗi lượt chạy (xem spec Runner) — cùng hành vi, khác điểm gọi.
- **Blocked when:** item không tồn tại — `validation`; item đang ở stage mà
  verb này không phục vụ — báo rõ và chỉ sang verb đúng, không âm thầm làm
  việc khác. Người gọi tương tác KHÔNG cung cấp verdict cũng bị từ chối, trừ
  khi tín hiệu tin-cậy (artifact quyết định đã commit dưới `docsRef`) trả lời
  thay: engine không bao giờ tự đoán verdict hộ.
- **What changes:** một bản ghi discovery (xem trên); rồi HOẶC một sự kiện
  đổi-stage `discovery → planning` (verdict `clear`, kèm `verify` thật) hoặc
  `discovery → exploring` (verdict `unclear`) hoặc `exploring → planning`
  (đã chốt xong), HOẶC một sự kiện đổi-status sang `awaiting-human` (kèm câu
  hỏi) khi còn cần người quyết. Kèm theo, khi người gọi có truyền
  `--size`/`--rigor`/`--kind`/`--risk`: một bản vá phân loại lên chính item — đây là
  chỗ `size`/`rigor`/`kind`/`risk` được phán LẠI sau khi có bằng chứng, thay
  cho phân loại tạm mà `submit` gán lúc sinh hoặc bổ sung `rigor` chưa khai. Bốn cờ đều tùy chọn và
  độc lập từng trường.
- **Side effects:** không có lời gọi model nào từ bên trong verb. Phán-quan
  lồng bên trong đã rút — lập luận nằm ở người gọi, verb chỉ áp dụng verdict
  nhận được. Bản vá phân loại đi qua ĐÚNG một chốt chặn dùng chung với đường
  headless của runner: chỉ áp dụng khi cả kết cục lẫn verdict đều `clear`,
  nên một verdict `unclear` (hay một tranh chấp `verify` đang park) không bao
  giờ ghi phân loại; và một giá trị ngoài từ vựng của domain bị từ chối
  TRƯỚC khi verb ghi bất cứ thứ gì. Trước đây chỉ đường headless có hợp đồng
  dữ liệu này còn đường tương tác chỉ có prose ("skill tự nhớ gọi `fgos
  edit`") — hai đường nay dùng chung một cửa.
- **Afterwards:** verdict `clear` → item sang `planning` (chưa lọt `ready` —
  còn một giai đoạn nữa phải qua) với `verify` thật, không còn placeholder;
  verdict `unclear` → item sang `exploring`; cần người → item xuất hiện trong
  `list` ở `awaiting-human` kèm câu hỏi, y hệt mọi cổng chờ-người khác. Mọi
  nhánh chưa xong đều trả lời xong rồi gọi lại `discover` (hoặc để vòng tự
  hành tự quét) sẽ soi lại.

### Plan Verb

- **Runs when:** người/agent gọi
  `fgos plan <id> [--verdict pass-through|decompose|need-human] [--children <json>]` (retired before 468c61e7a6)
  — verb RIÊNG cho stage `planning` (và bí danh di sản `decompose`), tách bạch
  khỏi `discover` ở trên: một item đứng sai stage bị từ chối rõ lý do thay vì
  được dispatch nhầm phép phán. Vòng tự hành quét bước này NGAY SAU lượt quét
  soi-rõ và TRƯỚC khi giao việc thi công.
- **Blocked when:** item không tồn tại — `validation`; item không ở stage
  lập-kế-hoạch — chỉ sang `discover`. Verdict chia mà có bất kỳ con nào thiếu
  `verify` thật là verdict KHÔNG HỢP LỆ toàn bộ: không con nào được ghi, item
  ở nguyên trạng cho lượt sau (fail-safe, không bao giờ throw).
- **What changes:** HOẶC một sự kiện đổi-stage `planning → executing`
  (pass-through, hoặc sau khi sinh đủ con), HOẶC các sự kiện khai-con cộng sự
  kiện đổi-stage của gốc (verdict chia), HOẶC một sự kiện đổi-status sang
  `awaiting-human` mang đề xuất chia (cần người quyết), HOẶC không gì cả nếu
  verdict không hợp lệ (xem "Giai đoạn Lập-kế-hoạch" trên).
- **Side effects:** không có lời gọi model nào từ bên trong verb — cùng lý do
  với `discover` ở trên. Khi item tới `executing`, verb NHẢ luôn claim của
  item về `todo`: phiên nào cầm tiếp việc thi công phải claim lại qua cửa pull.
- **Afterwards:** pass-through hoặc chia xong → item/gốc sang `executing`,
  xuất hiện trong `ready` khi deps/lineage cũng đã mở; cần người quyết →
  `awaiting-human` mang đề xuất chia, trả lời xong thì phán lại từ đầu.

### Move Verb

- **Blocked when:** (a) cạnh chuyển không có trong bảng — `todo→doing`, `doing→delivered`, `doing→awaiting-approval`, `awaiting-approval→delivered`, `delivered→retrospective`, `retrospective→cleanup`, `cleanup→done`, `cleanup→blocked`, `blocked→delivered`, `awaiting-approval→todo` (bắt buộc lý do), `awaiting-approval→blocked` (bắt buộc lý do — per pr-lifecycle / 1359ab5e, cạnh gate duyệt gãy: merge conflict hoặc verify đỏ sau merge, xem spec Runner "Cổng duyệt PR nội bộ"), `todo/doing→blocked`, `blocked→todo/doing`, `blocked→awaiting-approval` (per fan-out-parallel — cạnh cơ học, KHÔNG bắt buộc lý do, dành riêng cho một lần đồng bộ-lại/catch-up sạch, xem spec Runner "Đồng bộ lại một việc đỗ (catch-up)"), `todo/doing→awaiting-human` (bắt buộc câu hỏi), `awaiting-human→todo` (bắt buộc câu trả lời) là toàn bộ cạnh hợp lệ — trả `precondition` (mã 2); (a2) cạnh từ-chối `awaiting-approval→todo` hoặc cạnh gate-gãy `awaiting-approval→blocked` thiếu/rỗng lý do, hoặc cạnh vào chờ thiếu/rỗng câu hỏi, hoặc cạnh rời chờ thiếu/rỗng câu trả lời — trả `validation` (mã 4); (b) trạng thái thực khác `--expect` — trả `conflict` (mã 3); (c) cờ thiếu giá trị hoặc rỗng (`--to` trống, `--expect ""`) — trả `validation` (mã 4), không bao giờ lọt sang phạm trù 2/3; (d) **`--to delivered` khi nhánh `fgw/<id>` tồn tại mà CHƯA reachable từ trunk** (per tsk-5dk — `git merge-base --is-ancestor`, đo trực tiếp trong `case 'move'`, không tái dùng đường suy-luận-từ-git của cleanup-harness) — trả `validation` (mã 4), TRỪ KHI cờ `--override-reason "<lý do>"` được truyền kèm giá trị không rỗng; item không có nhánh `fgw/<id>` (item pull/legacy, hoặc fixture trạng thái thuần) hoặc có nhánh nhưng ĐÃ reachable không bị chặn — xem Data Dictionary #28/#29. Bốn trường hợp trên KHÔNG ghi sự kiện nào.
- **What changes:** một sự kiện chuyển-trạng-thái (kèm from/to) vào nhật ký, rồi bản chiếu cập nhật — luôn theo thứ tự nhật-ký-trước, bản-chiếu-sau.
- **Side effects:** không, TRỪ đường override ở (d) — khi `--override-reason` cho phép một `--to delivered` vượt qua kiểm reachability, một bản ghi `decision` (kind `engine`) được ghi TRƯỚC sự kiện chuyển-trạng-thái, mang chính lý do đó làm `rationale` — luôn kiểm được sau này qua nhật ký quyết định của item, không âm thầm.
- **Afterwards:** `done` là cửa một chiều ra: item đã done thì mọi lần move tiếp theo đều bị `precondition`; nay chỉ tới được `done` qua đúng một cạnh `cleanup→done`, sau khi item đã đi hết chuỗi đuôi `delivered → retrospective → cleanup`. Item bị từ chối về `todo` mang lý do trong nhật ký, vào lại hàng chờ làm tiếp. Cạnh `awaiting-approval→todo` (reject) hoặc `awaiting-approval→blocked` (gate gãy) mang `reason`: giá trị MỚI NHẤT còn được fold thêm lên chính item (`item.reason`, Data Dictionary #18, latest-wins) — không chỉ nằm trong nhật ký sự kiện, để consumer sau (prompt worker, người đọc `list`) thấy lý do mới nhất mà không cần lục nhật ký (per worker-execution STR33 / 396d9d9e, xem spec Runner RUL23 (hợp đồng con — verify thật, không placeholder)). Cạnh `blocked→awaiting-approval` (per fan-out-parallel) là cạnh DUY NHẤT rời `blocked` không mang `reason` và không đi qua `doing` — dành riêng cho một lần đồng bộ-lại (catch-up) sạch, phân biệt với người chọn cầm việc qua cửa pull để tự làm-lại tay (`blocked→doing`, đi qua chống-lặp bình thường như mọi lần nhận việc khác); xem spec Runner "Đồng bộ lại một việc đỗ (catch-up)".

### Edit Verb

`edit` là cửa công khai để sửa đè các trường trên một item ĐÃ có sẵn — đóng
khoảng trống "luôn ghi đè được" mà `submit`'s phân loại cơ học (mechanical
classification) để lại (item vào qua `submit` không có cơ hội sửa lại field
đã phân loại sai). Ghi qua CÙNG một cửa ghi duy nhất (CTR002, `src/state/
store.mjs`) như `add`/`move` — không tạo cửa ghi thứ hai. Danh sách trường
được sửa (RỘNG): `title`, `kind`, `risk`, `verify`, `tier`, `refs`,
`deps`, `acceptance` (per str73-done-flip-cos-check — Data Dictionary #24,
RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done); ghi qua `JSON.parse`, không phải `parseListFlag` của `refs`/`deps`,
vì text clause có thể chứa dấu phẩy), `priority`, `intent` (per str7-str8-priority-intent —
Data Dictionary #25/#26; `--priority` ép kiểu số nguyên không âm, `--intent` ép
kiểu số nguyên bất kỳ dấu; truyền cờ KHÔNG kèm giá trị theo sau bị chặn tường
minh — không bao giờ âm thầm biến thành số nhờ ép kiểu boolean). Cố tình KHÔNG sửa được `id` (định danh bất biến), `status` (thuộc
`move`), `stage` (thuộc `moveStage` nội bộ, chưa có verb công khai), hay
`domain` — mỗi trường đó đã có cửa ghi riêng, gộp vào `edit` sẽ tạo cửa
ghi thứ hai cho cùng một trường.

- **Blocked when:** id không tồn tại — `validation` (mã 4); patch rỗng
  (không cờ `--<field>` nào được truyền) — `validation`; patch chứa một
  trường ngoài danh sách ở trên (kể cả cố tình truyền `id`/`status`/
  `stage`/`domain`) — `validation`, bị chặn TRƯỚC khi merge vào bản ghi; giá
  trị sau merge không qua được `validateWork` (vd `--tier` ngoài domain,
  `--deps` trỏ id không tồn tại, `--priority` âm) — `validation`; `--priority`/
  `--intent` truyền không kèm giá trị — `validation`, không bao giờ ghi `1`.
  Cả các trường hợp trên KHÔNG ghi sự kiện nào.
- **What changes:** một sự kiện `work.edit` mang patch (CHỈ những trường
  thật sự đổi, không phải toàn bộ bản ghi) vào nhật ký; bản chiếu gộp thêm
  (Object.assign) đúng những trường đó lên item — additive, không bao giờ
  ghi đè lại một sự kiện cũ (per RUL11 (tiến hóa schema)).
- **Side effects:** không.
- **Afterwards:** hai lần `edit` liên tiếp trên cùng item đều đọng lại —
  patch sau không xóa mất trường patch trước đã đổi (mỗi lần chỉ gộp đúng
  các key nó mang). Bỏ qua một cờ `--refs`/`--deps` giữ nguyên trường đó;
  truyền cờ với giá trị rỗng (`--refs ''`) XÓA trường về `[]` — hai trường
  hợp này phân biệt được, không lẫn vào nhau (cùng cơ chế `parseListFlag`
  `add` đã dùng). `edit --acceptance '<json>'` GHI ĐÈ TOÀN MẢNG mỗi lần
  (latest-wins), cùng ý nghĩa nhưng qua `JSON.parse` riêng — không có cơ chế
  sửa-từng-clause (RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done)). `edit` chạy được y hệt bất kể `status` hiện tại của item
  là gì — verb này không bao giờ tự đổi `status`. Không có cơ chế CAS/
  `--expect` ở slice này (mỗi `edit` đã là một sự kiện cộng thêm nên giá trị
  cũ luôn phục hồi được qua nhật ký, không như một ghi-đè thật trong kho có
  thể biến đổi).

### Decision Verb

- **Blocked when:** thiếu nội dung chữ — `validation`.
- **What changes:** một sự kiện quyết-định vào nhật ký; quyết định đọc được lại từ bản chiếu sau replay.

### Ask Verb

- **Runs when:** người/agent gọi `fgos ask <id> --text "..."` (retired before 468c61e7a6) để đậu một việc lại chờ người quyết.
- **Blocked when:** item không ở `todo`/`doing` (cạnh vào chờ không hợp lệ) — `precondition`; câu hỏi thiếu/rỗng — `validation`; trạng thái thực khác `--expect` — `conflict`. Không ghi sự kiện nào.
- **What changes:** một sự kiện chuyển-trạng-thái mang câu hỏi vào nhật ký; item sang `awaiting-human`, bản chiếu gộp câu hỏi vào bản ghi cổng của item (theo id).
- **Side effects:** không.
- **Afterwards:** `list` hiện item ở `awaiting-human` kèm câu hỏi; `ready` không còn liệt kê item; mọi việc khác vẫn chạy bình thường — cổng bất đồng bộ, không chặn tiến trình khác. Việc đậu vô thời hạn cho tới khi có người trả lời.

### Answer Verb

- **Runs when:** người gọi `fgos answer <id> --text "..."` (retired before 468c61e7a6) để trả lời câu hỏi của một việc đang chờ.
- **Blocked when:** item không ở `awaiting-human` (không có cạnh rời chờ từ trạng thái khác) — `precondition`; câu trả lời thiếu/rỗng — `validation`; trạng thái thực khác `--expect` — `conflict`. Không ghi sự kiện nào.
- **`--approve`:** đọc các câu hỏi gate đang chờ của item (`fgos gate show --work <id> --pending`) và grant từng câu qua human gate door (`gateGrantPendingOf`); trả `granted: [q-...]`, hoặc cảnh báo `no-pending-gate` khi không có câu nào chờ. Gọi từ một phiên agent bị từ chối `answer-not-owner`, không ghi gì. `--source` đi thẳng vào grant, nên chỉ `gateway:<caller>` được nhận khi có gate chờ.
- **What changes:** một sự kiện chuyển-trạng-thái mang câu trả lời vào nhật ký; item về durable status trước lúc `ask` đậu nó (`durableStatusAtAsk`, do cửa ghi tính từ status bền); log cũ thiếu trường này dùng `statusAtAsk`, thiếu cả hai mặc định `todo`, và mọi giá trị `doing` đều được clamp về `todo`. `putInAwaiting` đã settle và nhả claim lúc đậu, nên trả lời không phục hồi claim cũ. Bản chiếu gộp câu trả lời vào bản ghi cổng (cạnh câu hỏi đã có vẫn còn — cộng thêm, không đè).
- **Side effects:** không.
- **Afterwards:** item không resume về `doing`; trường hợp resume về `todo` xuất hiện trong `ready` khi deps, workflow step và lineage đủ điều kiện; một lần `take` sau đó lấy claim mới. Bản ghi cổng giữ cả câu hỏi lẫn câu trả lời để tra sau.

### Outcome Recording

- **Runs when:** không qua verb CLI riêng — được ghi từ bên trong vòng tự hành (spec Runner): nửa dự đoán ngay khi item được nhận việc; nửa thực tế khi item tới trạng thái cuối, CẢ khi thành công lẫn khi thất bại.
- **Blocked when:** thiếu id — `validation`.
- **What changes:** một sự kiện outcome vào nhật ký cho MỖI nửa (hai sự kiện riêng biệt, cùng id, đến ở hai thời điểm khác nhau); bản chiếu gộp hai nửa theo id — nửa đến sau CỘNG THÊM vào nửa đã có, không bao giờ đè mất.
- **Side effects:** không.
- **Afterwards:** `fgos check` (đã gỡ trong c36f8d746) đọc được cả hai nửa cho item đó ngay khi chúng tồn tại; item chưa từng chạy hoàn toàn không xuất hiện trong `check`.

### Check Verb

- **Runs when:** người/agent gọi `fgos check [id]` (đã gỡ trong c36f8d746).
- **Blocked when:** nhật ký hỏng → `corrupt-log`. Không bao giờ ghi gì — đọc thuần, cùng họ với `list`/`ready`.
- **What changes:** không gì.
- **Afterwards:** truyền id → in đúng một khối cho item đó, mỗi nửa (dự đoán/thực tế) in giá trị thật nếu đã có, hoặc thông báo "chưa có dữ liệu" nếu nửa đó chưa tới; không truyền id → in một khối cho mỗi item ĐANG có ít nhất một nửa outcome; kho/log không mang bản ghi outcome nào → in đúng một dòng "chưa có dữ liệu" — thành công, không phải lỗi.

### Docs Index Verb

- **Runs when:** người/agent gọi `fgos docs-index`.
- **Blocked when:** không có điều kiện chặn riêng — verb đọc-thuần với trạng thái item (quyền `read`): nó đọc bản chiếu outcome để truy ngược linkage và đọc cây tài liệu trên đĩa; nhật ký hỏng thì tầng đọc chung báo `corrupt-log` như mọi bên đọc. Không bao giờ ghi sự kiện, không đổi trạng thái item, không sửa tài liệu nào.
- **What changes:** ghi/ghi-đè đúng một tệp manifest `docs/enduser-docs-index.json` — một artifact dẫn xuất, không phải sự kiện hay bản chiếu trạng thái.
- **Afterwards:** manifest liệt kê mỗi tài liệu người-dùng-cuối tìm thấy dưới các thư mục quadrant, kèm linkage ngược về capture đã sinh nó (hoặc `null` cho tài liệu di sản chưa có linkage). Cơ chế đầy đủ (hình dạng manifest, ánh xạ quadrant→mục-đích/đối-tượng, cách truy linkage, tính idempotent, dung sai thư mục quadrant vắng) đặc tả ở area **`enduser-docs-index`** — bề mặt CLI sống ở đây (cửa lệnh `fgos` một cửa), hành vi chi tiết sống ở spec area đó, cùng khuôn `review`/`approve` trỏ sang spec Runner.

### Rollup Verb

- **Runs when:** người/agent gọi `fgos rollup <id>` (retired before 468c61e7a6) để hỏi "việc tôi nộp tới đâu rồi" cho một item gốc (per stage-clarify / STR24).
- **Blocked when:** thiếu id — `validation`; id không tồn tại trong bản chiếu — `validation`, cùng khuôn `requireField`/not-found với `review`/`approve`. Không bao giờ ghi gì — đọc thuần, cùng họ với `check`/`list`/`ready`.
- **What changes:** không gì.
- **Afterwards:** in item gốc (title + status), rồi đếm con TRỰC TIẾP (qua `parent`, dựng từ STR16 decompose) đã `done` trên tổng số con (`k/n done`), rồi liệt kê từng con kèm status riêng của nó; item gốc không có con nào vẫn in `0/0 done` cộng một ghi chú rõ ràng "không có con" — không throw, không coi là lỗi.

### Triage Verb

- **Runs when:** người/agent gọi `fgos triage` (retired before 468c61e7a6) để hỏi "việc nào nổi lên chú ý" — cửa 2 của triage, phân biệt với STR14 intake-triage (cửa 1, phân loại rủi ro/lane lúc submit) — per deep-dive work-item-management.md, STR21.
- **Blocked when:** nhật ký hỏng → `corrupt-log`. Không bao giờ ghi gì — đọc thuần, cùng họ với `rollup`/`check`/`list`/`ready`.
- **What changes:** không gì.
- **Afterwards:** in mọi item CHƯA `done`, xếp hạng theo `blocks` — số item khác CŨNG CHƯA `done` đang liệt kê id đó trong `deps` — giảm dần, tie-break id tăng dần; item `done` không bao giờ xuất hiện trong danh sách VÀ không bao giờ được đếm vào `blocks` của item khác (một dep đã `done` không còn "chặn" ai); backlog rỗng hoặc mọi item đã `done` → một dòng thông báo rõ ràng, không throw. `blocks` là một proxy tác động (fan-out chặn), KHÔNG phải trường `priority` trên schema (đó là phạm vi STR7/STR8, còn `awaiting-approval`) — một derive thuần trên `deps` sẵn có, cùng tinh thần với `frontier.mjs`'s derive trên `parent`.

### Take Verb

- **Runs when:** một tác nhân ngoài runner gọi `fgos take [--id <id>] [--role human|session]` (retired before 468c61e7a6).
- **Blocked when:** `--role` khác `human`/`session` — `validation`; không truyền `--id` và frontier rỗng — `validation`; `--id` truyền một id không tồn tại — `validation`; `--id` truyền một item còn `todo` nhưng CHƯA nằm trong frontier (stage/deps/lineage chưa mở) — `validation`, thông điệp nói rõ "take chỉ mở đúng tập runner dispatch-được"; `--id` truyền một item đã bị cầm/đỗ/kẹt — rơi thẳng xuống CAS của pre-claim status, báo `conflict` thật (mã 3). Mọi nhánh chặn KHÔNG ghi sự kiện nào.
- **What changes:** Tạo một bản ghi runtime claim (`.fgos/runtime/claims/<id>.json`) lưu `role` (`human`), `headAtTake` (Data Dictionary #14/#15), `preClaimStatus` (`todo` hoặc `blocked`), `preClaimRevision`. Mọi claim mới KHÔNG BAO GIỜ ghi bền giá trị `doing` vào nhật ký sự kiện (*new claims do not durably write into doing*); trạng thái bền giữ nguyên pre-claim, trạng thái hiệu lực hiển thị `doing` qua lớp phủ runtime (`buildEffectiveView`). Một sự kiện outcome nửa DỰ ĐOÁN (tier/số dep/số lần nhận trước đó) được ghi cho cùng item — đối xứng claim của runner (xem spec Runner).
- **Side effects:** không.
- **Afterwards:** item hiển thị trạng thái hiệu lực `doing`, biến mất khỏi frontier (giống mọi claim khác); `fgos check` (đã gỡ trong c36f8d746) đọc được nửa dự đoán ngay; item chờ một `fgos return` để tới kết cục.

### Pick Verb

- **Runs when:** một tác nhân ngoài runner gọi `fgos pick [id]` (retired before 468c61e7a6) — cùng cửa pull với `take`/`return`, nhưng gộp thêm bước dựng workspace trong MỘT lệnh.
- **Blocked when:** không truyền `id` và frontier rỗng — `validation` (no-id mở frontier-head như `take`); `id` truyền một id không tồn tại — `validation`; `id` truyền một item đã bị cầm/đỗ/kẹt — rơi thẳng xuống CAS của pre-claim status, báo `conflict` thật (mã 3) — HỆT `take`, không có cờ `--role` (role LUÔN `session`, không đọc/chấp nhận cờ đó). **Khác `take`: explicit `--id` không kiểm frontier** (claim-lock §3a) — `pick` nên cầm item ở BẤT KỲ stage nào nếu còn `status: 'todo'` (item đang ở `discovery`/`exploring`/`planning` đều được), miễn status chưa thay (CAS trong `moveWork` là guard thật).
- **What changes:** Tạo một bản ghi runtime claim (`.fgos/runtime/claims/<id>.json`) lưu `role: 'session'` + `headAtTake` (hoặc `branchHeadAtTake` cho đường nguồn-nhánh), `preClaimStatus`, `preClaimRevision`. Mọi claim mới KHÔNG BAO GIỜ ghi bền giá trị `doing` vào nhật ký (*new claims do not durably write into doing*); trạng thái bền giữ pre-claim, trạng thái hiệu lực hiển thị `doing`. Một sự kiện outcome nửa DỰ ĐOÁN được ghi cho cùng item, HỆT `take`. NGAY SAU claim thành công, một worktree + nhánh `fgw/<id>` được dựng (hoặc tái dùng nếu đã sống) qua CHÍNH `createWorktree` vòng tự hành dùng — không đường dựng workspace riêng.
- **Side effects:** nếu dựng workspace thất bại SAU KHI claim đã thành công, lỗi đó lộ ra nguyên vẹn cho người gọi — claim KHÔNG bao giờ bị âm thầm hoàn tác (không rollback tự động); item ở lại trạng thái hiệu lực `doing`, không worktree.
- **Afterwards:** người/phiên thấy item vừa claim VÀ đường dẫn worktree + tên nhánh của nó; item biến mất khỏi frontier như mọi claim khác; item chờ một `fgos return` (retired before 468c61e7a6) để tới kết cục — HỆT vòng đời của một claim qua `take` (per str83-fgos-slash-commands / 757e5dd7).

### Return Verb

- **Runs when:** người/phiên đang cầm một item qua `take` gọi `fgos return <id> [--timeout <ms>]` (retired before 468c61e7a6).
- **Blocked when:** item không tồn tại — `validation`; item không mang trạng thái hiệu lực `doing` — `validation`; item mang trạng thái hiệu lực `doing` nhưng `claimRole` không phải `human`/`session` (claim của runner) — `validation`, `return` chỉ hoàn tất một `take`; item thiếu `headAtTake` (claim di sản/không qua `take`) — `validation`; working tree host repo KHÔNG sạch (loại trừ `.fgos/` — store sống tự mutate bởi chính `return`, không bao giờ tính là bẩn) — `validation`; HEAD chưa tiến so `headAtTake` — `validation`; `--timeout` không phải số dương — `validation`. KHÔNG có nhánh chặn nào ghi sự kiện.
- **What changes:** verb TỰ CHẠY `verify` thật của item (goal-check) tại HEAD hiện hành, trong thư mục làm việc hiện hành — không bao giờ tin lời người gọi. Verify xanh: `settleClaim` chuyển bền trực tiếp từ `preClaimStatus → awaiting-approval` (mang thêm `headAtReturn`, Data Dictionary #16, per pr-lifecycle / 1359ab5e), giải phóng claim file, cộng một sự kiện outcome nửa THỰC TẾ (kết cục `awaiting-approval`, đạt goal-check, số commit kể từ `headAtTake`). Verify đỏ: `settleClaim` chuyển bền từ `preClaimStatus → blocked` (lý do `verify-fail`), giải phóng claim file, cộng nửa thực tế (kết cục `blocked`, không đạt), cộng một bản ghi friction lớp `verification`.
- **Side effects:** một tiến trình con chạy `verify` của item (shell, trong `cwd` hiện hành).
- **Afterwards:** verify xanh → item ở `awaiting-approval` mang `headAtReturn`, chờ người duyệt qua cổng `review`/`approve`/`reject` như mọi đề xuất khác (xem spec Runner "Cổng duyệt PR nội bộ" — dải `headAtTake→headAtReturn` là nguồn diff của một đề xuất pull-door) — KHÔNG sinh settlement ở bước này (settlement thuộc cạnh `→done`); verify đỏ → item ở `blocked`, mang một bản ghi friction verification, đi lại đường `blocked → todo` thường như mọi item đỗ khác.

### Rebuild Verb

- **Runs when:** người/agent gọi, đặc biệt khi bản chiếu mất hoặc nghi lệch so với nhật ký.
- **What changes:** mọi bản chiếu của consumer đã đăng ký (Work: `.fgos/cache/state.json`) được dựng lại từ sự kiện trong Store (database của clone, lịch sử legacy trong đó) và thay cache nguyên tử — kết quả giống hệt bản chiếu trước đó khi lịch sử không đổi. Trạng thái giữ sẵn trong Store hỏng hay thiếu thì lần đọc gặp nó tự fold lại (D-ADR0105 (events in the Store are the truth), [Store spec §9](../store/spec.md#9-order-missing-events-kept-state)). Cache mất hoặc lệch phiên bản không cần rebuild tay.
- **On failure:** kho hỏng hoặc đọc sai thứ tự (`store-integrity`, `store-order-cycle`) → báo `corrupt-log` (mã 5), không tự sửa, không nuốt. Database hỏng hoặc mất: [Store spec §15](../store/spec.md#15-lost-or-damaged-files).

### List And Ready Verbs

- **Blocked when:** nhật ký hỏng → `corrupt-log` (mã 5). Đọc không bao giờ ghi gì — chạy bao nhiêu lần nhật ký cũng không đổi một byte (có test so byte khóa).
- **ready:** trả danh sách việc sẵn-sàng dẫn xuất từ trạng thái (`todo` + mọi dep đã ngã-ngũ thật, tức từ `delivered` trở đi hoặc đã hủy + đang ở stage `executing` + không còn hậu duệ dang dở qua `parent`; dep đang `awaiting-approval`/`doing`/`blocked`/`awaiting-human` KHÔNG mở việc phụ thuộc), thứ tự đúng thứ tự khai việc; kho chưa khởi tạo → danh sách rỗng, thành công. Đầu ra máy-đọc-được. Item `awaiting-human` không lọt vào tập này vì chỉ trạng thái `todo` mới sẵn-sàng — cổng chờ-người được loại "miễn phí" bởi chính bộ lọc trạng thái, và một item có dep đang chờ-người cũng không được mở. Item còn ở stage `discovery`/`exploring`/`planning` cũng không lọt vào tập này dù status là `todo` — "sẵn sàng" nghĩa là đã qua cả context-discovery lẫn chia-việc, không chỉ đã hết dep. Một item gốc còn hậu duệ dang dở cũng không lọt vào tập này dù bản thân nó `todo`+`executing` — lineage (`parent`) là một chiều lọc riêng, tách khỏi `deps`.
- **Thứ tự sẵn-sàng là một HỢP ĐỒNG CÓ VERSION (STR43 S4, nâng lên v2 bởi str7-str8-priority-intent).** Thứ tự `ready` trả về là hợp đồng phân-thứ-tự có tên, có số phiên bản — v2 hiện hành: khóa 1 `priority` ASC (Data Dictionary #25, vắng mặt xếp cuối) → khóa 2 `intent` DESC (Data Dictionary #26, vắng mặt xếp cuối) → khóa 3 (tie-break) FIFO theo thứ tự khai việc, chính là toàn bộ khóa của v1. Đây là bề mặt DUY NHẤT quyết định thứ tự cầm-giao việc; sort ổn định (`Array.prototype.sort`) nên một view mà không item nào mang `priority`/`intent` cho kết quả BYTE-GIỐNG-HỆT v1 — v2 không đổi hành vi của bất kỳ nhật ký nào chưa từng dùng hai trường mới. **Từ 2026-12-20 (plan 261220-2125-one-value-order):** `ready` v2 được thay bằng thứ tự giá trị duy nhất (owner lens) của `fgos backlog query ready|order`; khóa `created` và khóa priority P1-P3 không còn.

### Graph Verb

Một verb đọc-thuần trả **metrics CƠ HỌC** của đồ thị công việc, fold từ nhật ký, qua envelope CTR001. Không bao giờ ghi, không bao giờ gọi model — chỉ tính SỰ THẬT đồ thị cho một bên đọc (picker STR7, planner-brain STR8) dùng làm đầu vào, thay vì tự suy lại topology (stance RUL42 (runner spec — picker cơ học vĩnh viễn, trí tuệ vào hệ qua field trên item)). Mọi số liệu deterministic (cùng nhật ký → cùng kết quả → `data_hash` ổn định).

- **Connected-components (mấy mũi song song độc lập):** nhóm các item liên kết qua BẤT KỲ cạnh phụ-thuộc hoặc lineage nào (coi vô hướng) thành từng thành phần. Hai item ở hai thành phần khác nhau không chia sẻ dep/lineage → làm song song hoàn toàn được. Item không cạnh nào là một thành phần đơn.
- **Critical path (đường tới hạn / độ sâu):** chuỗi phụ-thuộc DÀI NHẤT trong đồ thị `deps` (bảo đảm phi-chu-trình ở cửa ghi) — độ dài là số bước tuần tự tối thiểu trước khi item sâu nhất khởi động được.
- **Stale-blocked (chuỗi kẹt):** các item `todo`/`blocked` còn ≥1 dep chưa `done` (kể cả một dep KHÔNG tồn tại — kẹt vĩnh viễn), kèm danh sách dep đang chặn. Item đã sẵn-sàng (mọi dep done) không liệt kê.
- **Greedy top-k-unblock (nên làm gì tiếp):** xếp hạng tham-lam dưới-mô-đun các item chưa `done` theo lượng công việc hoàn thành nó sẽ MỞ KHÓA — mỗi lượt chọn item phủ được nhiều hậu-duệ-chưa-done MỚI nhất; báo cả tổng hậu duệ (`unblocks`) lẫn phần mở mới biên (`newlyUnblocks`).
- **What-if (hoàn thành X → mở khóa gì):** `graph --what-if <id>` trả riêng tác động của một item: tổng hậu-duệ-chưa-done transitive + `newlyReady` (các item phụ thuộc trực-tiếp mà MỌI dep KHÁC đã `done` → hoàn thành X làm chúng thỏa-dep). Là sự thật phụ-thuộc, KHÔNG phải đủ-điều-kiện-frontier (không xét stage/lineage).
- **Frame (computed/skipped + revision):** mỗi payload metrics kèm một `frame` — `revision` (dấu vân tay view deterministic, S3) để một bên đọc cache theo revision và bỏ qua tính lại khi không đổi; `computed[]`/`skipped[]` nêu metric nào đã chạy: greedy `topUnblock` (metric duy nhất siêu-tuyến-tính) bị BỎ QUA trên đồ thị lớn (quá `maxNodesForGreedy`), giữ đọc luôn có biên.
- **Blocked when:** như mọi đọc — nhật ký hỏng → `corrupt-log` (mã 5); không bao giờ ghi một byte.
- Chỉ các id thật (có trong view) được nhóm/tính — một cạnh trỏ tới id không tồn tại (dangling parent/dep) không bao giờ tạo nút ma.
- **Đầu ra time-relative:** `graph`/`what-if`/components/critical-path là deterministic; chỉ advisory `stale` (dưới) mang thời-gian-thực nên `data_hash` của nó đổi theo thời gian đã trôi — đúng bản chất "kẹt bao lâu rồi".

### Stale Verb

`stale` phân loại các item đang `doing` là kẹt-hay-không theo NGƯỠNG-THEO-CHỦ, gợi ý — không bao giờ hành động:

- **Ngưỡng theo chủ (người ≫ agent):** claim của `runner` là claim AGENT (ân hạn ngắn, mặc định 15 phút); claim của `human`/`session`/khác là claim NGƯỜI (ân hạn dài, mặc định 24 giờ). Cùng một tuổi claim có thể kẹt với agent mà chưa kẹt với người. Ngưỡng ghi đè được.
- Chỉ liệt kê item kẹt, kèm `ageMs`/`thresholdMs`/`suggestion`. **Gợi ý không bao giờ mô tả thu-hồi tự-động** — đúng luật đã khóa: reap của runner chỉ thu hồi claim của CHÍNH nó khi crash, không bao giờ thu hồi claim của một người. Đây là bên cố-vấn: phân loại + gợi ý, người quyết.
- Item không tìm được thời-điểm-claim bị bỏ qua (không bao giờ tuổi NaN).

### Conflicts Verb

`conflicts` tìm rủi ro đụng-độ-file giữa các item CÓ THỂ giao SONG SONG. Tập ứng viên là frontier (`ready` = item giao được ngay bây giờ), nên mỗi xung đột là thật: một runner song song có thể nhặt cả hai cùng lúc.

- Mỗi item có thể khai một **`footprint`** — danh sách đường-dẫn file nó dự kiến chạm (`add --footprint a,b`). Trường phụ TÙY CHỌN, cưỡi SCHEMA_VERSION lúc bằng 2 tại thời điểm nó được thêm vào (SCHEMA_VERSION hiện hành nay là 3, per str46-io-contract), vắng-khi-không-khai; là nội dung cụ thể cho hai trường CTR003 có-tên-mà-rỗng (`forbidden_paths`/`required_outputs`). Không vào cycle-check/frontier; footprint còn chặn đề xuất chia có overlap bằng cổng `awaiting-human`, xếp các item xung đột vào wave khác nhau trong `computeSchedule`, và cung cấp tín hiệu cho `mergeReadiness`.
- Mỗi cặp ready chia sẻ ≥1 đường-dẫn footprint được nêu kèm đường-dẫn chung + **lựa chọn giải quyết** `sequence`/`hoist`/`re-slice`. Bên cố-vấn CHỈ gợi ý — không bao giờ tự re-slice hay sửa deps. Item không khai footprint không bao giờ xung đột.

## Bố cục dữ liệu, thứ tự và xung đột (sau cutover Store)

**Bố cục.** Sự thật và bản dẫn xuất nằm ở chỗ khác nhau, và không có cái nào trong số `.fgos/events.jsonl`, `.fgos/events/`, `.fgos/state.json`, `.fgos/events.lock` còn tồn tại:

| Thứ | Nằm ở đâu | Vai trò |
|---|---|---|
| Sự kiện đã ack (D-ADR0105 (events in the Store are the truth)) | database `store.db` dưới `<git-common-dir>/fgos/events`, sổ `project:work-item` (sổ `project` cho các bản phát hành cũ) | sự thật, mỗi clone |
| Sự kiện đã đưa lên git | `refs/fgos/events/<machine-id>` (mỗi máy một ref; máy khác nhận qua đường ghép máy hoặc `fgos store sync`) | chỗ ghi bền, chia sẻ |
| Lịch sử trước cutover | `refs/fgos/legacy` (import một lần, giữ nguyên tên file để giữ thứ tự cũ `(ts, file, seq)`) | sự thật, chỉ đọc |
| Fence | file tracked `.fgos/events` do `events migrate` cài | chặn binary cũ và file nhật ký tái xuất hiện (`store-legacy-layout`) |
| Bản chiếu Work | `.fgos/cache/state.json` (mang `revision`, `viewSchemaVersion`, `cursor`) | dẫn xuất, gitignored, dựng lại từ zero được |
| Checkpoint lịch sử | `.fgos/cache/event-history.json` | cache, để một tiến trình mới chỉ đọc phần niêm phong thêm sau đó |

Bản chiếu Work và checkpoint lịch sử không còn người ghi từ harden 5m (mục 1a). Một repo chưa migrate vẫn đọc được lịch sử legacy nhưng từ chối ghi và chỉ lệnh `events migrate` (`store-migration-required`; doctor `store-legacy-layout`).

**`seq` không phải thứ tự toàn cục.** `seq` của một sự kiện là vị trí của nó trong cặp (`origin`, `stream`) của clone đã ghi; danh tính một sự kiện là `h`, cộng `origin` cho vị trí trong stream. Thứ tự áp dụng giữa các máy do thuật toán thứ tự của Store quyết định (đồ thị nhân quả theo `seen`, không theo `seq` hay đồng hồ; spec Store §9). Hệ quả: `{id, from, to, seq}` mà verb ghi trả về là vị trí trong stream của máy đó, và không consumer nào được sắp hay khử trùng theo `seq` đứng một mình.

**Xung đột đã ghi.** Mỗi sự kiện Work mang điều kiện tiên quyết ghi lúc quyết định (item phải tồn tại; sự kiện đổi trạng thái còn mang `expectedStatus`; trần worker mang `capacity`). Khi fold thấy điều kiện không còn đúng, có hai trường hợp:

- Người ghi đã thấy mọi sự kiện đứng trước nó: thất bại là lỗi cục bộ, fold dừng với `work-replay-precondition`, không ghi gì.
- Người ghi chưa thấy một sự kiện của máy khác mà nay xếp trước nó: sự kiện bị ghi vào `view.conflicts` (`{h, id, origin, reason, against}`, `reason` ∈ `existence`, `expected-status`, `capacity`) và KHÔNG áp dụng — giống hệt trên mọi clone. Nó đã được ack ở máy của nó nhưng chưa từng có hiệu lực, nên không phải bản ghi bền: tra cứu idempotence của Land và lượt giải phóng candidate chỉ đọc các sự kiện đã áp dụng.

**Không có verb giải quyết xung đột** (quyết định chủ sở hữu 2026-10-22). Người thấy chúng ở `fgos show <id>` (retired before 468c61e7a6) (khóa `conflicts`: các xung đột ghi cho item đó) và ở doctor `work-recorded-conflicts` (cảnh báo, không bao giờ fail; nêu số xung đột và id các item) rồi làm lại thay đổi định làm bằng các verb Work sẵn có. Một verb `resolve` nằm trong danh sách tính năng đề xuất cho chủ sở hữu, chưa lên lịch.

## 10. Actors And Access

| Capability | Người vận hành | Agent trong repo | Clone/máy khác |
|---|---|---|---|
| Mọi thao tác ghi (init/add/move/decision/ask/answer) | ✓ qua cửa lệnh duy nhất | ✓ qua cửa lệnh duy nhất | — (nhận qua commit) |
| Trả lời một cổng chờ-người (answer) | ✓ — người là bên quyết | ✓ về mặt cơ chế (cùng cửa lệnh); ai được phép trả lời cổng nào chưa phân quyền | — |
| Đọc (list) / rebuild | ✓ | ✓ | ✓ sau khi clone/pull |
| Ghi thẳng vào nhật ký hay bản chiếu không qua cửa | — cấm | — cấm | — cấm |

## 11. Business Rules

- **RUL1 (sự thật duy nhất là nhật ký sự kiện append-only, bản chiếu chỉ là dẫn xuất).** Sự thật duy nhất là nhật ký sự kiện append-only, được commit; bản chiếu là dẫn xuất dựng lại được từ zero — không bao giờ là truth (per 451ca088; luật nền L3).
- **RUL2 (mọi mutation đi qua đúng một cửa ghi).** Mọi mutation đi qua đúng MỘT cửa; mỗi mutation để lại đúng một sự kiện.
- **RUL3 (thứ tự ghi bất biến: sự kiện vào nhật ký trước, bản chiếu cập nhật sau).** Thứ tự ghi bất biến: sự kiện vào nhật ký TRƯỚC, bản chiếu cập nhật SAU; bản chiếu lệch thì rebuild là đường phục hồi.
- **RUL4 (chuyển trạng thái chỉ theo bảng cạnh tường minh, done terminal).** Chuyển trạng thái chỉ theo bảng cạnh tường minh; `done` terminal, không lối ra (per fd17309a; mở rộng per phase-2-routing / feed7428). `done` nay có ĐÚNG MỘT lối vào — `cleanup→done` — tới được sau một chuỗi tuần tự `delivered → retrospective → cleanup`. Hai lối vào cũ (`doing→done` thao tác tay, `awaiting-approval→done` duyệt đề xuất) KHÔNG còn tồn tại: chúng nay dừng ở `delivered`, và điều kiện "phải đi qua bước tổng hợp trước khi đóng" không còn được cưỡng chế bằng một gate gắn ở cửa `done` nữa mà bằng chính hình dạng tuần tự của chuỗi đuôi — không có đường vòng nào để lách qua `retrospective`.
- **RUL5 (ghi có kỳ vọng: trạng thái thực khác kỳ vọng thì từ chối, không ghi đè mù).** Ghi có kỳ vọng: trạng thái thực khác kỳ vọng → từ chối, không ghi đè mù.
- **RUL6 (consumer rẽ nhánh theo mã thoát phạm trù, không bao giờ theo thông điệp).** Consumer rẽ nhánh theo mã thoát phạm trù, không bao giờ theo thông điệp (per luật L4 / 14ebeea9).
- **RUL7 (schema item mang đủ chất liệu trả lời sáu câu hỏi harness).** Schema item mang đủ chất liệu trả lời sáu câu hỏi harness: refs (đọc gì/contract), kind (loại), risk (rủi ro), verify (proof), learn (bài học) (per luật L5).
- **RUL8 (deps phải trỏ id tồn tại, cấm tự trỏ).** Deps phải trỏ id tồn tại, cấm tự trỏ; một loại item duy nhất, không cấp bậc entity.
- **RUL9 (tầng này quản việc của chính forgent, chưa generic hóa cho consumer khác).** Tầng này quản việc của chính forgent; không generic hóa cho consumer khác khi chưa tới lượt (per 9ac6ca50).
- **RUL10 (tiền đề có ngưỡng).** Một người ghi tại một thời điểm; khi nhiều agent ghi đồng thời thành tải chính, mở lại thiết kế store theo ngưỡng đã ghi trong luật L3 (per ae461c8b; ngưỡng này đã chạm và store được thiết kế lại theo D-ADR0055 (nhật ký sự kiện là changeset niêm phong trên ref mỗi máy) ngày 2026-10-17, docs/platform/store/spec.md; bố cục `events.jsonl` tracked của D-ADR0003 (bố cục dữ liệu events.jsonl tracked) bị thay khi cutover). **Bổ chú (fgos-multi-session-checkout Epic 3 / STR35):** cửa ghi sự kiện `appendEvent` nay tự khóa liên-tiến-trình bằng một `.fgos/events.lock` riêng (chính sách CHẶN-có-timeout — thử lại với backoff cho tới khi thắng hoặc hết giờ, mirror `acquireSessionsLock` chứ KHÔNG phải lối lùi-không-chặn của `acquireRunnerLock`; một thể hiện thứ ba độc lập của cùng primitive wx-atomic-create + gặt-pid-chết, không đụng `runner.lock`/`sessions.lock`). Nhờ đó hai tiến trình `fgos` chạy song song không còn cùng đọc một `seq` cuối rồi cùng ghi `seq+1` — đua trùng-seq trên nhật ký append-only (đã xác nhận bằng spike) bị đóng NGAY TẠI append. Hết timeout khi giành khóa → phạm trù lỗi MỚI `lock-timeout` (tách bạch `corrupt-log`/`validation`: nghĩa là "đang có người ghi, thử lại cả thao tác", không phải hỏng dữ liệu). **Bổ chú 2 (store-atomic-rmw):** dư lượng trên — khóa chỉ đóng đua tại chính append, không đóng đua đọc-sửa-ghi cấp cao ở `store.mjs` — nay ĐÃ ĐÓNG. `events.mjs` xuất thêm `withEventsLock(logPath, fn)` (giữ nguyên `.fgos/events.lock` hiện có, không khóa mới) và `appendEventLocked` (lõi không-tự-khóa của `appendEvent`, dùng khi khóa đã đang giữ). `addWork`/`editWork`/`moveWork`/`moveStage` ở `store.mjs` nay bọc TRỌN chuỗi đọc-tiền-kiểm-rồi-ghi (kiểm id-đã-tồn-tại, CAS `expectedStatus`/`expectedStage`) trong MỘT phiên giữ khóa đó — tiến trình thứ hai giành khóa sẽ đọc lại SAU KHI sự kiện của tiến trình thứ nhất đã nằm trong nhật ký, nên tiền-kiểm của nó phát hiện đúng xung đột (`validation` "already exists" hoặc `conflict` CAS) thay vì cùng qua rồi cùng ghi. `refreshView` (dựng lại bản chiếu + ghi `state.json`) vẫn chạy SAU khi khóa nhả, không đổi. `runner.lock`/hàng-ghi ở tầng vòng lặp không đụng tới.
- **Bổ chú 3 của RUL10 (tiền đề có ngưỡng) (2026-10-17, mutex nóng `state`).** `.fgos/events.lock`, `.fgos/runtime/claims.lock` và `.fgos/porting/events.lock` không còn: một transaction `withStateTx(fgosDir, fn, {resource})` trên mutex nóng `state` (nhật ký việc + claim + bản chiếu) hoặc `porting-events` (nhật ký porting) thay cả ba, nên trần worker kiểm cùng transaction với claim; mọi caller ghi qua `tx`, kể cả `settleClaim` (một transaction giải phóng claim và ghi sự kiện). Dọn bản ghi của holder đã chết chỉ dưới kernel lock `<resource>.reclaim.lock` của holder-lock; bản ghi không đọc được hoặc `judge` ra `unknown` không bao giờ bị dọn (check doctor `lock-holders` nêu tên file; lý do `lock-record-unreadable`; thoát bằng `fgos lock fence state`). Ba đường cũ là thư mục tombstone, binary cũ gặp `EISDIR`. Định dạng event, `merge=union`, `.gitattributes` và luật strip `.fgos` không đổi (thuộc cutover store). Spec: docs/platform/holder-lock/spec.md §15, §18; store: docs/platform/store/spec.md §13.
- **Bổ chú 4 của RUL10 (tiền đề có ngưỡng) (2026-10-23, cutover Store của Work).** Nhật ký Work không còn là file tracked: `.fgos/events.jsonl`, `.fgos/events/<writer>-<openTs>.jsonl` và `.fgos/state.json` rời cây làm việc của một repo cùng commit `events migrate` của repo đó (commit cũng xóa dòng `merge=union` của chúng trong `.gitattributes` và cài fence `.fgos/events`); lịch sử cũ được import nguyên văn vào `refs/fgos/legacy`. Sự kiện mới là envelope v4 (spec Store §6) trong log mở dưới `<git-common-dir>/fgos/events`, niêm phong lên `refs/fgos/events/<machine-id>`. Cổng đọc-kiểm-ghi vẫn là mutex nóng `state` (bổ chú 3): `readInGate` chỉ đọc phần đuôi của stream `project` của chính clone này, không spawn git trong vùng găng. Luật strip `.fgos` khỏi worktree và `getMainFgosDir` (cache, claim, lock) không đổi. `events migrate --check` chạy trên bản sao của mỗi workspace phải cho parity chính xác (spec Store §18).
- **RUL12 (frontier dẫn xuất).** Việc-kế-tiếp là truy vấn dẫn xuất từ trạng thái, không bao giờ là danh sách tay; dep chỉ mở việc phụ thuộc khi việc đó thật sự đã ngã-ngũ — đề xuất chưa duyệt KHÔNG mở (per phase-2-routing / luật RUL5 (ghi có kỳ vọng: trạng thái thực khác kỳ vọng thì từ chối, không ghi đè mù) nền tảng). "Ngã-ngũ" tính từ `delivered` trở đi (`delivered`/`retrospective`/`cleanup`/`done`), cộng item bị hủy: ngưỡng thật là "code đã vào cây chính", đúng nghĩa hẹp mà `done` vốn mang không chính thức cho phép kiểm này trước khi chuỗi đuôi tách các chặng đó ra thành tên riêng. Một item đang nằm ở `retrospective`/`cleanup` vì thế không giữ chân việc phụ thuộc nào — phần đuôi là tổng-hợp và thu-hồi, không phải phần việc mà ai đó còn phải chờ.
- **RUL11 (tiến hóa schema).** Nhật ký đã commit bất khả xâm phạm — không bao giờ migration ghi đè; replay tương thích ngược có test khóa (bản ghi di sản thiếu trường nhận default khai báo, fixture nhật ký Phase 1 thật là chuẩn nghiệm thu); mỗi sự kiện mới mang phiên bản schema (per phase-2-routing / feed7428). **Miễn trừ pre-release** (viết lại tại chỗ cho phép trong lúc sản phẩm chưa phát hành, hết hiệu lực ở v1.0.0): xem `0017-mien-tru-viet-lai-nhat-ky`.
- **RUL13 (bản ghi outcome, cộng thêm không đè).** Dự đoán và thực tế của cùng một item là hai sự kiện outcome riêng, gộp theo id ở bản chiếu; nửa đến sau CỘNG THÊM vào nửa đã có, không bao giờ đè mất nửa trước (per phase-3-compound-learning / 1a80b4d3). Đây là một ca cụ thể của luật tiến hóa schema RUL11 (tiến hóa schema): cộng thêm, không migration, log cũ replay nguyên vẹn không sinh outcome nào.
- **RUL14 (cổng chờ-người, awaiting-human).** "Chờ người quyết" là một trạng thái RIÊNG, tách bạch khỏi `blocked` (kẹt vì lỗi/runner-park) — "việc đang chờ tôi" tra được sạch theo một status. Là MỘT trạng thái chung, không đẻ nhiều loại cổng (need-review/need-approval/…) khi chưa có consumer thật cần — nội dung câu hỏi/câu trả lời đã gánh phần "chờ gì". Mỗi cổng mang một cặp câu hỏi/câu trả lời cụ thể, không chỉ nhãn: câu hỏi ghi lúc vào chờ, câu trả lời ghi lúc người trả lời. Đậu VÔ THỜI HẠN — không timeout, không hết-hạn, không đánh-thức tự động; người quay lại lúc nào trả lời lúc đó. Người trả lời qua một lệnh CLI; câu trả lời thành một sự kiện trong nhật ký, rồi item RỜI `awaiting-human` về `todo` và chạy tiếp. Câu hỏi của một cổng đang chờ đọc được qua `list` sẵn có — không cần surface đọc riêng. Tất cả per 65c642a8 (khóa exploring async-human-gate).
- **RUL15 (runner/frontier loại cổng chờ-người — ràng buộc cứng).** Bộ chọn việc-sẵn-sàng và runner KHÔNG BAO GIỜ pick một item `awaiting-human`; một item có dep đang `awaiting-human` cũng không được mở (dep mở ở `delivered`/`retrospective`/`cleanup`/`done` hoặc khi bị hủy). Đây là tiêu chí nghiệm thu, không phải khuyến nghị: một việc chờ người mà runner vẫn pick thì phá cả ý nghĩa cổng (per 65c642a8). Là hệ quả trực tiếp của RUL12 (chỉ `todo` mới sẵn-sàng) áp cho trạng thái mới — không cần điều kiện lọc thêm, có test khóa cả hai chiều.
- **RUL16 (submit là cơ học, không bao giờ chặn).** Phân loại size/kind/risk cơ học của `submit` (rigor là cờ tùy chọn) chỉ đếm từ khóa, không gọi model/AI; mô tả không khớp từ khóa nào KHÔNG BAO GIỜ chặn tạo item — luôn rơi về mặc định an toàn, luôn ghi đè được sau (per stage-intake / 9f6b52c8). **Bổ chú (self-improve loop STR13 Slice 2):** bộ từ khóa rủi-ro-nặng quyết định size `heavy` và risk `heavy` không còn riêng của `submit` — nó là MỘT nguồn dùng chung với phép thử-từ-khóa của Iron Law (xem spec Runner "Iron Law — phân loại rủi ro của một candidate fix"), và đã được mở rộng thêm 13 từ khóa (nhóm hệ thống ngoài/bỏ kiểm tra/kiểm toán) — `submit` từ nay phân loại `heavy` cho các mô tả trùng từ khóa mới này, một thay đổi hành vi CHỦ Ý, không phải hồi quy.
- **RUL17 (mode là quy ước gọi, không phải điều kiện code).** Trường `mode` do `submit` ghi lại chế độ đã dùng khi tạo item; KHÔNG có đoạn code nào (submit, discover, hay vòng tự hành) đọc/rẽ nhánh theo giá trị của nó. Ý nghĩa của `mode` là quy ước NGƯỜI-GỌI-NÀO-NÊN-CHẠY-discover-TRƯỚC (per stage-intake / 9f6b52c8, làm rõ tại stage-clarify / 9a19eea5): `sync` gợi ý phiên đang sống nên tự gọi `discover` ngay; `async` gợi ý không ai làm vậy, để vòng tự hành lo. Dù người gọi bỏ qua gợi ý này (gọi sai chiều, hoặc không gọi gì cả), RUL18 (stage — chiều vĩ mô song song với status) đảm bảo item vẫn được xử lý.
- **RUL18 (stage — chiều vĩ mô song song với status).** Mỗi item mang thêm một trường `stage`, tách bạch khỏi `status` (vi mô): `stage` trả lời "loại tác vụ nào đang cần", `status` trả lời "việc đang ở đâu trong vòng đời của tác vụ đó". Với `coding` hôm nay bộ giá trị sống là `discovery`/`exploring`/`planning`/`executing`, cộng bí danh di sản `decompose`. Item vào hệ qua `submit` bắt đầu ở stage đầu chuỗi của domain nó (`discovery` với `coding`); qua `add` cũng mặc định step đầu chuỗi qua `entryStepFor` (`discovery` với `coding`); chỉ bản ghi cũ không mang step mới được đọc lazy là `executing` (per stage-clarify / 9a19eea5). `stage` chỉ có nghĩa ở PHẦN ĐẦU vòng đời: từ `awaiting-approval` trở đi không còn cạnh chuyển-stage nào, nên chiều trả lời "đang ở đâu" từ đó là `status`, không phải `stage`.
- **RUL19 (vòng tự hành là lưới đỡ context-discovery, bất kể mode).** Mỗi lượt chạy, vòng tự hành quét TOÀN BỘ item đang ở stage soi-rõ của domain nó (`discovery` với `coding`) VÀ `status: todo` — không phân biệt giá trị `mode` — TRƯỚC khi giao bất kỳ việc thi công executing nào trong cùng lượt. Lượt quét dispatch worker `fgos-researching`; verdict thật của worker đi qua `resolveDiscovery`, có thể chuyển item sang `planning` hoặc `exploring` mà không cần một phiên sống ngồi chờ. Không bao giờ chạm item đang `awaiting-human` (hệ quả trực tiếp của RUL15 (runner/frontier loại cổng chờ-người — ràng buộc cứng), áp dụng cho cả sweep này). Đảm bảo không item nào kẹt vô hình dù phiên sống đã chết giữa chừng hoặc người submit bỏ đi không gọi `discover` (per stage-clarify / 9a19eea5).
- **RUL20 (settlement — kênh 1 của capture 2 kênh).** `role` là trường cộng-thêm tùy chọn trên chính ngã-ngũ (`work.move`/`work.step`) — không sinh event mới. Bản ghi settlement là bề mặt đọc dẫn xuất từ ba loại ngã-ngũ đã có (clarify-pass/answer/close), cộng thêm không đè theo id, và giữ nguyên nhật ký di sản thật (không tự "mọc" bản ghi cho một ngã-ngũ tiền-phiên-bản) (per phase-3-compound-learning S3-closeout / 96a65365; hoàn thành quyết định trì hoãn 719cbe3a).
- **RUL21 (câu-6 tự động — bài học lúc đóng).** Bất kỳ item nào tới `done` — nay qua đúng một lối vào `cleanup→done` — đều tự động sinh một bản ghi học cơ học — không phán xét, không gọi model. Soạn bài học là best-effort: lỗi soạn không bao giờ chặn việc đóng item; item không dữ liệu nào trước đó vẫn nhận một bản ghi tối thiểu, không rỗng-im-lặng (per phase-3-compound-learning S3-closeout / 96a65365).
- **RUL22 (mọi item qua chia-việc trước executing).** Item rời chuỗi soi-rõ luôn vào stage `planning` trước — dù đi thẳng (`discovery → planning`, verdict đủ rõ) hay vòng qua `exploring` (`discovery → exploring → planning`). Không có cạnh nào đi từ `discovery`/`exploring` thẳng tới `executing`: `planning → executing` là lối vào duy nhất của bước thi công. Item đơn giản được phán pass-through rẻ; chỉ item cần chia mới tốn công thật (per stage-decompose / 43f257ae).
- **RUL23 (hợp đồng con — verify thật, không placeholder).** Mỗi con sinh ra từ phán chia-việc phải mang `verify` THẬT (lệnh chạy được) ngay từ lúc sinh — con thừa hưởng ngữ cảnh đã chốt của gốc và vào thẳng `planning`, không chạy lại vòng soi-rõ của riêng nó, nên chính phán chia-việc là nơi sản xuất verify đó. Verdict có bất kỳ con nào thiếu verify là verdict KHÔNG HỢP LỆ toàn bộ: không con nào được ghi, item ở nguyên trạng cho lượt quét sau (per stage-decompose / 43f257ae).
- **RUL24 (lineage `parent` tách bạch với `deps` về lưu trữ và điều-phối).** `parent` là quan hệ lineage (hậu duệ→gốc); `deps` là quan hệ chặn. Về LƯU TRỮ và ĐIỀU-PHỐI hai quan hệ không bao giờ trộn: con của một lần chia-việc TUYỆT ĐỐI KHÔNG được ghi vào `deps` của gốc (per stage-decompose / 43f257ae). **Bổ chú (work-graph-intelligence S2a / record ADR0012 (đồ thị typed-edge derive trên work item — deps→blocks, parent→parent-child, bảo đảm acyclic hợp nhất)):** "tách bạch" nay giới hạn ở lưu trữ + điều-phối; cho phép kiểm PHI-CHU-TRÌNH, `deps` và `parent` được chiếu thành MỘT đồ thị cạnh-định-kiểu hợp nhất (RUL44 (đồ thị cạnh-định-kiểu hợp nhất — bất biến phi-chu-trình toàn đồ thị)) — không mâu thuẫn: con vẫn không nằm trong `deps` của gốc, chỉ là cả hai cạnh cùng được một phép kiểm chu trình soi.
- **RUL25 (frontier chặn gốc theo lineage, gốc tự chứng minh khi bộ đóng).** Bộ lọc frontier chặn một gốc khi bất kỳ hậu duệ nào (qua chuỗi `parent`, đệ quy) chưa `done` — dẫn xuất thuần từ `parent`, không cơ chế mới. Khi hậu duệ cuối đóng, gốc tự lọt frontier như một item thường; `verify` của chính gốc (mang từ lúc rời chuỗi soi-rõ) là phép kiểm tích hợp của cả bộ — không có bước "đóng bộ" ghi riêng, không auto-`done` không chứng minh (per stage-decompose / 43f257ae).
- **RUL26 (cổng-người có điều kiện trên kết quả chia).** Con mặc định vào queue thẳng; item đậu `awaiting-human` mang đề xuất chia khi phán báo cần người, khi cổng từ khóa rủi ro đòi duyệt, khi blast-radius gate đòi duyệt, khi lần kiểm thứ hai tranh chấp verify của con, hoặc khi footprint con overlap mà chưa được phân thứ tự bằng deps. Chế độ sync hỏi ngay trong phiên, dấu vết y hệt async (per stage-decompose / 43f257ae).
- **RUL27 (settlement `clarify-pass` theo cạnh RỜI stage đầu chuỗi, có điều kiện verdict).** Bản ghi settlement kind `clarify-pass` khóa theo cạnh RỜI stage ĐẦU CHUỖI của domain nó — với `coding` hôm nay là `discovery` — không theo cạnh ĐẾN, để việc chèn stage mới ở giữa không làm câm bản ghi settlement đã có (per stage-decompose / 43f257ae); cái đổi khi `clarify` rút là stage nào giữ vai "đầu chuỗi", không phải hình dạng của luật. Tên `clarify-pass` GIỮ NGUYÊN như một nhãn di sản: nó là giá trị đã ghi vào nhật ký append-only, không phải một tên stage, nên đổi tên sẽ vô hiệu các bản ghi cũ mà chẳng được gì. RỜI stage đầu chuỗi là điều kiện CẦN nhưng không ĐỦ: từ khi một verdict `unclear` cũng đổi stage (`discovery → exploring`, item vẫn đậu `awaiting-human` với câu hỏi mở), settlement chỉ ghi khi verdict dẫn tới chính cạnh đó không phải `clear: false` — đọc từ bản ghi `work.discovery` mà `resolveDiscovery` ghi ngay trước `work.stage` của nó, chứ KHÔNG đọc cạnh ĐẾN (giữ nguyên lý do khóa-theo-cạnh-RỜI ở trên) và KHÔNG thêm trường mới vào payload (replay là fold thuần trên log đã ghi, một cờ ghi ở nguồn chỉ sửa được các cạnh ghi SAU khi sửa). Log không mang verdict đọc được (log di sản, hoặc một lệnh đổi stage chạy tay) vẫn ngã-ngũ y như trước. Hệ quả cần biết: các hop SAU đó (`exploring → planning`, `planning → executing`) KHÔNG sinh settlement — chúng không bao giờ mang cạnh RỜI `discovery`.
- **RUL28 (cửa pull take/return — mirror trung thực, không tin lời).** `take` mở đúng tập frontier runner dispatch-được (`readyWork`), không bao giờ mở một tập riêng (per stage-decompose / 43f257ae). `return` không bao giờ chuyển `doing → awaiting-approval` chỉ vì người gọi tự báo xong: nó tự đo working tree sạch + HEAD tiến so `headAtTake` (tiến bộ THẬT) + tự chạy `verify` thật của item, cùng khuôn "không tin lời" của RUL13 (bản ghi outcome, cộng thêm không đè); verify đỏ đi đúng đường `blocked` + friction như runner tự đỗ. Không sinh settlement ở `return` — settlement chỉ sinh ở cạnh `→done` (per stage-decompose), giữ đúng một nguồn sự thật cho "đóng bộ" (per 6f2cbc47, a30a3d3c).
- **RUL29 (cạnh `awaiting-approval→blocked` — gate duyệt gãy, bổ sung schema duy nhất của pr-lifecycle).** Cổng duyệt (spec Runner "Cổng duyệt PR nội bộ") khi gặp merge conflict hoặc verify đỏ sau merge chuyển item `awaiting-approval → blocked` mang `reason` bắt buộc, cùng khuôn enforce-reason với `awaiting-approval→todo` — cạnh MỚI DUY NHẤT mà feature này thêm vào bảng FSM (per pr-lifecycle / 1359ab5e). `todo` bị loại vì runner tự re-dispatch (sai nghĩa giữ-chờ-người); `blocked` đúng nghĩa kẹt-vì-lỗi. KHÔNG tự rebase, KHÔNG halt cả vòng runner — item đậu lại như mọi `blocked` khác, đi lại đường `blocked → todo/doing` sẵn có khi người xử lý xong.
- **RUL30 (`headAtReturn` — đối xứng `headAtTake`, nguồn diff của một đề xuất pull-door).** `return` verify xanh ghi thêm `headAtReturn` (HEAD host repo tại đúng thời điểm đó) lên CÙNG sự kiện settle về `awaiting-approval` (claim mới: `todo→awaiting-approval` hoặc `blocked→awaiting-approval`; không ghi bền vào `doing`) (per pr-lifecycle / 1359ab5e) — cổng duyệt dùng dải `headAtTake→headAtReturn` làm nguồn diff trung thực của một đề xuất pull-door. Vắng mặt cho đề xuất runner (không qua `return`) và cho mọi đề xuất tạo trước feature này (tương thích ngược, RUL11 (tiến hóa schema)).
- **RUL31 (lãnh địa fgos tường minh, `init` chỉ đọc-và-ghi-nhận).** Lãnh địa ghi/khóa của fgos là CHÍNH XÁC `.fgos/` (data dir theo cwd) + worktree tmpdir + nhánh `fgw/*`, cộng đúng hai cửa có chủ (merge-sau-duyệt cổng review, và source repo khi một runner worker được giao việc) — mọi thứ fgos làm với file của một harness khác là READ-ONLY, không bao giờ ghi/sửa/xóa. `init` quét marker harness khác (thư mục dấu ấn + khối managed AGENTS.md) chỉ để GHI NHẬN vào manifest `.fgos/coexistence.json`, không bao giờ tạo/sửa `AGENTS.md` của host; lỗi phát hiện không chặn `init` (fail-safe), re-init idempotent (per install-coexistence / f1715488; doctrine đầy đủ: `docs/platform/coexistence/spec.md`).
- **RUL32 (`reason` mới nhất fold lên item, latest-wins — khác khuôn cộng-thêm-không-đè).** Trường `reason` trên một sự kiện `work.move` (reject `awaiting-approval→todo`, hoặc gate-gãy `awaiting-approval→blocked`) được fold thêm lên `item.reason` (Data Dictionary #18) — GHI ĐÈ giá trị cũ mỗi lần (latest-wins), khác hẳn khuôn "cộng thêm, không đè" của outcome/friction/settlement/discovery: đây là ngữ cảnh SỐNG cho lần dispatch kế tiếp (worker cần lý do MỚI NHẤT, không phải toàn bộ lịch sử), không phải một chuỗi ghi nhận lịch sử. Item chưa từng bị đỗ/từ chối không mang trường này — vắng mặt hoàn toàn (tương thích ngược, RUL11 (tiến hóa schema)) (per worker-execution STR33 / 396d9d9e).
- **RUL33 (cạnh `blocked→awaiting-approval` — đồng bộ-lại cơ học, cạnh MỚI DUY NHẤT mà fan-out-parallel thêm vào bảng FSM).** Khi một việc đỗ vì gãy nhập (xung đột/verify-đỏ-sau-nhập/trôi-tích-hợp) được đồng bộ-lại (catch-up) sạch, nó chuyển thẳng `blocked → awaiting-approval` — cạnh này KHÔNG mang `reason` bắt buộc (khác khuôn của `awaiting-approval→todo`/`awaiting-approval→blocked`, cùng khuôn cơ học của `blocked→todo`/`blocked→doing`) và KHÔNG BAO GIỜ đi qua `doing`, nên không tính vào ngân sách chống-lặp (`visitCount`) của việc — phân biệt rõ với người chọn cầm việc qua cửa pull để tự làm-lại tay (claim overlay đọc effective status `doing`, không ghi cạnh bền `blocked→doing`) (per fan-out-parallel / 2e92b7a5, xem spec Runner "Đồng bộ lại một việc đỗ (catch-up)").
- **RUL34 (`branchHeadAtTake`/`branchHeadAtReturn` — cặp marker nguồn-nhánh, luôn tách bạch với `headAtTake`/`headAtReturn`).** Cửa pull `take`/`return` trên một item `blocked` mang nhánh sống ghi CẶP marker riêng — `branchHeadAtTake` (HEAD của NHÁNH lúc `take`, Data Dictionary #19) trên claim record, `branchHeadAtReturn` (HEAD của NHÁNH lúc `return` đo xanh, Data Dictionary #20) trên settlement/lastAttempt khi về `awaiting-approval` — mirror đúng cặp `headAtTake`/`headAtReturn` main-based nhưng KHÔNG BAO GIỜ cùng xuất hiện với cặp đó trên MỘT item: một claim nguồn-nhánh ghi `branchHeadAtTake` thay vì `headAtTake`, một return nguồn-nhánh ghi `branchHeadAtReturn` thay vì `headAtReturn` — trộn hai cặp cho cùng một đề xuất khiến `reviewDiff` của cổng duyệt dựng một dải vô nghĩa (cấm tuyệt đối, kiểm bằng test). `branchHeadAtTake` là discriminator DUY NHẤT `return` dùng để rẽ nhánh nguồn-nhánh — không dùng `classifySource` (nó ưu-tiên-nhánh và nhập nhằng với một pull-take main-based mà nhánh vẫn còn sót lại) (per human-rounds / 5a6900b2, xem spec Runner RUL30 (headAtReturn — đối xứng headAtTake, nguồn diff của một đề xuất pull-door)).
- **RUL35 (domain — chiều thứ ba chi phối bộ stage, song song status/stage).** Một domain khai: danh sách stage có thứ tự, step-mapping (bước nào trong 5 bước base-workflow mỗi stage thỏa), cạnh chuyển-stage hợp lệ riêng của nó, skill ứng với mỗi stage, cộng ba khai báo ngoài chiều `stage` — có đi qua worktree/merge git thật hay không, nhãn phạm-trù cho từng status đầu chuỗi, và bộ `kind`/`risk` hợp lệ. Domain KHÔNG BAO GIỜ chi phối bảng chuyển-status (`fsm.mjs`): nó được quyền ĐẶT NHÃN cho status, không được quyền đổi cạnh; và bốn chặng đuôi (`delivered`/`retrospective`/`cleanup`/`done`) thì mọi domain đi y hệt nhau, không đặt nhãn lại được. Hôm nay tồn tại bốn domain: `coding` (sản xuất thật) cộng ba fixture minh họa `synthetic`/`triage`/`fixture-marketing` (xem "Mô hình domain" trên); cả `add`/`submit` đều có flag `--domain` (mặc định `coding` khi vắng) nối thẳng vào cửa CLI thật (per base-workflow-model / 2ae492d8, hoàn tất S1+S2). Item vắng `domain` (mọi item tạo trước base-workflow-model) đọc ra `coding` — mặc định lazy, cùng khuôn mặc định lazy của `stage`. Một giá trị `domain` lạ tại các điểm đọc nóng (frontier/vòng tự hành/bảng chuyển-stage) fail-safe về `coding` kèm cảnh báo, không throw.
- **RUL44 (đồ thị cạnh-định-kiểu hợp nhất — bất biến phi-chu-trình toàn đồ thị).** Quan hệ giữa các work item được mô hình hóa thành MỘT đồ thị cạnh-định-kiểu DẪN XUẤT (không phải một trường lưu trữ mới): mỗi phần tử `deps` là một cạnh **chặn** (`blocks`), mỗi `parent` là một cạnh **cha-con** (`parent-child`) — hướng cạnh là "nguồn chờ đích" (một gốc chờ hậu duệ của nó, đúng theo lineage của frontier: cạnh cha→con). Bất biến phi-chu-trình của cửa ghi phủ TOÀN đồ thị hợp nhất này (chặn + cha-con), không chỉ `deps`: `add`/`edit` từ chối mọi ghi khép một chu trình — kể cả chu trình TRỘN (một cạnh chặn cộng một chuỗi cha-con) hay chu trình cha-con thuần — với lỗi phạm trù `validation` (mã thoát 4). Đây là supersession CÓ CHỦ Ý của thiết kế "deps và parent tách bạch tuyệt đối" (record ADR0002 (mô hình việc phẳng — một loại work item, một FSM, epic là item thường) → record ADR0012 (đồ thị typed-edge derive trên work item — deps→blocks, parent→parent-child, bảo đảm acyclic hợp nhất)): hai quan hệ giữ lưu trữ + điều-phối riêng (RUL24 (lineage parent tách bạch với deps về lưu trữ và điều-phối)) nhưng là một đồ thị cho phép kiểm chu trình. Bốn LOẠI CẠNH của mô hình là `blocks` / `parent-child` / `waits-for` / `discovered-from`. `blocks`/`parent-child` có nguồn dữ liệu từ `deps`/`parent` và tham gia bất biến acyclic. `discovered-from` NAY CÓ trường lưu trữ thật (`discoveredFrom`, xem Data Dictionary #22) và hai nguồn sinh (tường minh lúc khai việc, hoặc tự động khi trợ lý báo phát-hiện lúc thi công — xem spec Runner "Báo việc-phát-hiện từ trợ lý", per work-graph-intelligence S2b / 8cf7effe) nhưng là cạnh KHÔNG chặn theo đúng thiết kế ban đầu — loại trừ khỏi phép kiểm chu trình. `waits-for` (chờ mềm) VẪN là TỪ VỰNG MÔ HÌNH đã khai, chưa có trường lưu trữ hay nguồn sinh — chưa có driver fgOS cụ thể nào cần tới nó, deferred có chủ ý (per work-graph-intelligence S2b / 81322763) tới khi một use-case thật xuất hiện. Chỉ hai loại cạnh chặn (`blocks`, `parent-child`) tham gia bất biến acyclic (per work-graph-intelligence S2a / b5c0ba0c, record ADR0012 (đồ thị typed-edge derive trên work item — deps→blocks, parent→parent-child, bảo đảm acyclic hợp nhất)).
- **RUL45 (`awaitingContext` — neo gốc cho cổng chờ-người, dẫn xuất đọc-thời-điểm, không lưu trữ).** Với mọi item `awaiting-human` có `parent`, `list` tính thêm một khóa cộng thêm `awaitingContext[id]` — KHÔNG BAO GIỜ lưu vào bản chiếu hay nhật ký, tính lại mỗi lần đọc từ đúng dữ liệu đang có — không "session" nào sống ngoài nhật ký/bản chiếu; không có transcript nào được lưu lại hay phát lại. Nội dung luôn mang `parent: {id, title, status}` lấy từ trạng thái SỐNG hiện tại của gốc — neo luôn cập nhật, không đông cứng tại lúc hỏi; gốc trỏ một id không còn giải được trong bản chiếu degrade về không có neo (cùng khuôn dung sai id-treo đã có cho `parent`/`discoveredFrom` ở nơi khác trong schema này). Cộng thêm khóa `changedSinceAsk` — mảng `{field, from, to}` — CHỈ khi so ảnh chụp G3 (`parentSnapshotAtAsk`) với gốc hiện tại thấy khác trên `title` HOẶC `status` (so sánh chuỗi chính xác, không trim/normalize — cố ý, không phải thiếu sót); khóa này VẮNG MẶT hoàn toàn khi so ra không có gì đổi HOẶC khi item không mang G3 (item tạo trước tính năng này, hoặc gốc không giải được lúc `ask`) — hai trạng thái "đã so, không đổi" và "không có gì để so" không bao giờ lẫn vào nhau qua cùng một mảng rỗng đại diện cho cả hai. Bộ trường so sánh CHỈ gồm `title`/`status` — schema nay đã có `priority`/`intent` (Data Dictionary #25/#26, str7-str8-priority-intent) nhưng chưa được thêm vào bộ so sánh này hay assignee/owner nào khác; mở rộng bộ trường này khi có nhu cầu thật là follow-up tự nhiên, không phải khoảng hở của luật này. `list` không có item nào thuộc diện `awaiting-human`-có-`parent` thì không sinh khóa `awaitingContext` ở envelope — hành vi `list` với các repo/item không thuộc diện này y hệt trước khi tính năng này tồn tại (per str61-chat-context-continuity / 14091e58, 19330e09, bce79d8a).
- **RUL48 (thử-lại-một-lần: ĐÃ RÚT cùng với phán-quan lồng bên trong).** Luật này từng mô tả cách context-discovery và phán chia-việc xử lý một lời gọi model hỏng: lỗi thật (không phản hồi, hết giờ) rơi thẳng fail-safe, còn phản hồi thành công mà nội dung không đọc được thì gọi lại đúng MỘT lần với chỉ dẫn định dạng nghiêm ngặt hơn (per str68 / 87536f3f). Cơ chế đó không còn tồn tại: cả hai phép phán đều đã bỏ phán-quan lồng bên trong, verdict nay do người gọi cung cấp, nên không còn lời gọi model nào bên trong verb để mà thử lại. Cái CÒN NGUYÊN là kỷ luật fail-safe mà luật này bảo vệ: một verdict không đọc được hoặc không đạt hợp đồng nội dung (vd verdict chia có con thiếu verify thật) KHÔNG BAO GIỜ được âm thầm cho qua — item ở nguyên trạng cho lượt sau, không có nhãn hay trạng thái thứ ba nào phát sinh, và không bao giờ throw ra ngoài.
- **RUL49 (Compound-learning đổi trục: từ stage sang status `retrospective`).** Bước tổng hợp/học sau-thi-công từng là stage thứ tư của `coding` (`compound-learn`, chèn sau `executing`). Stage đó ĐÃ RÚT; bước này nay là một chặng trên chiều `status` — `retrospective`, nằm giữa `delivered` và `cleanup` trong chuỗi đuôi dùng chung mọi domain (Data Dictionary #4). Lý do đổi trục: phần vòng đời sau merge không còn "loại tác vụ" nào để `stage` phân biệt, chỉ còn "đang ở đâu" — đúng câu hỏi `status` trả lời. Điều luật này bảo vệ giữ nguyên: tổng hợp là một chặng quan sát-được, FSM-hóa, không phải một phản xạ có thể bị bỏ sót lặng lẽ (per compound-learn-enduser-docs / 9c67c3d1, đổi trục sau đó).
- **RUL50 (không đóng được nếu chưa qua tổng hợp — nay do hình dạng chuỗi, không do một gate riêng).** Một item không thể tới `done` mà chưa đi qua bước tổng hợp. Trước đây điều này được cưỡng chế bằng một gate gắn ở cả hai cửa vào `done`, kiểm "item đã qua stage `compound-learn` chưa". Gate đó không còn cần thiết: `done` nay chỉ có đúng một lối vào `cleanup→done`, và `cleanup` chỉ tới được từ `retrospective`, nên chuỗi tuần tự TỰ NÓ đảm bảo điều luật này — không còn đường vòng nào để lách. Điều khác biệt đáng ghi: luật này giờ áp dụng cho MỌI domain như nhau (chuỗi đuôi dùng chung), thay vì chỉ domain nào khai stage tổng hợp. Bản ghi học câu-6 tự động lúc đóng (RUL21 (câu-6 tự động — bài học lúc đóng)) không đổi.
- **RUL51 (verb `compound` — nay là cửa GẮN NHÃN, không còn là cửa chuyển stage).** retired `compound <id>` từng là hành động chủ ý duy nhất mở lối vào stage `compound-learn`. Stage đó rút, nên verb KHÔNG còn chuyển stage nào — nó chỉ ghi nhãn tài liệu lên bản ghi outcome. Điều kiện tiên quyết đổi theo: verb đòi item đang `status: retrospective` (không còn là `awaiting-approval`) — item ở status khác bị từ chối `validation` (mã 4), không sự kiện nào ghi thêm. Cờ TÙY CHỌN `--doc-type <quadrant>`: khi có mặt, giá trị được KIỂM TRƯỚC MỌI GHI (đúng một trong bốn quadrant) — sai thì từ chối `validation` (mã 4), không sự kiện nào ghi. Cờ `--doc-path <path>` đi kèm ghi con trỏ linkage lên cùng bản ghi outcome đó — xem RUL53 (con trỏ tài liệu docPath — trường linkage cộng-thêm trên outcome). Vì không còn nhánh chuyển-stage nào, ca "gọi lại lần hai trên item đã ở stage tổng hợp" mà luật cũ phải xử lý riêng cũng biến mất: mọi lời gọi hợp lệ nay đi đúng một đường ghi outcome (per + producer & linkage bước-3 compound-learn-enduser-docs).
- **RUL52 (nhãn Diataxis `docType` — trường capture cộng-thêm, trực giao và tùy chọn).** Bản ghi capture của chặng tổng hợp (outcome VÀ friction) mang thêm một trường TÙY CHỌN `docType` — nhãn phân loại tài liệu Diataxis theo chiều audience, đúng một trong bốn quadrant `tutorial`/`how-to`/`reference`/`explanation`. Chiều này TRỰC GIAO với type-axis kỹ sư (pattern/decision/failure): một chiều CỘNG THÊM, không thay thế. Kiểm hình dạng chỉ KHI có mặt — giá trị ngoài bốn quadrant bị từ chối `validation`; vắng mặt/`null` luôn hợp lệ (chưa gắn nhãn), không bao giờ bắt buộc — cùng khuôn optional-additive với `docsRef` (RUL nền của Data Dictionary #23). KHÔNG event type mới, KHÔNG đổi fold: trường đi ké payload thô của `work.outcome`/`work.friction` nên sống sót replay/rebuild qua chính spread-fold sẵn có, cơ chế không đổi một byte. `fgos check` (c36f8d746) hiển thị `docType` khi có mặt (trên khối outcome và trong record friction gần nhất); log chưa có nhãn nào giữ hình dạng đầu ra byte-for-byte như trước khi trường tồn tại. BÊN SẢN XUẤT nhãn nay đã tồn tại: cờ TÙY CHỌN `--doc-type <quadrant>` trên verb `compound` (RUL51 (verb compound — nay là cửa gắn nhãn, không còn là cửa chuyển stage)) ghi một `docType` thật lên bản ghi outcome — nên `fgos check` hiển thị nhãn thật, không còn chỉ là khả năng. Cờ tái dùng đúng kiểm slice-2 (giá trị ngoài bốn quadrant bị từ chối `validation`); vắng cờ thì `compound` giữ hành vi cũ byte-for-byte. Lớp phán đoán tổng hợp cấp nhãn — kỹ năng `fgos-coding-compounding`, nay kích hoạt theo STATUS `retrospective` chứ không theo một stage — nay cũng đã dựng: nó gom capture thật, phân loại quadrant, gọi `compound --doc-type`, rồi soạn tài liệu người-dùng-cuối đặt dưới `docs/<quadrant>/` có trích dẫn bằng chứng thật; skill nào ứng với status đó tra từ chính bảng skill của domain, nên một domain khác khai skill tổng-hợp riêng thì dùng skill của nó (per + producer/skill slice 3 compound-learn-enduser-docs / 6aa67ae4).
- **RUL53 (con trỏ tài liệu `docPath` — trường linkage cộng-thêm trên outcome).** Verb `compound` nhận thêm cờ TÙY CHỌN `--doc-path <path>`: khi có mặt, ghi trường `docPath` lên CÙNG bản ghi outcome mang `docType`, tại site ghi outcome của verb — trước đây verb có HAI site (một đường chuyển-stage, một đường gắn-nhãn-lại) và bỏ sót một site thì linkage bị nuốt lặng lẽ; nay verb không chuyển stage nữa nên chỉ còn đúng một đường ghi, và cái bẫy đó không còn. Trường này trực giao và tùy chọn hệt `docType` (RUL52 (nhãn Diataxis docType — trường capture cộng-thêm, trực giao và tùy chọn)): `compound` (đã deprecated, khuyến nghị `fgos doc`) đòi đường dẫn đã commit ở HEAD của main checkout; khi bật `docRegistry.enforce`, đường dẫn phải là currentPath đã đăng ký, không ambiguous hay alias, KHÔNG event type mới, KHÔNG đổi fold — đi ké payload thô của `work.outcome` nên sống sót replay/rebuild qua chính spread-fold sẵn có, tầng lưu không đổi một byte. Vắng cờ thì `compound` giữ hành vi cũ byte-for-byte (kể cả bare `compound` không cờ nào; chỉ có `--doc-type` mà không `--doc-path` vẫn ghi `docType` bình thường, `docPath` là `null`). `fgos check` (c36f8d746) hiển thị `docPath` khi có mặt. Con trỏ này là NỀN cho chỉ mục đọc-theo-tag (area `enduser-docs-index`): mỗi tài liệu người-dùng-cuối truy ngược được về capture đã sinh ra nó, nên khi dựng lại tài liệu (slice gộp-sống về sau) không mất chi tiết/cấu trúc (per bước-3 compound-learn-enduser-docs).
- **RUL54 (sổ verb máy-đọc không bao giờ in nhầm tham số positional thành cờ bắt buộc).** Một tham số CHỈ nhận qua vị trí trên dòng lệnh (positional — vd `text` của `submit`) được đánh dấu riêng trong sổ verb máy-đọc; dạng trợ giúp chữ cho người đọc in "positional: `<tên>`" cho tham số đó, KHÔNG BAO GIỜ "required: `--<tên>`" — trước fix này, sổ verb in nhầm mọi tham số bắt buộc thành dạng cờ dù tham số chỉ nhận positional, khiến người dùng thử một cờ chưa từng hoạt động. Tham số vừa nhận positional vừa nhận qua cờ (vd `id` của `discover`/`take`) in cả hai dạng phân biệt. Sổ verb máy-đọc (`--help --json`) không đổi hình dạng — chỉ dạng chữ cho người đọc đổi (per str77-79-doc-gap-fixes / ea8b9a8d).
- **RUL55 (trợ giúp theo từng verb luôn có thật, không tác dụng phụ).** `fgos <verb> --help` (không kèm `--json`) luôn in mục trợ giúp CỦA RIÊNG verb đó, thoát mã 0, không ghi sự kiện/đổi bản chiếu/tác dụng phụ nào — áp dụng ĐỒNG NHẤT cho mọi verb kể cả `init` (gọi `init --help` không chạy `init` thật, không tạo `.fgos/`). Trước fix này, verb không có xử lý `--help` riêng: hầu hết verb rơi vào nhánh lỗi thiếu-tham-số (thoát mã 4, một dòng chẩn đoán thay vì trợ giúp thật), còn `init --help` lặng lẽ bỏ qua cờ và chạy `init` thật (tác dụng phụ ngoài ý muốn) (per str77-79-doc-gap-fixes / ea8b9a8d). Mở rộng 2026-10-14 (lane help, plan two-doors-one-rununit): cùng luật cho `-h`, cho dạng `--json` (in mục máy-đọc của verb, thu hẹp về sub-verb khi có), cho verb chạy ở Rust host, và cho token help đứng sau một cờ nhận giá trị — trước mở rộng này `fgos init --json -h` tạo store thật và `fgos session start --json -h` tạo worktree thật.
- **RUL56 (`pick` — `take` + dựng workspace trong MỘT lệnh, role cố định, không rollback claim khi worktree gãy).** `fgos pick` (retired before 468c61e7a6) tái dùng NGUYÊN VẸN logic claim của `take` (cùng CAS, cùng luật frontier, cùng đường tái claim nguồn-nhánh) — khác đúng một điểm: role LUÔN `session`, không có cờ `--role` (per str83-fgos-slash-commands — role cửa pull tự-hoàn-tất bằng chính phiên được dispatch, không phải một proxy). Ngay sau claim, `pick` dựng/tái dùng workspace qua CHÍNH `createWorktree` (spec Runner) — không một cơ chế dựng-worktree thứ hai. Claim và dựng-workspace không phải một giao dịch nguyên tử: nếu `createWorktree` ném lỗi SAU KHI claim đã ghi, `pick` không tự động hoàn tác claim đó — lỗi lộ ra nguyên vẹn, item ở lại `doing` không worktree, người gọi tự xử lý tiếp (per str83-fgos-slash-commands / 757e5dd7).
- **RUL57 (`init`'s cảnh báo git-headless là dữ liệu cộng-thêm, không bao giờ chặn `init`).** `init` tự kiểm project directory có HEAD git resolve được hay không, cùng kỷ luật fail-safe với bước quét coexistence-manifest liền kề: lỗi đọc (git vắng mặt, không phải repo git, hay repo có 0 commit) không bao giờ ném ra ngoài, không bao giờ đổi mã thoát của `init`. Khi không resolve được, kết quả mang thêm `gitHeadless: true` trên CÙNG phong bì `fgos.v1` đã có — một trường dữ liệu thuần, không banner riêng; đây là NHẮC SỚM cho người/agent trước khi chạm `fgos-runner`/`pick`/`take`'s worktree, vốn cần git thao tác thật — không thay thế cho kiểm tra fail-fast của chính vòng tự hành lúc khởi động (xem spec Runner "Kiểm tra tiền-điều-kiện lúc khởi động", RUL51 (verb compound — nay là cửa gắn nhãn, không còn là cửa chuyển stage)) (per D ecfd0d1a).
- **RUL59 (`priority`/`intent` — hai khóa sắp-xếp frontier, hai NGUỒN GHI tách bạch, picker vẫn cơ học vĩnh viễn per RUL42 (runner)).** `priority` (Data Dictionary #25) ghi được qua `edit --priority <n>`; discovery còn tính `priority` bằng `computeImpact` và `computePriority` mỗi lần có verdict, rồi ghi `{priority}` qua `editWork` trong một cửa ghi riêng ngay sau bản ghi discovery. Cửa ghi priority có `try/catch` riêng: lỗi store/lock không bao giờ chặn kết quả rõ/chưa-rõ; lỗi được báo trên stderr rồi nuốt có chủ ý (`src/intake/discovery.mjs:383-416` (deleted before 468c61e7a6)). `intent` (Data Dictionary #26) đã retired in place, không còn là trường discovery tự tính. Một lỗi ghi `intent` (vd item không qua được `validateWork` toàn phần) không bao giờ chặn kết quả phán rõ/chưa-rõ của lần đó — nuốt lặng lẽ, cùng kỷ luật fail-safe RUL48 (thử-lại-một-lần: đã rút cùng với phán-quan lồng bên trong). `intent` KHÔNG có ràng buộc dấu/khoảng ở tầng schema — khoảng 0-100 chỉ là quy ước trong prompt phán, không phải ràng buộc ghi; sửa tay được qua `edit --intent <n>` như mọi trường editable khác. Cả hai trường chỉ đổi KHÓA SẮP-XẾP mà bộ lọc frontier cơ học đọc (xem "Đọc (list / ready)" — thứ tự sẵn-sàng v2) — không bao giờ đổi TẬP HỢP item nào lọt frontier, giữ đúng RUL42 (runner spec — picker cơ học vĩnh viễn, trí tuệ vào hệ qua field trên item): picker cơ học vĩnh viễn, trí tuệ vào hệ qua đúng field-trên-item, không bao giờ qua vòng chọn-giao (per str7-str8-priority-intent).
- **RUL60 (`submit` — cờ phân loại hiện hành).** `--tier` đã retired và bị từ chối với hướng dẫn dùng `--size` hoặc `--rigor`; `--size`/`--rigor`/`--kind`/`--risk` là các cờ ghi đè độc lập hiện hành. Khi không ghi đè, `submit` dùng phân loại cơ học; risk không được lấy từ size do bên gọi ghi đè. `domain` là trường riêng. Kỹ năng ĐỘC LẬP `fgos-submit-assist` (str51-llm-assist-classify) đã RÚT (tsk-6ar); Trong phiên tương tác sống, `/fgOS:submit` bước 4 gọi `fgos-clarifying` trên raw text trước khi item tồn tại: helper chỉ phân loại `domain`, có thể trả title/description đã viết lại hoặc câu hỏi làm rõ; không phán lại size/kind/risk. Bước 5 gọi `submit` với text/domain đã chốt; bước 6 chỉ báo kết quả. Chỗ phán lại chính thức là `discover` ở discovery, sau research; phần mô tả cờ tier cũ không phải hợp đồng CLI còn sống.
- **RUL61 (writer — danh tính người ghi, cá thể tách bạch khỏi vai, không bao giờ chặn verb).** Ba cửa ghi `work.move`/`work.edit`/`work.step` đều đóng dấu `writer{id,source}` (Data Dictionary #27) lên payload, không điều kiện — nguồn ưu tiên registry đối chiếu → biến môi trường → pid tổ tiên → nhãn `unresolved` (`id` vẫn là pid, không bao giờ rỗng). Registry CHỈ đối chiếu, không bao giờ tự cấp danh tính, và không bao giờ khớp theo thư mục làm việc hay pid của dòng đăng ký — giữ đúng bất biến "hai phiên khác nhau trong cùng worktree không bao giờ gộp làm một danh tính" mà khoá hoạt động cây chính (spec Runner) dựa vào. Một giá trị sai định dạng bị lọc và rơi xuống nguồn kế tiếp tại tầng phân giải, không đi qua validator nào — verb không bao giờ bị chặn vì danh tính không xác định được (per str46-io-contract).
- **RUL58 (Acceptance-clause gate — chặn ở cửa `delivered`, không phải cửa `done`).** Một item mang `acceptance` (Data Dictionary #24) với ít nhất một clause có `text` không rỗng KHÔNG thể tới `delivered` — qua CẢ HAI lối vào (`doing→delivered` thao tác tay, `awaiting-approval→delivered` duyệt đề xuất, RUL4 (chuyển trạng thái chỉ theo bảng cạnh tường minh, done terminal)) — nếu bất kỳ clause nào trong số đó thiếu `evidence` không rỗng; nỗ lực bị từ chối `precondition` (mã 2), nêu đích danh clause đầu tiên thiếu bằng chứng, item ở nguyên trạng, không sự kiện nào ghi thêm. Gate ĐỨNG Ở `delivered` chứ không phải `done` là có chủ đích: `delivered` là chỗ code thật sự vào cây chính, nên bằng chứng phải đủ TRƯỚC lúc đó — chờ tới `done` thì đã muộn ba chặng. Phép kiểm chạy TRƯỚC khi sự kiện được ghi, bên trong CÙNG phiên giữ khóa `events.lock`; cửa duyệt còn chạy sẵn cùng phép kiểm này như một bước tiền-kiểm trước mọi thao tác merge, thay vì chỉ bắt được sau khi merge đã xảy ra. Gate này CHỈ ĐỌC `item.acceptance`, không bao giờ tự ghi bằng chứng — bằng chứng được bổ sung qua `edit --acceptance` sẵn có (không có cửa ghi mới), rồi thử đóng lại: phép kiểm luôn đọc trạng thái TƯƠI, không có verdict lưu-đệm từ lần từ chối trước. Item vắng `acceptance`, hoặc mang mảng rỗng, hoàn toàn không bị gate này chạm tới — đóng y hệt hành vi trước tính năng này. Gate này mechanically chỉ kiểm SỰ HIỆN DIỆN của `evidence`, không bao giờ phán xét TÍNH ĐÚNG của nó — cùng ranh giới tin cậy mà chính CoS check của bee tự áp cho backlog PBI của nó, port sang work-item fgOS (per str73-done-flip-cos-check / 0f3b6eb0, 0e575f83).
- **RUL64 (`holder` — trục thứ ba TRỰC GIAO status × stage, opt-in per-domain, chỉ đổi qua verb `handoff`).** `work.holder` (per tsk-2t9c) là trường tùy chọn giống `stage`/`domain` — vắng mặt trên MỌI item hiện có, và vẫn hợp lệ vắng mặt trên domain nào không khai `roleGraph` trong `DOMAINS` registry. Domain CÓ khai `roleGraph` ràng buộc `holder` phải là một trong `roleGraph.roles`; domain KHÔNG khai thì `holder` phải vắng mặt tuyệt đối — ghi `holder` lên item của domain không có roleGraph bị từ chối `validation`. `holder` KHÔNG nằm trong `EDITABLE_FIELDS` (`store.mjs`) — cùng loại trừ `stage`/`status`/`domain` đã có, đổi `holder` CHỈ qua verb `fgos handoff` (retired before 468c61e7a6)/`fgos handoff-return`, không bao giờ qua `edit`. `fgos handoff <id> --to <role> --reason <advise|assist|review|consult>` tra hợp lệ qua `roleGraph.edges[stage]` of domain (một cặp `{from, to, reason, mode}`); route ngoài graph bị từ chối kèm DANH SÁCH edge hợp lệ trong message — "chặn và dạy tại chỗ", không chỉ một `false`. Loại `async` ghi event `work.handoff` (đổi `holder`, checkpoint đầy đủ); loại `sync` ghi event `work.call-summary` (KHÔNG đổi `holder`, bản ghi gọn) — bất biến: `holder` chỉ đổi qua handoff async, không bao giờ qua call-summary. `fgos handoff-return <id>` đóng call async đang mở gần nhất, trả bóng về đúng người mở nó ("call = round-trip") — KHÔNG tra lại `roleGraph` (hoàn tất một call đã được duyệt hợp lệ lúc mở không cần xét hợp lệ lần hai); độ sâu call lồng (`callstackCap`, mặc định 3 trong `roleGraph`) suy ra thuần từ việc phát lại log (`callThreads[id]`, ngăn xếp LIFO trên các entry `handoff` chưa `returning`), không bao giờ một biến đếm lưu trữ — biến đếm có thể trôi khỏi log, một phép phát lại thì không. Cả hai event type gấp vào khoá LAZY `view.callThreads[id]` (mirror khuôn `view.discovery`/`view.outcomes` sẵn có) — một log không có event nào trong hai loại này phát lại y hệt trước tính năng, không `callThreads` key, không `holder` field (per tsk-2t9c).
- **RUL66 (`fgos resolve-park-reason` (retired before 468c61e7a6) — xóa `reason`/`parkReason` tồn dư trên item kết thúc).** Trên item đã ở trạng thái kết thúc (`done` hoặc `wontfix`), trường `reason` hoặc `parkReason` từ một đợt đỗ cũ không còn là ngữ cảnh sống nhưng có thể gây hiểu lầm cho người đọc `fgos show`/`fgos list`. Verb `fgos resolve-park-reason <id> --note "<giải trình>"` xóa các trường này khỏi `item` (bỏ khóa `reason`/`parkReason` trên view phát lại) và lưu bản ghi giải trình vào `view.parkResolutions[id]` qua sự kiện `work.resolve-park-reason`. Chỉ áp dụng cho trạng thái kết thúc `done` hoặc `wontfix` (từ chối `validation` với mọi trạng thái khác) và bắt buộc `--note` không rỗng để đảm bảo tính giải trình audit-trail của nhật ký.
- **RUL65 (`workflows`/`resolveWorkflow` — hierarchy domain × N workflow, mechanism-first, `feature` là tham chiếu chứ không phải bản sao).** Theo tsk-2t9c: `DOMAINS.coding` có thêm `workflows` (map tên workflow → `{stages, stepMap, transitions}`), `defaultWorkflow` (`'feature'`), và `workflowFor` (map `kind` → tên workflow, RỖNG hôm nay — mọi kind fold về `defaultWorkflow`). `workflows.feature.{stages,stepMap,transitions}` KHÔNG phải bản sao của `domain.stages`/`stepMap`/`transitions` — cùng MỘT tham chiếu object (kiểm chứng bằng `===`, không chỉ deep-equal), nên không có nơi thứ hai để hai bản trôi lệch nhau. `resolveWorkflow(domain, kind)` (`workflow-stage-graphs.mjs`) là hàm phân giải: trả về `undefined` khi domain không khai `workflows` (mọi domain trừ `coding` hôm nay — cùng khuôn absent-key `roleGraphFor`/`classificationVocabulary` đã dùng), không bao giờ ném lỗi. **Cố ý CHƯA nối vào đường nóng** (`stage-fsm.mjs`, `frontier.mjs`, `intake/discovery.mjs`, `intake/plan.mjs`) — vì `workflows.feature` là CHÍNH các field domain-level đang dùng (tham chiếu giống hệt), nối dây hôm nay không đổi hành vi một byte, chỉ thêm rủi ro chỉnh sửa vào các module đã kiểm chứng kỹ mà không có lợi ích nào; nối dây thật sự chỉ cần thiết — và chỉ khi đó mới an toàn để làm — lúc workflow thứ hai (`bugfix`/`lightweight`, hoãn theo D7a) thật sự tồn tại. Bằng chứng gồng của graph đơn hiện có: 47% backlog thật (363/768 item) là `kind: bug`, và luật "chứng minh nguyên nhân trước khi sửa hành vi" khác bản chất `feature` nhưng đang chịu chung một graph.

## 12. Edge Cases Settled

- Tiêu đề unicode (tiếng Việt, CJK, emoji) đi qua toàn tuyến ghi-đọc-rebuild nguyên vẹn (test đầu-cuối).
- Kỳ vọng cũ dùng lại lần hai (double-apply) bị chặn ở `conflict`, nhật ký không phình (test đầu-cuối).
- Dòng cuối nhật ký đứt giữa chừng: phát hiện to và rõ, phần trước còn nguyên; đây là trường hợp DUY NHẤT được tha thứ khi đọc — hỏng giữa nhật ký là lỗi cứng.
- Nhiều tiến trình OS THẬT (fork) cùng gọi `appendEvent` trên một nhật ký đồng thời: mọi `seq` vẫn duy nhất, không trùng, không hở, tăng ngặt — mutex nóng `state` (`withStateTx`, `.fgos/locks/state.hot`) liên-tiến-trình tuần tự hóa chuỗi đọc-seq/append (per RUL10 (tiền đề có ngưỡng) bổ chú). Có test khóa fork nhiều tiến trình con thật, đồng bộ về một mốc khởi động chung để các đợt append thật sự chồng cửa sổ (mirror kỹ thuật spike ép-đua); một kiểm chứng vứt-đi cho thấy chính hình dạng đọc-rồi-append KHÔNG khóa va trùng nặng dưới cùng tải, nên test không rỗng-nghĩa.
- Hai tiến trình OS THẬT cùng gọi `addWork` trên CÙNG một id đồng thời: đúng một tiến trình thắng, phía thua nhận `validation` "already exists" thật (không crash/treo), nhật ký chỉ mang đúng MỘT sự kiện `work.add` cho id đó. Cùng kỹ thuật fork-đồng-bộ, cùng test khóa vứt-đi-nếu-thiếu-khóa (per RUL10 (tiền đề có ngưỡng) bổ chú 2, store-atomic-rmw) — chứng minh bằng cách tạm bỏ khóa (git stash bản vá) rồi chạy lại: cả 2/2 test race đỏ đúng như dự đoán (6/6 tiến trình đua cùng thắng thay vì 1/6), phục hồi bản vá thì cả hai xanh trở lại.
- Hai tiến trình OS THẬT cùng gọi `moveWork` với CÙNG `expectedStatus` trên CÙNG một id đồng thời: đúng một tiến trình thắng, phía thua nhận `conflict` CAS thật, nhật ký chỉ mang đúng MỘT sự kiện `work.move` khớp cạnh đó cho id đó (cùng kỹ thuật, cùng cell trên).
- Id trùng khi khai: từ chối, không sự kiện thừa.
- Cờ thiếu giá trị/rỗng ở `move` được phân loại `validation` (mã 4), không nhầm sang `precondition`/`conflict` — chốt từ review, có test khóa (phase-1-review-fixes).
- Nhật ký di sản (trước v2, thiếu tier/v) replay nguyên vẹn với default; nhật ký trộn cũ/mới cùng kết quả — test khóa bằng fixture sinh từ binary Phase 1 thật (phase1-events.jsonl, xoá ở harden 5m cùng bộ fold).
- View lệch-còn-tồn-tại (khác view mất): `rebuild` ghi đè toàn phần từ log, có test khóa đúng chế độ hỏng này; đọc không bao giờ tự sửa file view.
- Item được nhận rồi đóng ở hai thời điểm khác nhau (dự đoán lúc nhận, thực tế lúc đóng): cả hai nửa còn sống trong bản chiếu, không nửa nào bị mất — test khóa.
- Log không mang bản ghi outcome nào: bản chiếu không có key outcome (vắng mặt, không phải rỗng) — hành vi so-khớp bản chiếu cũ giữ nguyên (test tương thích ngược).
- Item `awaiting-human` không bao giờ vào tập việc-sẵn-sàng, và item có dep đang `awaiting-human` không được mở — cả hai có test khóa (không cần sửa bộ lọc frontier: bộ lọc `todo` sẵn có đã loại).
- Cạnh vào chờ thiếu câu hỏi / cạnh rời chờ thiếu câu trả lời bị chặn ở `validation` — cùng khuôn cạnh từ-chối `awaiting-approval→todo` thiếu lý do; câu hỏi/câu trả lời bị bỏ qua (không vào payload) trên mọi cạnh khác, hệt như `reason`.
- Log không mang sự kiện cổng nào: bản chiếu không có key bản-ghi-cổng (vắng mặt, không phải rỗng) — tương thích ngược, cùng khuôn bản ghi outcome.
- Item `awaiting-human` mà `parent` trỏ một id không giải được (gốc đã xóa/không tồn tại): `awaitingContext` cho item đó coi như không có gốc — không throw, không `changedSinceAsk`, cùng khuôn dung sai id-treo đã có cho `parent` ở nơi khác (RUL45 (awaitingContext — neo gốc cho cổng chờ-người, dẫn xuất đọc-thời-điểm)).
- Item `awaiting-human` được park TRƯỚC khi tính năng `awaitingContext` tồn tại (không mang G3 trong bản ghi cổng): `list` vẫn hiện `parent` hiện tại của nó bình thường, nhưng không có khóa `changedSinceAsk` — im lặng đúng nghĩa "không có mốc để so", không phải "đã so và không đổi" (RUL45 (awaitingContext — neo gốc cho cổng chờ-người, dẫn xuất đọc-thời-điểm)).
- `answer` một item rồi `ask` lại đúng item đó lần hai: G3 của lần `ask` sau ghi đè hoàn toàn ảnh chụp gốc của lần trước, không gộp hai ảnh cũ/mới.
- Hai lần `submit` cùng một mô tả (cùng title suy ra): id lần hai tự khác id lần đầu — thử lại với hậu tố dài hơn cho tới khi hết trùng, cả hai item cùng tồn tại, không lỗi "id trùng".
- `submit` với mô tả không khớp từ khóa phân loại nào: vẫn tạo item thành công, `tier`/`risk` về mặc định `standard`, `kind` về mặc định `task` — không lỗi, không chặn.
- `submit --deps <id-không-tồn-tại>`: từ chối `validation` (mã 4) qua ĐÚNG cửa kiểm `add` đã dùng, không sự kiện nào ghi — cùng khuôn `add` với dep lạ.
- `submit --deps <id1,id2>` hợp lệ: cả hai id được ghi vào `deps` của item mới, đi qua đúng kiểm chu trình sẵn có; `submit` không kèm `--deps`: `deps: []`, byte-identical hành vi trước khi cờ này tồn tại.
- Context-discovery verdict đủ rõ: item rời `discovery` vào stage `planning` (không thẳng `executing`) MANG THEO verify thật trong đúng một sự kiện — không có khoảng hở nào item rời chuỗi soi-rõ mà verify còn placeholder giả.
- Context-discovery verdict chưa đủ rõ: item rời `discovery` vào `exploring` để đào sâu cùng người, rồi mới `exploring → planning`. Hai đường này là toàn bộ lối ra của `discovery`; không có cạnh nào đi thẳng tới `executing`.
- Phán chia-việc trả verdict pass-through (item đơn giản, hoặc không có gì để chia): gốc chuyển thẳng `planning → executing`, giữ nguyên verify đã có từ lúc rời chuỗi soi-rõ — không gắn lại verify lần hai.
- Phán chia-việc trả verdict chia (n≥1 con): mỗi con sinh qua đúng một cửa ghi, mang `parent` trỏ về gốc, `deps` nội bộ theo đề xuất, và verify THẬT của riêng nó; gốc chuyển `planning → executing` ngay sau khi sinh đủ con nhưng KHÔNG lọt frontier cho tới khi mọi con ngã-ngũ (chặn qua lineage, không qua deps).
- Sinh con giữa chừng bị crash (một vài con đã ghi, gốc chưa kịp chuyển stage): lượt quét sau phát hiện gốc đã có con mang `parent` trỏ về nó qua view hiện hành, không sinh thêm con trùng — chỉ hoàn tất việc chuyển stage gốc còn dang dở (re-entrancy an toàn, không đẻ đôi con).
- Phán chia-việc trả verdict cần người quyết (tự báo mơ hồ) hoặc chưa có grant của human gate door cho materialize: gốc đậu `awaiting-human` mang đề xuất chia (danh sách con + deps đề xuất) làm câu hỏi — chưa ghi con nào vào queue; người trả lời xong, gốc về `todo` ở stage `planning`, lượt sau phán lại từ đầu.
- Verdict chia có bất kỳ con nào thiếu verify thật, hoặc không có verdict nào đọc hiểu được: verdict bị coi là không hợp lệ toàn bộ — gốc ở nguyên trạng thái/stage hiện tại, không con nào được ghi, không pass-through ngầm; lượt sau thử lại (fail-safe, không bao giờ throw).
- Lượt quét cơ học của vòng tự hành gặp một item ở stage soi-rõ/lập-kế-hoạch mà không có verdict nào được cung cấp: để item nguyên tại chỗ, KHÔNG tự phán hộ và không throw — chờ một phiên sống tới quyết (RUL48 (thử-lại-một-lần: đã rút cùng với phán-quan lồng bên trong)).
- Gốc có ≥1 hậu duệ dang dở (chưa `done`): gốc không bao giờ được runner dispatch dù chính gốc đang `todo` ở stage `executing` — bộ lọc frontier chặn qua chuỗi `parent`, không qua `deps`; khi hậu duệ cuối cùng đóng, gốc tự nhiên lọt frontier ở lượt quét kế tiếp mà không cần thao tác tay nào, rồi tự chứng minh bằng verify của chính nó.
- Một con bị `blocked`/đỗ giữa chừng không sinh trạng thái "bộ khẩn" mới: nó đi qua đúng cơ chế `blocked`/friction sẵn có như mọi item; gốc đơn giản vẫn bị chặn dispatch cho tới khi con đó thật sự `done`.
- Item đơn giản đi qua lượt quét soi-rõ rồi lượt quét chia-việc trong CÙNG một lượt chạy `--once`: cả hai ngã-ngũ (clarify-pass rồi pass-through) hoàn tất trước khi vòng dispatch thi công của lượt đó bắt đầu — không cần đợi lượt sau.
- Context-discovery ra verdict chưa đủ rõ nhiều lần liên tiếp trên cùng item (người trả lời rồi vẫn chưa đủ): mỗi lần soi một bản ghi discovery riêng, tất cả còn sống — không lần nào bị mất; vòng lặp không có trần cố định (con người luôn là bên gate mỗi lượt lặp).
- Item còn đỗ trên bí danh di sản `decompose`: vẫn đi tiếp được qua `decompose → executing` như trước, và tra ra đúng skill mà `planning` tra ra — bí danh không bao giờ làm một item mắc kẹt. Nhưng KHÔNG item mới nào tới được đó: phép tra "stage nào thỏa bước Chia-việc" luôn trả `planning`.
- Item tạo qua `add` không mang field `stage`: đọc ra `executing` (mặc định lazy), xuất hiện trong `ready` ngay như hôm nay — hành vi `add`/legacy không đổi một byte.
- Nhật ký di sản thật đã có sẵn một ngã-ngũ đóng (`→done`) từ trước khi khái niệm phiên bản schema tồn tại: replay KHÔNG tự sinh bản ghi settlement cho nó — bản chiếu lịch sử giữ nguyên byte-for-byte (test khóa bằng fixture nhật ký Phase 1 thật).
- Item đóng mà chưa từng chạy, chưa từng thất bại, chưa từng qua ngã-ngũ nào khác vẫn nhận đúng một bản ghi học tối thiểu — không rỗng-im-lặng, không lỗi.
- Soạn bài học lúc đóng gặp dữ liệu bất thường: transition đóng vẫn thành công (item vẫn thành `done`), chỉ bản ghi học của lần đó bị bỏ qua — chưa từng làm hỏng một lần đóng item nào.
- `take` không truyền `--id`: cầm đúng đầu frontier, mặc định `role=human`, ghi `headAtTake` và nửa dự đoán — chứng minh qua CLI thật. `take --id` một item đã bị cầm rơi thẳng xuống CAS của `move`, báo `conflict` thật (mã 3), không phải một thông điệp validation trùng lặp.
- `return` từ chối sạch khi working tree bẩn, hoặc khi HEAD chưa tiến so `headAtTake` (kể cả tree sạch nhưng zero tiến bộ thật) — cả hai `validation`, item giữ nguyên `doing`, không sự kiện nào ghi thêm.
- `return` verify xanh: `doing → awaiting-approval` + nửa thực tế, KHÔNG sinh settlement (settlement thuộc cạnh `→done`). `return` verify đỏ: `doing → blocked` (lý do `verify-fail`) + nửa thực tế + một bản ghi friction lớp `verification` — mirror đúng đường đỗ của runner.
- `return` trên một item claim bởi runner (`claimRole: 'runner'`, không `headAtTake`) bị từ chối `validation` — cửa pull không đụng vào claim của runner.
- Một `fgos-runner --once` chạy song song khi một người đang cầm item qua `take`: gặt-lại lúc khởi động của runner KHÔNG BAO GIỜ giẫm claim đó (claim người cầm vô thời hạn) — chứng minh bằng e2e qua binary thật, chạy runner song song trước khi người `return` (xem spec Runner "Gặt-lại lúc khởi động").
- Cạnh `awaiting-approval→blocked` thiếu `reason` bị từ chối `validation`, cùng khuôn `awaiting-approval→todo` — test khóa (per pr-lifecycle).
- `return` verify xanh ghi `headAtReturn` lên đúng sự kiện `doing→awaiting-approval`; fold đọc lại được qua rebuild (mẫu `headAtTake`), vắng mặt cho một đề xuất của runner (không qua `return`) — test khóa (per pr-lifecycle).
- Reject/park mang `reason`: giá trị fold lên `item.reason`, đọc lại được qua rebuild (mẫu `claimRole`/`headAtTake`); một lần fold sau GHI ĐÈ lần trước (latest-wins, không cộng thêm) — test khóa cả hai chiều (per worker-execution STR33 / 396d9d9e).
- `take` trên một item `blocked` mang nhánh `fgw/<id>` sống: claim qua `blocked→doing`, ghi `branchHeadAtTake` (không `headAtTake`) — chứng minh qua CLI thật; `take` trên một item `blocked` KHÔNG mang nhánh sống vẫn xung đột như trước (không đường mới nào mở toang `blocked→doing`).
- `return` nguồn-nhánh (item mang `branchHeadAtTake`): đo trên nhánh KHÔNG đụng working tree host repo — verify chạy trong worktree tạm detached tại SHA nhánh, dọn trong `finally` dù thành công hay thất bại; verify xanh + có commit mới → `awaiting-approval` mang `branchHeadAtReturn`, KHÔNG BAO GIỜ mang `headAtReturn` — test khóa cả hai chiều (mutual exclusion) (per human-rounds / 5a6900b2, xem spec Runner RUL30 (headAtReturn — đối xứng headAtTake, nguồn diff của một đề xuất pull-door)).
- `return` nguồn-nhánh khi nhánh KHÔNG có commit mới kể từ `branchHeadAtTake`: từ chối rõ lý do, item giữ `doing`, không sự kiện nào ghi thêm, tip nhánh không đổi — chứng minh bằng test thật.
- `fold` của `branchHeadAtTake`/`branchHeadAtReturn` qua rebuild: chỉ fold trên đúng cạnh của nó (`blocked→doing`/`doing→awaiting-approval`), không bao giờ lẫn với `headAtTake`/`headAtReturn` của cùng item hay của item khác — test khóa (write-side allowlist trong `store.mjs` + read-side fold trong `replay.mjs` đều được kiểm, đây là lỗ CRITICAL mà bee-validating từng gắn cờ trước khi cell dựng thật).
- `pick` không truyền `id`: cầm đúng đầu frontier, role CỐ ĐỊNH `session` (không đọc `--role`, cờ đó không tồn tại trên `pick`), dựng một nhánh + worktree THẬT (không detached) cho claim đó — chứng minh qua CLI thật.
- `pick <id>` trên một item đã `doing`: rơi thẳng CAS như `take`, báo `conflict` (mã 3), không double-claim.
- `pick` trên một item `blocked` mang nhánh `fgw/<id>` sống: claim qua `blocked→doing` (HỆT đường tái claim của `take`), rồi TÁI DÙNG worktree/nhánh sẵn có thay vì dựng bản sao.
- `createWorktree` ném lỗi SAU KHI claim của `pick` đã ghi thành công: lỗi lộ nguyên vẹn ra người gọi, claim KHÔNG bị hoàn tác/che giấu — chứng minh bằng một xung đột namespace nhánh git THẬT, không phải mock.
- `init` trong một repo git có 0 commit: `data.gitHeadless === true`, `init` vẫn thành công (không throw, không đổi mã thoát) — chứng minh qua CLI thật.
- `init` trong một repo git có ≥1 commit, hoặc ngoài một repo git hoàn toàn: không mang trường `gitHeadless` — hành vi/hình dạng output y hệt trước khi kiểm tra này tồn tại; lỗi đọc HEAD không bao giờ làm `init` thất bại (fail-safe, cùng khuôn với kiểm coexistence-manifest liền kề).
- Item mang `domain` lạ (không khớp sổ đăng ký) tới điểm đọc nóng (bộ lọc frontier, vòng tự hành, bảng chuyển-stage): rơi về `coding` kèm một cảnh báo, không crash vòng tự hành — test khóa.
- Item vắng `domain` (100% item hôm nay): mọi hành vi dispatch/chuyển-stage y hệt trước khi tính năng domain tồn tại — test khóa qua toàn bộ suite hiện có, không sửa một assertion nào (retrofit base-workflow-model).
- Đóng một item bằng cách nhảy cóc qua bước tổng hợp: không có cạnh nào để nhảy. `done` chỉ tới được từ `cleanup`, `cleanup` chỉ tới được từ `retrospective` — chuỗi tuần tự tự nó chặn, không cần một gate riêng gắn ở cửa `done` như trước.
- retired `compound <id>` gọi trên một item KHÔNG ở `retrospective`: từ chối `validation` (mã 4), không sự kiện nào ghi thêm. Gọi đúng lúc item ở `retrospective`: ghi nhãn lên bản ghi outcome, KHÔNG chuyển stage nào (không còn stage nào để chuyển).
- `move --to delivered` (hoặc `approve`) trên một item mang `acceptance` có ít nhất một clause `text` không rỗng nhưng `evidence` rỗng/vắng mặt: từ chối `precondition` (mã 2), nêu đích danh clause đó, item ở nguyên trạng thái/stage hiện tại, không sự kiện nào ghi thêm (RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done), per str73-done-flip-cos-check / 0f3b6eb0).
- Cùng item trên, sau khi `edit --acceptance '<json đã điền evidence>'` rồi thử lại: đi qua — RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done) luôn đọc trạng thái tươi, không có verdict lưu-đệm từ lần từ chối trước.
- Item mang `acceptance` mà MỌI clause đều có `evidence` không rỗng: qua `delivered` bằng cả hai lối vào, y hệt hành vi trước khi RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done) tồn tại.
- Item KHÔNG mang `acceptance` (vắng mặt hoặc mảng rỗng): RUL58 (acceptance-clause gate — chặn ở cửa delivered, không phải cửa done) không chạm tới — hành vi y hệt trước khi luật này tồn tại (per str73-done-flip-cos-check / 0e575f83).
- `add`/`submit`/`edit --acceptance` với giá trị JSON hỏng dạng (không parse được, không phải mảng, một clause thiếu `text` hoặc `text` rỗng): từ chối `validation` (mã 4), không sự kiện nào ghi thêm — cùng khuôn `--deps`/`--refs` hỏng dạng.

## 13. Known Gaps And Deferred Work

- Bản ghi thực tế (outcome) chưa có trường "thời lượng chạy" — nếu cần, đây là một mở rộng schema cộng thêm mới, chưa quyết (nêu lúc validate slice 1 của phase-3-compound-learning).
- Cổng có-phân-loại (typed gates: need-review / need-approval) — vẫn cố ý gộp về một `awaiting-human` chung; thêm nhãn loại chỉ khi có consumer thật cần (, deferred). Riêng nhu cầu "cần làm rõ trước khi thi công" đã giải qua chiều `stage` (`discovery`/`exploring`/`planning`/`executing`) thay vì một loại cổng mới — xem "Giai đoạn Soi-rõ" và "Giai đoạn Lập-kế-hoạch".
- Timeout / nhắc-nhở / đánh-thức khi người vắng lâu — cố ý không làm; đậu vô thời hạn (deferred). Riêng việc CLAIM một item đang `doing` bị bỏ quên (worktree không còn ai chỉnh sửa) đã có một cửa hẹp hơn: `pick`/`take` tự kiểm tra hoạt động file/worktree thật của claim cũ ngay trong đường CAS-conflict sẵn có, và tự động reclaim (reattach, không phá hủy) khi bằng chứng đủ kết luận — không phải timeout/nhắc-nhở chủ động, chỉ kích hoạt khi một session khác chủ động thử claim lại (docs/history/session-claim-liveness/CONTEXT.md).
- Phân quyền / nhiều người / giao việc: ai được trả lời cổng nào — chưa mô hình hóa (deferred).
- Orchestrator service tầng fleet (registry/heartbeat/push assignment/lease, giao thức+auth cho worker từ xa) — không thuộc cửa pull take/return đã dựng, đắp sau trên cùng nhật ký sự kiện chỉ khi cần fleet worker (deferred, per stage-decompose).
- Rollup view theo bộ (tổng hợp trạng thái mọi hậu duệ của một gốc trong một màn hình) — STR24, chưa làm (deferred).
- Trong một project mà bee đang nghỉ (phase terminal), guard hiện tại của bee chặn ghi trực tiếp vào `.fgos/` (cổng idle-intake theo-phase, allowlist tĩnh không biết territory manifest) VÀ vào worktree tmpdir (containment phi-phase, không quan tâm phase) — hai cơ chế độc lập, không nhắm riêng fgos; luồng qua verb CLI `fgos <verb>` (Bash) không bị chặn bởi cả hai. Gap thuộc cây bee, không sửa trong feature này; friction đã file (`.bee/backlog.jsonl`, severity P2) làm địa chỉ flip khi bee sửa (per install-coexistence / 8788e9bb; canary pin sự thật này — `docs/platform/coexistence/spec.md#coexistence` Known Gaps, bản ghi canary cài đặt/coexistence (không có content commit trong repository)).
- Ngữ cảnh soi của context-discovery (xem "Giai đoạn Soi-rõ" trên) chỉ mang cặp hỏi-đáp MỚI NHẤT của một item — bản ghi cổng gộp-mới-nhất, không giữ một lịch sử đầy đủ mọi vòng hỏi-đáp trước đó; nếu một vòng làm-rõ nhiều bước cần nhìn lại toàn bộ chuỗi hỏi-đáp, đó là mở rộng sau (per discovery-context STR30 / cfae0120, chấp nhận cho CoS hiện tại — accepted trade-off, không phải bug).
- Domain thứ hai thật SẢN XUẤT (vd marketing, chạy trên vòng thi công thật `runner/dispatch.mjs`, không chỉ minh họa) — sổ đăng ký đã dựng, `coding` đã retrofit, và nay có tới BA domain fixture (`synthetic`/`triage`/`fixture-marketing`) chạy hết cửa CLI (`add`/`submit --domain`) thật; nhưng cả ba đều là fixture dùng-một-lần. Một domain mang giá trị sản xuất thật vẫn là backlog STR18 tiếp tục (per base-workflow-model / 2ae492d8).
- **Phạm vi tài liệu này chưa phủ hết bề mặt verb.** Spec mô tả đầy đủ chiều vòng đời (`stage` + `status`) và các verb đi trên nó, nhưng CHƯA có mục riêng cho một số verb đang sống: `merge`, `show`, `schedule`. (`gate-approve` đã bỏ; `gate-bypass` và `fgos gate` thuộc `docs/platform/human-gate/spec.md`.) Đây là nợ tài liệu của các tính năng đó, không phải khoảng hở của mô hình vòng đời — ghi nhận ở đây thay vì để `coverage` khai khống (xem frontmatter: `coverage: partial`).
- Lối tổng hợp (nay ở status `retrospective`) đã đóng vòng đầu-cuối: `compound --doc-type` ghi `docType` thật (RUL51 (verb compound — nay là cửa gắn nhãn, không còn là cửa chuyển stage)/52), `--doc-path` ghi linkage nguồn↔tài-liệu (RUL53 (con trỏ tài liệu docPath — trường linkage cộng-thêm trên outcome)), kỹ năng `fgos-coding-compounding` phân loại quadrant và soạn tài liệu người-dùng-cuối, một tài liệu how-to thật đầu tiên đã được sinh có trích dẫn bằng chứng từ capture thật, và một chỉ mục đọc-theo-tag máy-đọc-được (`fgos docs-index` → manifest; area `enduser-docs-index`) đã liệt kê tài liệu đó kèm linkage ngược (per bước-3 compound-learn-enduser-docs). Còn mở, có chủ ý HOÃN sang slice sau: (a) **gộp-sống** — hợp nhất capture thành tài liệu prose sống (dựng lại từ nguồn qua linkage RUL53 (con trỏ tài liệu docPath — trường linkage cộng-thêm trên outcome)/manifest, không mất chi tiết/cấu trúc) — chưa làm; (b) **backfill** nội dung di sản (critical-patterns.md, docs/decisions/) vào bốn quadrant — chưa làm; (c) bề rộng sản xuất tài liệu — mới một tài liệu/một quadrant (how-to) được chứng minh, chưa phủ cả bốn; (d) nghi vấn Diataxis-đủ-hay-không (CONTEXT) để lại cho slice gộp-sống; (e) kỹ năng `fgos-scribing` (đồng bộ BA-spec ở chặng tổng hợp) HOÃN có chủ ý — chỉ dựng khi một bước spec-sync thật được nối (Agent's Discretion, CONTEXT).

**Đã đóng:** dư lượng CAS verb-tương-tác-vs-verb-tương-tác (per fgos-multi-session-checkout Epic 3 / STR35) — từng liệt ở đây, nay đã sửa (xem RUL10 (tiền đề có ngưỡng) bổ chú 2 ở trên và hồ sơ xưởng store-atomic-rmw (nguồn ngoài repo)).

## 14. Presentation Surface

Not applicable — không có màn hình.

## 15. Source Provenance And Coverage

---
area: work-state
updated: 2026-08-12
sources: [phase-1-state-layer, phase-1-review-fixes, phase-2-routing-s1, phase-2-routing-s2, phase-3-compound-learning-s1, phase-3-compound-learning-s2, phase-3-compound-learning-s3-closeout, async-human-gate, stage-intake, stage-clarify, stage-decompose-s1, stage-decompose-s2, pr-lifecycle-s1, install-coexistence, discovery-context, worker-execution, fan-out-parallel, human-rounds, work-item-verb-surface, base-workflow-model-s1, base-workflow-model-s2, self-improve-loop, work-graph-intelligence-s1, work-graph-intelligence-s2a, work-graph-intelligence-s2b, entry-standardization, work-id-tsk-hash, p50-workflow-induct, str61-chat-context-continuity, str68-discovery-judge-robustness, compound-learn-enduser-docs, str77-79-doc-gap-fixes, str83-fgos-slash-commands, str86-runner-headless-git, str73-done-flip-cos-check, str93-discovery-precedence-labels, str7-str8-priority-intent, str51-llm-assist-classify, str46-io-contract-lat2, str46-io-contract-lat3, spec-docs-lifecycle-realignment]
decisions: [9ac6ca50, 0790031c, 451ca088, fd17309a, 55ad2f9f, feed7428, 1a80b4d3, 65c642a8, 9f6b52c8, 9a19eea5, 96a65365, a7c099af, 43f257ae, 44936500, e1218b22, 6f2cbc47, a30a3d3c, 1359ab5e, f1715488, 8788e9bb, cfae0120, 396d9d9e, 2e92b7a5, 5a6900b2, b28487af, 2ae492d8, 76b7a36b, 8d04bba3, 1cd895e1, 38160a70, a2146274, 896219a7, b5c0ba0c, b2d18cc7, b0da87aa, 8cf7effe, 81322763, 28e6184b, 14091e58, 19330e09, bce79d8a, 87536f3f, 9c67c3d1, 6aa67ae4, 1c776c56, 1d336d8a, ea8b9a8d, 757e5dd7, ecfd0d1a, 0f3b6eb0, 0e575f83, ee0f95c3, f69951df, f176c18a, d3445024, a5825b8b, a58a7563, 11d5ebc4, 10a740da, 8fc155eb]
coverage: partial
---

## 16. Related Files

- [README.md](README.md)
- [contracts/cli-io-contract.md](contracts/cli-io-contract.md)
- [architecture/implementation-pointers.md](architecture/implementation-pointers.md)
- [decisions/retired-decision-history.md](decisions/retired-decision-history.md)
- [history/multi-role-harness-distill-record.md](history/multi-role-harness-distill-record.md)
- [spec.md](spec.md)
- [docs/platform/work-state/contracts/cli-io-contract.md](contracts/cli-io-contract.md)

## 17. Lịch sử quyết định

### The root stage `exploring` is renamed `shape` (2026-12-23)

No new D-ADR and no locked law changes. The stage is the one where a design is shaped with a person, and the word now says so. Old words are read, never rewritten: a map in the vocabulary contract resolves them, so no record has to be converted. Measured before the change on the event record, the rendered backlog rows and the question store: no stored stage or ceiling said `exploring`. Rolling back after a release has written `shape` needs those values set back first.

### A planner or shaper asks the owner before an end state (backlog rows `p-twnnonlbe4`, `p-oz6lade6na`; owner question `q-i2257hr52a`; 2026-12-23)

No new D-ADR and no locked law changes.

- **The door refuses, the skill does not have to remember.** `ready` and `settled` start downstream work, so the check sits on the write itself. Why: a rule only in a skill is skipped by a head that does not read it.
- **The approval is an ordinary owner question.** No new question type and no stored approval fact. Why: the question store already holds who answered, how and when.
- **Files cannot carry the two statuses.** The checkpoint drops them from a landed file. Why: the reverse load was a second way in that no check covered.
- **Accepted limits.** A text changed after its approval is not detected, and clocks of two machines are compared as written.

### The stage that knows a value fact writes it (owner decisions in chat and questions `q-oiodg6j3qv`, `q-lq3qxp5gkp`; plan `261222-1138-value-facts-intake-discover`, 2026-12-22)

No new D-ADR and no locked law changes.

- **Intake owns its whole job.** `fgos-clarifying` enriches the text, judges `mission` and `tier` and opens the row when the intent is clear; the secretary calls it and receives the row id. With an unclear intent it asks the person and opens nothing. Why: mission and tier are known from the request itself. `backlog add` carries no domain field.
- **Discover always runs.** It always asks one footprint question (which files and components the change touches), and a clear verdict ends with effort and risk; an unclear verdict writes neither. Why: a fact needs real evidence, and a clear request otherwise has none.
- **Exploring refreshes effort and risk** at its end with the same shared evaluation, because the decisions it locks can change what is touched. It still does not research implementation, shape or split.
- **One shared evaluation, no new verb.** The fragment `core/skills/_shared/value-facts.md` holds the vocabularies, the mapping from discover's judgments and the write rules; the writes go through `backlog add` and `backlog set`. Why: one place says how to judge each fact.
- **The model is a prior.** The skill's judgment is final, and a different pick is recorded with `fgos choose settle`, which measures the model. The options of the row kinds live in the choice component (`docs/platform/choice/spec.md`). The last bullet of this list limits this to mission and tier.
- **The sweep verb `fgos backlog classify` is retired.** Why: one door and no temporary period. The one-time backfill of 2026-12-23 (`--fact-source decide`) wrote mission and tier on the old rows where the model was sure, and left the rest unknown; their effort and risk stay unknown until discover reaches them.
- **`backlog add` takes an optional `value` block**, written with the row under one lock hold, through the same fact check `set` uses. Why: a refused fact leaves no row, and there is no second validation path.
- **The gate `validateApprove` is untouched.** It decides from the plan's real paths after planning; row facts do not feed it.
- **A grant to workers was decided and then replaced.** It gave `fgos choose` and `fgos choose settle` to the workers that run discover and exploring (question `q-oiodg6j3qv`). The next bullet replaces it, and no grant was added.
- **The dispatching session writes effort and risk.** The dispatched discover returns them with evidence and the session that dispatched it writes them with `backlog set`; exploring writes in its own session; the model is not asked for these two (question `q-lq3qxp5gkp`). Why: a confined worker cannot write the event store. Accepted cost: a dispatcher that skips the write leaves the row without effort and risk, and the model is not measured on them.

**Superseded.** This entry replaces «Rows are classified through the decide component, not a separate judge step» (its sweep pass and the model as the writer), and in «Value facts live on the item, written once with evidence» the statements that `add` takes no facts and that the decide component is the writer.

### Ownership of an item knows its machine: epoch-fenced claims, handoff, takeover, pin and hint (discussion `ds-czb3fvckeo`: one machine-aware ownership mechanism, shape P1-P6, takeover after T, two-level fencing, owner pin decision V20 and hint decision V21; plan `261221-1051-host-aware-claims`, 2026-12-21)

The claim ref gained an epoch, the session handle and a machine signature, behind one door; land and the claim verbs refuse `claim-lost` to a machine that no longer holds the epoch, and item facts written under an old epoch are held out of the fold and listed for review instead of lost. A live machine takes over an unpinned claim whose holder is stale past T, or retired, and `--handoff` hands one over on purpose. This replaces the sentence "taking over another machine's claim is not added" in the D-ADR0087 (the work item record decision) consequences below; the claim ref itself, create-only, is unchanged. A pin is a hard constraint and a hint a soft one; both are record facts of the item. **Rejected:** a lock service or a daemon (the presence ref rides the existing timers), pid-style liveness across machines, deleting a lost-claim machine's work (its branch stays; the new holder decides).

### Rows are classified through the decide component, not a separate judge step (discussion `ds-sknrxghtdg`: facts with evidence in one pass, classification a kind of the shared decide component; plan `261220-2125-one-value-order` phase 07, 2026-12-21)

**Superseded** by «The stage that knows a value fact writes it»; kept as history.

No new D-ADR and no locked law changes. Classification is four kinds on the one decide component (`row-mission`, `row-tier`, `row-effort`, `row-risk`; effort and risk are asked apart because one nine-option pair kept the model under the threshold, p-zsfhrpi7y4), so it inherits the component's threshold, decision record and settle path instead of a judge of its own. The pass writes through the phase 01 `backlog set` door with `source: decide`; the order keeps the criteria that read mission, tier and effort-risk off until enough open rows carry them (plan decision (c), 80%). The separate sweep pass that first wrote these facts over the open rows is retired (plan `261222-1138-value-facts-intake-discover`, 2026-12-23); the stage that knows a fact writes it through `backlog add` or `backlog set`.

### A take that differs from the advice is recorded (discussion `ds-sknrxghtdg`: the order advises, a differing take is recorded; plan `261220-2125-one-value-order` phase 04, 2026-12-20)

No new D-ADR and no locked law changes. The order only advises; taking is admission or `backlog claim`. A claim event may carry `deviation {advised, chosen, why}`: `advised` is the owner lens's first item for the stage the claim starts (`execute` for a plan, `plan` for a discussion), `chosen` the best-placed item the claimed artifact answers. A take that answers the advised item, answers no row, or finds an empty lens records none. Any other take is refused `deviation-why-required` (it names the advised item) until `--why <text>` is given. `--advance` and `--release` record none. Admission and the planner's claim pass their own why (`admitted-order:<criterion code>`, `planner-take`), so a supervisor take needs no person. `backlog query deviations [--since <ts>]` reads the folded list.

### P1-P3 are retired and `plans/backlog.md` follows the value order (discussion `ds-sknrxghtdg`: P1-P3 retired; plan `261220-2125-one-value-order` phase 05, 2026-12-20)

No new D-ADR and no locked law changes. A row holds no priority or the owner's `P0`. `backlog add` refuses P1-P3 with `priority-retired`; an old `Created`, `FactsSet` or file that names one folds to none (`held_priority`), nothing in the store is rewritten, and `Created.priority` stays a string so an event written now parses under the code before. A row file renders a `priority` line only for P0; a file written before that still names P1-P3 reads as none, so no diff is a change. `plans/backlog.md` takes its row order from the owner lens (the same facts and signals `query ready` reads, `backlog_host::value_order`) and its Priority column shows `P0`, else the tier, else nothing; the drift check compares rows and every column but Priority, in any order, since the files carry neither the order nor the tier.

### One value order reads for every reader of next work (discussion `ds-sknrxghtdg`: one order for every reader; plan `261220-2125-one-value-order` phase 03, 2026-12-20)

No new D-ADR and no locked law changes. `ready`, `order`, the supervisor's pull and (phase 05) `plans/backlog.md` read one function, the owner lens in `packages/work-item/rust/src/query/value.rs`, over a vector per open non-goal item that a projection folds through one `apply` from work-item events and the question and friction signals the host resolves to rows. `ready` is that order filtered to `todo` rows whose waits are done, `notBefore` passed and ceiling not passed; its `created` sort is gone, `ready()` itself now answers membership in id order. `query order` answers every open non-goal row with its dependency layer, vector and reasons; `--lens` names an agent's own criteria and order over the same vectors, the filters `--area`, `--component` (a row's area is its component), `--domain` and `--stage` narrow without reordering, and nothing is written.

### Value facts live on the item, written once with evidence (discussion `ds-sknrxghtdg`,,; plan `261220-2125-one-value-order` phase 01, 2026-12-20)

**Superseded in part** by «The stage that knows a value fact writes it»: `add` now takes the facts in a `value` block, and the writer is the stage that knows the fact.

No new D-ADR and no locked law changes. Mission, tier, effort and risk are judged facts, not fields a person fills in at `add`: they are written through `backlog set` with the evidence that supports them and the kind of writer, and corrected by a later `set`. The writer is the decide component later; this change only gives the facts a home and the correction door, with `--fact-source decide` reserved for it. The Done-when facet is written with the goal a row serves and ordered as text inside one goal. A fact is optional: an item without it ties on that criterion, and the order switches a criterion off when too few items carry it (plan decision (c)).

### The backlog graph carries typed edges and a proposed state (discussion `ds-h3mryszto4`, plan `261220-1731-backlog-meaning-graph`, 2026-12-20)

No new D-ADR and no locked law changes. An edge has a kind. `dependsOn` and `waitsFor` order work and are read by `ready`, `order` and `top-unblock`; `related` and `supersedes` never order it. `parent` frees a parent only when its children are done, in `top-unblock` and in the goal scope, both asking one graph closure (`packages/graph`) over one edge builder. a machine writes a blocking edge only as `--proposed` (with `--evidence`), a proposed edge changes nothing until a head keeps it with `--accept` or drops it with `--remove`, and `backlog show` marks one `stale` when either row's title moved; the supervisor decides at admission, the lead at claim. candidates are read, not guessed: `backlog query suggest` reads ids named in a row's text and tight directed phrases (the shared-footprint and sibling signals measured below the 0.6 bar and are not shipped), `backlog add` answers up to three `related` rows from the advice floor 0.92 and writes no edge, and `backlog query health` prints the graph's quality numbers; reads write nothing. the lazy review and the sweep are a runbook, not a service; the model-judged pass was dropped because the measured rate of missed blocking dependencies was 1.7% (bar 10%). Measured in the plan's `reports/measure-candidates.md`. Relations and proposals live in the event store and are not rendered into row files, so a machine proposal never costs a commit on main.

### Workflow chaining harvest and cuts (ds-mjoeii6rtx DB6, DB8; plan `261205-1429-workflow-chaining-by-declared-artifacts`, 2026-12-17)

DB8: the deleted Work layer was harvested before chaining replaced it (owner chose option A); what was kept, moved or
dropped is in the plan's `reports/harvest-work-layer.md`. DB6 cuts 2 and 3 (the Work driver loop and the step FSM) were
already absorbed by D-ADR0093 (decision 78 is delete Work) below; only cut 1 was left, and it landed in Supervision
([supervision spec](../supervision/spec.md), decision 2026-12-17). The item record is unchanged: the seam reads an
item's `workType` and `ceiling` from the backlog row a plan or discussion names in `source`.

### D-ADR0093: decision 78 is delete Work; the overlapping deletions of other plans are absorbed (2026-12-15)

Source: plan `261124-1026-harden-next-round` (`reports/phase-00-recount.md` §6 D-R2, D-R3; owner instruction
2026-12-14 that agent decision records replace the per-layer council), owner question Q-B answered by its default (a).

**Decision.** Decision 78 is answered **delete**: the old Work store (`src/state/store.mjs` (deleted in c59e306753), `replay.mjs`,
`status-fsm.mjs` and the files around them), its status machine and its verbs (`add`, `submit`, `discover`, `plan`,
`move`, `edit`, `ask`, `answer`, `handoff`, `decision`, `report`, `list`, `show`, `ready`, `graph`, `stale`, `triage`,
`rollup`, `schedule`, `cleanup`, `conflicts`, `take`, `pick`, `return`, `approve`, `reject`, `review`, `catchup`,
`merge`, `sync-root`, `rebuild`) are deleted, not ported. Only the jobs that live in its files and are not Work get a
Rust owner: the knowledge registry (documentation crate), the decision-question free-text check (questions crate),
the worker-slot ceiling doctor row (supervision) and `main-checkout-reset` (git wiring). The skills, task specs, docs
and scripts that called a Work verb are rewritten onto the native door that does the job (`fgos backlog`,
`fgos questions`, `fgos gate`, `fgos workflow`, `fgos land`, `fgos worktree`); `fgos-coding-driving` is retired,
because its whole job is the Work stage loop.

**Grounds.** §1a already records that the frozen store is deleted, not ported (D-ADR0087 (the work item record in the Event Store), plan `261125-2137`); every
part of the Work frame has a native owner (item record, questions, human gate, land), and the zero-Node outcome
leaves no Node to keep a port in.

**Absorbed deletions (D-R3).** Plan set B `261205-1429` (phases 8–9), set C `261205-2218` (phase 7) and the gate door
plan also delete parts of the frozen Work code. No ownership moves between plans: whichever plan reaches a frozen file
first deletes it; a phase that finds a file already gone shrinks, and a plan that finds it gone after this one lands
does the same.

**Consequences.** Projects with open items in the old store re-create them with `fgos backlog add` (Q-A default (a),
announced in `changelog.d/`); their old events stay readable through `fgos store export`. Sections 2–16 describe the
frozen store and are retired with the code that implements them.

### D-ADR0087: the work item record, structured facts in the Event Store, three-layer status, goals (2026-12-12)

Source: discussion `ds-3in4yb5thk-work-item-record` (its numbered decisions), the amendment of `ds-aj3jnoasai`, plan `261125-2137-domain-agnostic-item-component`.

**Decision.** This record supersedes D-ADR0082 (the backlog and plan file-truth decision) §1 and §6 (`docs/platform/runner/decisions/h-36d872fbb0e5.md`, never edited in place) for structured facts only: a backlog item's status, stage, `workType`, links, goal, ceiling and priority keys are events behind the one `fgos backlog` door. Prose (why, done-when, discussion, design, plan body) stays file truth. By the amendment it also supersedes four numbered items of D-ADR0082 (the backlog and plan file-truth decision):

- item 1: the `plans/backlog.md` index and the item frontmatter are renders of the record, not the truth;
- item 5: a plan turning `done` closes its rows by event, not by an edit of a file;
- item 6: portfolio facts are store events, not git history on main; no portfolio write makes its own commit on main;
- item 7: the cross-machine claim is the create-only claim ref `refs/fgos/claims/<kind>/<id>`, not the land push under the slot.

**Grounds.** The store is the Event Store of D-ADR0055 (events on a machine's own ref instead of git commits): events on the machine's ref, no commit per write, which is measurably faster; the db view and `fgos-graph` stay the second-level view. An earlier wording "committed JSONL" was corrected because L3 points 1 and 4 were superseded. One door and no second family beside it (L10); every write is identified, versioned and idempotent; a render records its blob sha so a foreign agent's markdown-only edit is imported at land and never silently lost. One closed layer-a set for every domain, with b and c as people's names, `paused` added, `retrospective` and `cleanup` moved from statuses to stages, one shared transition table. Closed items move to an archive folder. The core is Rust; Work's Node store and status machine are deleted, not ported. The 298 open frozen Work items are imported once as `parked`, tagged with origin and old `tsk-` id.

**Rejected.** A claim as an Event Store event with a tie-break after sync (the store has no online compare-and-swap); a claim as a commit on main under the slot (a commit per claim, against the amendment); a second door beside `fgos backlog`; a numeric ranking score.

**Consequences.** Taking over another machine's claim is not added: `held-other-machine` stays a refusal. The supervision and event-store specs name the claim ref and point here.

**2027-01-01: row text lives in the record and main holds a dated print** (discussion `ds-qrbrstb7ej-backlog-view-off-main`; plan `261231-1228-backlog-view-off-main`, owner question `q-gjfphpzv3t`). No new D-ADR and no locked law changes. Two decisions of the discussion `ds-3in4yb5thk-work-item-record` are changed for the text of a backlog row only. The first, that facts are in the Store, prose stays markdown, and frontmatter and `plans/backlog.md` are rendered: a row's why, done-when and notes are now in the record, and the row file is printed from it; plan, discussion and spec bodies stay files. The second, that each write re-renders and a hand edit is reverse-loaded at land and on read: a write renders nothing, the trunk is printed on a timer, and a file is taken into the record only by `fgos backlog import`. `fgos backlog checkpoint`, the pending row files, the render ledger and the reverse load in `session write` are removed. Why: every head that closed or corrected a row had to wait for a file to reach main. **Rejected:** new event kinds (a machine not yet upgraded refuses every backlog read), a separate view branch, and a print that imports what it finds.

### 2026-12-15: a row goes to `done` only under `plan-closed`

Plan `261215-2006-plan-close-brings-source-rows-to-done`. Rows stayed open under finished plans, and nothing but the land could close them. `set --status done` now accepts a backlog or todo row when a `done` plan cites it and does not keep it open, reading the main checkout's plan files. **Rejected:** a plain edge with no condition (any head could mark a row `done` with nothing delivered); walking the row through `awaiting-approval` and `delivered` (it records an approval nobody gave); a new repair verb or a `--closed-by` flag (`set` reads the evidence itself).
