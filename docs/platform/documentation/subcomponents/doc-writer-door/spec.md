# Doc Writer Door Specification

```txt
Document type: BA-grade subcomponent specification
Audience: Human reviewer, maintainer, implementation agent, documentation agent
Purpose: Define the one door through which any agent writes, changes, moves or retires maintained documentation, and the steps it follows
Design status: Signed by the owner on 2026-11-12. A change is recorded as a new entry in section 15, decision history.
Implementation: Partial. The door is on: the pre-commit hook calls `fgos doc check --staged` and refuses an agent's commit that adds a file or a section no ticket names (2026-12-29). The retrospective writer (6.4) is implemented in the `fgos-coding-knowledge` skill. The ticket and the checks of the write moment (6.5) are built as `fgos doc ticket`; the checks of the commit moment (6.6) are built into `fgos doc check`. The doors it calls exist (Convention, the knowledge registry, `fgos doc check`, the decision index); the pointer line is the rule unit `core/instructions/doc-writer-door.md`; the dedicated documentation skill and the live templates do not
Canonical: Yes
Provenance: Sections 3, 4, 6.1, 7 and the template concept of the documentation area spec as of 2026-11-07, moved here when the owner split the area into subcomponents on 2026-11-12
Writer type: Agent draft writer
Canonical for: The documentation skill's steps, its dispositions, the pointer line and the live templates
Use this when: Changing how an agent writes documentation, or reviewing why a write grew one document instead of creating another
Do not use this for: Where content belongs (document identity), what is checked (doc-checks), or who admits a creation (admission)
Last reviewed: 2026-11-12
Related:
- docs/platform/documentation/spec.md
- docs/platform/documentation/subcomponents/document-identity/spec.md
- docs/platform/documentation/subcomponents/doc-checks/spec.md
- docs/platform/documentation/subcomponents/admission/spec.md
- docs/platform/work-state/contracts/knowledge-registry.md
- docs/platform/documentation/operations/how-a-document-is-written.md
```

Read with: [documentation area spec](../../spec.md) (the map), [document identity](../document-identity/spec.md), [doc-checks](../doc-checks/spec.md), [admission](../admission/spec.md), [knowledge-registry contract](../../../work-state/contracts/knowledge-registry.md). Worked procedure and examples: [how a document is written](../../operations/how-a-document-is-written.md).

## 1. Current Summary

An agent that writes documentation used to pick a file by itself, and nothing made it look for the document that already holds what it wants to say, so it usually created a new one. The door now stands at both ends of a write: before it, the writer locates, says where it meant to write and saves a ticket for the place it chose (`fgos doc locate`, `fgos doc ticket`); at the commit, the pre-commit hook asks the host (`fgos doc check --staged`) whether every new file or section is the one a ticket names, and refuses the commit when it is not. The writing in between is free, with ordinary tools.

The write door is one procedure that every agent reaches through one always-loaded pointer line, the rule `doc-writer-door`. It does not decide where content belongs, what is checked, or who may create: it calls the subcomponents that do. Its own job is the order of the steps and the default: **grow an existing section; move one section by leaving a link; create only when locate found no owner and admission passed.**

## 2. Scope

### 2.1. In scope

- The always-loaded pointer line and the skill it points to.
- The steps of a write, in order (section 6.1).
- The dispositions: grow, create, promote, supersede, retire (6.2).
- Live templates for new documents (6.3).
- The retrospective writer's default (6.4, item `p-ixrbglli5o`).

### 2.2. Out of scope

- Locate and the axes: [document identity](../document-identity/spec.md).
- The check command and the commit gate: [doc-checks](../doc-checks/spec.md).
- Admission of a creation or a move: [admission](../admission/spec.md).
- Placement and paths: Convention.
- Lifecycle states of user documents: the knowledge-registry contract.

## 3. Entry Points And Triggers

| Trigger | Entry |
|---|---|
| A person or agent asks to write, change, move or retire maintained documentation | the pointer line (one sentence in an instruction seed under core/instructions) sends the agent to the documentation skill; the skill is the only entry |
| A retrospective item synthesizes knowledge | `fgos-coding-knowledge` follows the same steps (6.4) |

## 4. Actors And Access

| Actor | May | May not |
|---|---|---|
| Documentation skill (agent) | Call locate with its intent and save a ticket; read candidates, governance, Convention classify, the registry and decisions; write prose; move one section to another place of the same area when the old place links to the new one (6.2); call `fgos convention`, `fgos doc reserve/register/promote` and `fgos doc check`; request admission | Choose a path by hand; skip locate, the ticket or the check; edit a generated file; move a whole file or a section into another area; promote a user document to `active` without a person; change areas, kinds or registers to get past a refusal |
| Pre-commit hook | Call `fgos doc check --staged` once for the staged documents and refuse the commit on a finding, a host error, a host that does not know the verb or a timeout | Judge anything itself; skip the check on a host error in an activated workspace |

## 5. Concepts

- **Disposition.** What a write does to the documentation: grow, create, promote, supersede, retire.
- **Template.** A starting file for one document kind. Today's templates sit under the documentation history folder and carry a `Document type: History` header, so a copy of one starts with a wrong header. They move under this area's operations folder, where Convention row `doc-guide-runbook-1` already admits them, with their real headers.
- **Surface.** What one audience reads. A surface for another audience (an agent brief, a customer how-to that relies on a fact) links to the owning section or is generated from it; it is never a hand copy.

## 6. Behaviors And Operations

### 6.1. A write, step by step

```txt
Runs when: a request to write, change, move or retire maintained documentation reaches the documentation skill.
Blocked when: locate found an owner and the request would create a second one; admission refused a creation or a move; the target path fails Convention; the check command fails.
What changes: the agent grows the owning section, or creates a document after admission, and runs the check.
Afterwards / side effects: generated projections are regenerated through their existing verbs (decision-index, docs-index); mdview preview runs when governance requires it; the agent reports the disposition and the check output.
```

1. **State what the change asserts**, and choose `area` and `question` for it from their closed lists ([document identity 5.4 and 5.7](../document-identity/spec.md#5-core-model)).
2. **Locate** ([document identity 8.1](../document-identity/spec.md#81-locate-before-every-write)) and read the candidates, opening one to three. Say where you meant to write before you read them (`fgos doc locate --intend <path>[#<section>]`, or `--intend none`): the door cannot tell later whether it changed your mind unless you said so first. Locate gives no verdict; the writer decides, and the decision is logged and saved as a ticket (6.5) before a new file or section is written:
   - `grow`: a candidate section carries the claim; grow it.
   - `move`: one section goes to another place of the same area in this commit (6.2).
   - `ask`: two candidates fit; ask with the decision-question template.
   - `create`: no candidate carries the claim; a creation may be requested from admission, with the locate result and one sentence on why no candidate carries it. Locate never grants it.
   - `no-place`: no value of the closed `area` list fits; the writer never opens a value, and the request goes to admission the same way.
3. **Choose the disposition** (6.2). Grow is the default.
4. **Get the path** from Convention for a platform document, or from `fgos doc reserve` for a user document. Never construct a path by hand.
5. **Copy the live template** when creating (6.3).
6. **Edit.** When growing a section, name the identifiers the change introduces, so the indexer picks them up.
7. **Run `fgos doc check`** ([doc-checks 6.1](../doc-checks/spec.md#61-the-check-command)) on the changed paths before reporting done; it runs the checks the commit will run (6.6).
8. **Regenerate projections**, and preview when required. A surface for another audience links to the owner, or is regenerated from it.
9. **Report** the disposition, the writer's locate decision and the check output.

### 6.2. Dispositions

| Disposition | When | Door |
|---|---|---|
| Grow | locate found the owner, or the writer grows the best-ranked section for new behavior | edit + check |
| Move | one section goes to another place of the same area, in one commit | ticket with `decision: move` and `from`; the new section, a link in the old place, the links that pointed at it corrected; check |
| Create | the writer found no candidate that carries the claim (`create` or `no-place`) and admission passed | admission, then `fgos doc reserve` or Convention path, template, edit, check |
| Promote | a person accepts a provisional user document | `fgos doc promote` |
| Supersede | a new document replaces one; the successor must already be `active` | registry `doc supersede` |
| Retire | the content no longer holds | registry retire, with successor or reason |

A writer moves one section and nothing larger. Moving a whole file, moving a section into another area (the folder under `docs/platform/`) and merging documents are not dispositions of a writer: they come from the observer of [document identity 8.5](../document-identity/spec.md#85-self-improvement) or from a request, through admission, and the commit refuses them with the command that opens the request (6.6). This replaces the rule of the 2026-11-12 signature that no writer moves (section 15).

### 6.3. Live templates

One template per document kind the door creates (spec, contract, architecture, decision, guide or runbook, verification, vision, area and subcomponent portals, user-document roles). Each carries its real header fields, `area` and `question` among them, and no `History` header. The door copies the template; it never writes a header from memory.

### 6.4. The retrospective writer

This is item `p-ixrbglli5o`, and stop 1 of [document identity](../document-identity/spec.md#1-current-summary). The retrospective writer (`fgos-coding-knowledge`) does not write a document per work item. For each item it:

1. states the one to three **claims** the item showed (a fact, rule, failure mode, decision or procedure, one each);
2. for each claim, drafts it in the corpus's language and locates ([document identity 8.1](../document-identity/spec.md#81-locate-before-every-write));
3. when a candidate unit carries the claim, adds the item as **evidence** to that unit (a link to the work item and its decision or incident) and refines the claim's statement only if the item changed it. This applies to a page locate marks `registered` or `unknown`; on an `unregistered` page the writer adds no evidence, edits the section only when the claim changes what it states, and reports `outside the registry: plan:<dir> | <path>#<heading> | <reason>` (the skill holds the three cases);
4. when no candidate carries it, hands the claim and the item's material to an admission request (below).

The story of the item stays where it already is, in the work item and the event log (platform-foundations L1: log against state). Units therefore grow with the number of distinct claims, not with the number of items; most items add a line of evidence and create nothing.

Condition before it ships: a retrospective item whose knowledge fits no section and gets no admitted creation leaves material. Today the cleanup gate (`checkRetrospectiveContent` in `src/state/cleanup-harness.mjs`) accepts only a non-engine decision, a linked existing document or a registry attestation, so such an item parks at cleanup. The completion path (decided 2026-11-12): the writer puts the material into its admission request for a creation, with the locate result, and the retrospective item records `material handed to admission request <id>`. The cleanup gate accepts that record as a fourth kind of evidence, after checking that the request exists and carries the material and the locate result. If admission admits, the document is created from that material; if it refuses, the material stays in the request item, where the observer can use it (for example to propose a sub-area when several requests share an identifier cluster). This changes the cleanup gate's contract, which the work-state area owns; the change is made as a contract change with its owning proof, never as a loosened check. The gate still refuses an engine closing report and still never accepts a manufactured decision. (removed in `ff458fddbb`)

### 6.5. The ticket and the write moment

```txt
Runs when: the writer has read the locate answer and chosen a place, before it writes (`fgos doc ticket --input <ticket> --answer <locate answer>`).
Blocked when: a check of the write moment that blocks finds a fault (nothing is saved).
What changes: the ticket is saved as `.fgos-doc/tickets/<id>.json` at the root of the checkout the writer stands in; nothing else is written, and no prose.
Afterwards / side effects: the directory holds its own `.gitignore` (`*`), written before anything else, so Git, the clean-tree check and a settlement never see it; the next save removes tickets older than 14 days; removing the checkout (the work-checkout removal and `fgos worktree remove`) takes the directory with it and still refuses any other ignored file.
```

The **ticket** holds the claim, the decision (`grow`, `move`, `ask`, `create` or `no-place`), the place chosen (`target` with `path` and `section`), the old place of a move (`from`), the request that asks for a new file (`request`), the places edited with it (`alsoEdits`) and the locate file. The locate file is exactly the one `fgos knowledge attest` and `fgos knowledge handoff` take, read by the same normalizer: there is no second shape. `ask` and `no-place` allow no new text, so they need no target. The host adds two things the writer cannot set: `intended`, the place meant before the search, copied from the locate answer (a ticket whose answer has none, or says `none`, is accepted and counted apart, never as a changed place), and `search`, how complete the search was.

The checks of the `write` moment, in the groups `docWriterDoor.moments.write` lists, each with one case that passes and one that does not:

| Check | Passes when | When it fails |
|---|---|---|
| `search-complete` | the answer was `ready` and not partial | only written on the ticket, with the count of documents that changed since the index was written |
| `candidates-reviewed` | the first 3 candidates of each part and every mention the search missed are in the ticket with a reason or a handling; it cannot prove the answer was not edited before it was handed in | refused |
| `target-writable` | the place exists, is in force (a named section is in the file), and is neither generated nor history | refused |
| `new-file-admitted` | a new file (`create`, or a move of a whole file) has a path Convention admits and a `request` naming an open backlog row, or `plan:<dir>` of a running plan whose footprint names that exact file (both files for a move) | refused |

A plan is read from the trusted main checkout, so a worker's edit of its own footprint is no request. In a project with no `docs/platform/governance.md` Convention's rules are not asked: the path and the kind are left unjudged. A writer that needs a new file and has neither a row nor a plan saves the ticket with `decision: ask`, writes no file and reports it to its lead or head, who opens the row or answers no; a refusal never suggests a new area, a split or another document kind. A check that a project declares with its own command is named in the answer and not run by this verb.

### 6.6. The checks of the commit moment

```txt
Runs when: `fgos doc check` reads a commit's changes (no scope, `--diff <base>` or `--staged`); the pre-commit hook calls it with `--staged` (since 2026-12-29).
Blocked when: an agent's commit has a change no ticket covers, or a promised edit is missing (a person's commit only records them).
What changes: nothing on disk.
Afterwards / side effects: the answer carries the changes found, each check's findings and, when one refuses, a message of at most 20 lines and 2,000 characters that holds the exact `fgos doc locate`, `fgos doc ticket` and `fgos doc check` lines.
```

**What a change is.** The staged tree, the working tree or a range is compared with its base. A *new file* is one the base does not hold. A *new section* is a heading added and not merely reworded (a heading that changed text in the gap between two headings both versions share, at the same level, is a rewording). A *grown place* is one hunk whose added words exceed its removed words by `docWriterDoor.newTextWords`. Only documents of the locate corpus count (Markdown under `docs/`, outside the folders the search profile leaves out), and generated files are left out.

**Which ticket judges which change.** A ticket names one new file or one new heading.

- A new file needs the ticket whose `target.path` is that file. From its first commit until it is on the default branch, its further sections need no ticket: another phase adds them in another worktree, where the ticket is not.
- A ticket for a new file covers it only when its `request` is good: the ticket file lives in the worktree, where a caged worker can write it, so the commit never takes the ticket's word for what `fgos doc ticket` once judged. It judges the request again against the main checkout's backlog and plans (the same function `fgos doc ticket` uses), whatever decision the ticket claims: an open backlog row, or a running plan whose footprint names this exact file (for a whole-file move, the old path too). A ticket with no request, a request that names nothing main holds, a plan that is not running or a closed row does not cover the file, and the refusal says why; a ticket that allows no text (`ask`, `no-place`) never covers a new file. When main cannot be resolved the commit is refused, never let through. A section of an existing file needs no request, so its ticket is judged by its place alone.
- A new section of a file the default branch holds needs a ticket for that file and heading, which also covers the new headings below it. Once the heading is in `HEAD` it is no longer new, so a ticket is used up by itself and nothing marks it. Where no default branch can be named, every file counts as on it.
- A ticket whose target is not in the commit is not looked at (its target place is unchanged by the commit).

**The checks.** `target-matches` and `promised-edits` join `links` as the first group of the moment `commit`. `target-matches` is the rule above and the move rule below. `promised-edits` counts a ticket's `alsoEdits` place as made when its text in the commit differs from its text at the branch point, that is when it is staged or already on the branch since it left the default branch; otherwise the refusal says to commit that edit first, or together. `links` is the documentation check's own rules, and they refuse a person too. A project's own command runs as the next section says, and the checks that search come after it.

**The checks that search** are the second group of the moment, both at `record` by default (a configuration that asks either to `refuse` is refused). They run last, in what is left of the call's one budget of 12 s, and share it with the project's own commands. A search that runs out of time, an index that is partial and a search that fails are recorded as not judged and never refuse. Each looks at the added text of one change; what was returned is settled by saving a ticket for the place, or by moving the text.

- `search-again` asks the search with the 12 most distinctive words of the added text (words that stand in at least 2 and at most a tenth of the corpus documents, the rarest first, in text order), never the whole text: 0.15 s against 26 s. It returns the change when the edited document is not among the first 10 candidates. On 60 real edits that was 18 cases, up to 30 % returned by mistake, which is why it starts at `record` (measured in the plan's trial report, section 3).
- `near-copy` is the share of 8-word runs of the added text that one other document holds, 0.5 or more; generated files are left out. It judges words, not meaning: a copy is found, the same idea in other words is left to the search.

**A project's own command** (`run`, a list of words with no shell) runs in the trusted main checkout, so the script is main's copy and a branch that changes the script changes nothing. It gets the tickets of the checkout and the changed places, with the added text as data, as two JSON files named in `FGOS_DOC_CHECK_TICKETS` and `FGOS_DOC_CHECK_CHANGES`, and answers on standard output one JSON finding `{"file", "line", "reason"}` per line with exit code 0. It must not write in its working directory. A crash, a non-zero exit, an answer that is not that shape or its own `timeoutSeconds` follows the check's `onFail`; a command cut off by the call's shared 12 s is only recorded, so a loaded machine never refuses honest work. A merge runs none.

**The record.** A call that judges changes writes one `fgos.doc.write-check` record per change: the kind of change, whether a ticket covers it, whether the ticket's place differs from the one meant before the search (`no-first-idea` when the writer said it had none, which never counts as a change), the committer, whether the commit was let through, and each check's outcome and time (`passed`, `failed`, `settled`, `not-judged`); never the text. The record's moment is `commit` when the call is marked `FGOS_DOC_CHECK_MOMENT=commit` (the hook sets it) and `manual` otherwise. Only `commit` records that were let through count for the measurement: git runs a refused hook twice and a repaired text may differ, so refused ones are reported apart.

**A move.** The new section stands at `target`, and the old place holds a link to it. A whole file moved, or a section moved to another area (the folder under `docs/platform/`), is refused with the command that opens the request (`fgos backlog add --input <file>`), unless the ticket's `request` is a running plan whose footprint names both the old and the new path. A file moved by `git mv` alone is a new file here, and needs its ticket.

**What the hook does with the answer.** The hook calls the host once, `fgos doc check --staged --json`, when a commit stages a path under `docs/` or a report or journal directly under `plans/`, within the 20 s the hook gives a host call (the call's own budget is 12 s). It prints the warnings, then every finding and every failing check of the commit moment, and refuses the commit when there is one. A host that fails, times out, does not know the verb (an older release was activated again) or answers in another shape refuses a commit that touches documents and names the fix; a warning there would leave documents unchecked. Without any host binary the workspace is not activated and the hook warns and continues. The hook runs from the checkout, so reverting the hook commit stops the refusal with no release.

**Known limits of the refusal** (approved with the plan, 2026-12-27). It does not see text added by a merge, cherry-pick, `rebase --continue` or revert, because git runs no hook there or the parts were written before; `git commit --no-verify`, which any agent that commits by itself can type; an agent program that names no session, which counts as a person; further sections of a new file until it is on the default branch; and headings below a heading that has a ticket. A person's commit is refused for a dead link or a broken header, and the new ticket checks only record for a person.

**Whose commit it is.** The Git driver is told the name of the agent it commits for and passes it to the hook as `FGOS_COMMIT_FOR`, also when a refused hook is run again for its diagnosis; the runner gives its writer id and `session save` the writer id it already has. The check treats a commit as an agent's when that name is set, or when Identity answers a session from the environment. Everything else is a person's: the checks that need a ticket are recorded, not refused, and the link and header rules refuse a person too. **A merge** (`MERGE_HEAD`) runs the link rules and none of the checks that need a ticket. Known limit: a ticket is read from the checkout's `.fgos-doc/tickets/` for 14 days, so a stale ticket whose target place changes again is judged again.

## 7. Rules And Invariants

1. **One door.** Maintained documentation is written through the documentation skill; the always-loaded line points to it and holds no rules itself (proposal 4.4, L8).
2. **Locate before write.** No write skips locate.
3. **Grow by default; create only when admitted.** A lookup that finds no owner is never, by itself, permission to create.
4. **Ask, never guess.** When two candidates fit, the door asks.
5. **Paths come from their owners.** Convention or `fgos doc reserve`, never by hand.
6. **Surfaces are linked or generated.** Never a hand copy of an owned section.

## 8. Contracts Owned

- The skill's step order and the disposition table (6.1, 6.2).
- The pointer line's wording, the rule `doc-writer-door` (the rule `documentation-door` is replaced and only keeps old labels resolving).
- The ticket (6.5) and the checks of the commit moment (6.6), served by `fgos doc ticket` and `fgos doc check`.
- What the hook does with the answer of `fgos doc check --staged` (6.6).
- The template set.

## 9. Contracts Consumed

| Contract | Owner | Use |
|---|---|---|
| Locate | [document identity](../document-identity/spec.md) | owner finding |
| The check command | [doc-checks](../doc-checks/spec.md) | step 7 and the commit hook |
| Admission | [admission](../admission/spec.md) | creations |
| `fgos convention classify` / `path` | [Convention](../../../convention/spec.md) | paths and kinds |
| `fgos doc` lifecycle, `fgos knowledge attest` | [knowledge-registry contract](../../../work-state/contracts/knowledge-registry.md) | user-document slots and lifecycle |
| `fgos decision-index` | decisions (`packages/documentation/rust/src/knowledge/decision_index.rs`): `docs/decisions/index.md`, from the rows the committed file holds; the role-field line under each scoped `D-ADR` heading is edited by hand | regeneration after a decision row changes |

## 10. Edge Cases

- A user document written outside the retrospective flow still goes through the door and the registry.
- A statement that is both a fact and a procedure is split: the fact grows its `current-truth` owner, the steps grow the `procedure` owner, which links to the fact.
- A provisional or reserved document resolves through the knowledge resolver with its lifecycle attached. That is provenance and attestation, not authority.

## 11. Open Questions

1. **Where the pointer line lives.** *Decided 2026-11-12:* one new instruction seed, a file named documentation-door.md under core/instructions, holding one sentence; it was to be rendered by the existing instruction registry into every agent CLI's always-loaded file, with `fgos setup` (retired in 12f8a187a) carrying it to every project that uses fgOS. *Amended 2026-11-27:* the pointer line is a context-engine rule unit, `core/instructions/documentation-door.md` (renamed `doc-writer-door` on 2026-12-29, section 15), written and checked through the [Agent Context Engine](../../../agent-context-engine/spec.md)'s door and compiled into its effective set; there is no separate instruction registry step and no `fgos setup` delivery. No new mechanism (section 15).
2. **The material-only completion path for item `p-ixrbglli5o`.** *Decided 2026-11-12:* the material goes into the admission request, and the cleanup gate accepts that request as evidence (section 6.4). Rejected: loosening the gate to accept a closing report (the gate excludes engine reports on purpose), and attesting the nearest section without growing it (false evidence).

## 12. Implementation Alignment

| Behavior | Status | Next action |
|---|---|---|
| Pointer line | built: the rule unit `core/instructions/doc-writer-door.md`, compiled into the effective instructions; `documentation-door` stays as a replaced rule so an old label resolves | none |
| Ticket and write-moment checks (6.5) | built: `fgos doc ticket`, `fgos doc locate --intend` | none |
| Commit-moment checks (6.6) | built: `fgos doc check` (`target-matches`, `promised-edits`, the move rule, `search-again`, `near-copy`, the project's own commands, the record per change, agent or person, merges); the pre-commit hook calls it with `--staged` and refuses on findings, a failed moment or a host that cannot answer | `return` thresholds once the record has real numbers (the plan's criterion 25) |
| Dedicated documentation skill | planned | write-door phase |
| Live templates | planned | move and fix headers |
| Locate step | planned | after document identity's view and verb |
| Retrospective writer adds evidence to claim units | built (step 2): `fgos-coding-knowledge` follows 6.4 on the shared door, finding the unit with `fgos doc locate` (the interim ripgrep search is gone), growing it with an evidence line and attesting, or handing off to an admission request; the cleanup gate accepts the evidence or the handoff | the dedicated skill and live templates are still planned for step 5 |

## 13. Verification

| Behavior | Owning proof |
|---|---|
| Template headers are real | planned with the live templates (the case moves to the host's `fgos doc check` rules) |
| The retrospective writer grows by default | a case in the owning test of `fgos-coding-knowledge`'s cleanup path |
| The cleanup gate accepts a material handoff to an admission request, and still refuses an engine report | cases in `test/state/cleanup-harness.test.mjs`, the gate's owning test (removed in `ff458fddbb`) |
| The ticket reads the locate file attest takes; each write-moment check passes and fails; tickets are kept and pruned | `packages/documentation/rust/tests/writer_door.rs` |
| The verb saves in the checkout's ignored directory, refuses with the way to ask, and works in a project that is not fgOS | `apps/fgos/tests/doc_ticket.rs` |
| Removing a checkout takes the ticket directory and refuses other ignored files | `packages/execution/checkout/tests/work.rs` and `checkout.rs` |
| What a change is, which ticket judges which change, the promised edits, a move, a merge, a person's commit, and the length of the refusal | `packages/documentation/rust/tests/writer_door.rs` (module `commit_moment`) |
| The searches pass, return, settle by a ticket, run out of time or fail without refusing; a project's command runs first and follows its `onFail`; each change is recorded | `packages/documentation/rust/tests/writer_door.rs` (module `commit_moment`) |
| The binary refuses an agent's commit and records a person's, reads the index, skips a merge's ticket checks, runs the project's command from main's copy within its limit, and leaves one record per judged change | `apps/fgos/tests/doc_check.rs` |
| The hook hands the staged documents to the host once, prints its findings, and refuses a commit when the host cannot answer; with the built host a new section needs its ticket, a short edit passes unrecorded, an edit of 40 words or more passes and is recorded, and a moved section needs its link | `test/e2e/root-file-guard-hook.test.mjs` |
| The commit hook names the agent it commits for, on both routes | `packages/git/rust/tests/scoped_commit_sync.rs` (the driver and the replay), `apps/fgos/src/wiring/session_write_publish.rs` (`session save`) and `apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs` (the runner) |
| End to end | one wiring proof: a write with an existing owner grows it and creates nothing |

## 14. Related Files

- [Documentation area spec](../../spec.md)
- [Document identity](../document-identity/spec.md)
- [doc-checks](../doc-checks/spec.md)
- [admission](../admission/spec.md)
- [Knowledge-registry contract](../../../work-state/contracts/knowledge-registry.md)

## 15. Decision History Summary

- 2026-11-06, owner review: the owner of content is found by what it asserts, never by topic; the audience decides only the surface.
- 2026-11-06, architecture panel and owner: "no match, then create" is withdrawn; a missed lookup never grants create. Item `p-ixrbglli5o` opened.
- 2026-11-12, owner: the documentation area is split into subcomponents; the owner-finding step becomes locate from document identity.
- 2026-11-12, owner: the pointer line is a fifth instruction seed, documentation-door.md under core/instructions; a retrospective item with material only hands it to an admission request, and the cleanup gate accepts that request as evidence, as a contract change owned by work state.
- 2026-11-12, owner: spec signed.
- 2026-11-13: the locate step's three verdicts (`owner-found`, `ambiguous`, `none-above-threshold`) are replaced by the writer's decision after reading (`grow`, `ask`, `create`, `no-place`), matching document identity 8.1 and pkm's locate, which give no verdict from a score.
- 2026-11-27, planning step 2: the pointer line of section 11 item 1 is a context-engine rule unit compiled into the effective set, not an instruction-registry block and not a setup-delivery step (setup was removed in 12f8a187a); the signed decision's wording stays above with this entry as its amendment.
- 2026-12-27, planning step 2: tickets live in `.fgos-doc/` at the checkout root, ignored through its own `.gitignore`, because it is the one place a worker and a head can both write and the committing host can read; a running plan whose footprint names the exact file counts as the request for that file (the planner's reading, for the owner to confirm); the writer says where it meant to write before it searches, so that "the door changed the place" is measured against that first idea and not against the first search result.
- 2026-12-29, implementation (core write door plan, phase 14; the decisions of discussion `ds-lorujvg22u-core-write-door`): the door is on. It serves every agent that edits documentation, not only the retrospective writer; it checks at both ends, at the ticket and at the commit, and leaves the writing free; the checks are configurable data; the component is named `doc-writer-door` in every place in force; a refusal judges the amount of new text, not creating against editing; and a writer may move one section. The pre-commit hook calls `fgos doc check --staged` and no longer loads a script (the script doc-health.mjs is deleted; its rule cases live in the Rust suites), so a commit that adds a file or section with no ticket is refused and a host that cannot answer refuses it too; the old rule `documentation-door` stays replaced; a writer moves one section in one commit when the old place links to the new one, and a whole file or another area goes to a request, replacing "a writer never moves" of 2026-11-12. The old rule's `valid_to` and the new rule's `valid_from` are the same day; `valid_to` is inclusive, so the compiled set holds both that day and only the new rule from the next day, and the repository's own tests (the shipped set is every core rule unit, and every unit is in force on the newest start date) keep passing.
- 2026-12-27, implementation (core write door plan, phase 16): the checks of the commit moment that need a ticket run in `fgos doc check`; the commit door names the agent it commits for (`FGOS_COMMIT_FOR`) so a runner started from a shell is still an agent; a person's commit records what an agent's refuses; a merge skips them; the refusal message stands alone in 20 lines.
