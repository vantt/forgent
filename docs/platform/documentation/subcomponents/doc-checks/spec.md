# Documentation Checks Specification

```txt
Document type: BA-grade subcomponent specification
Audience: Human reviewer, maintainer, implementation agent, documentation agent
Purpose: Define the one command that checks maintained documentation, the body rules it runs, where it runs, and the commit gate that makes its refusal real
Design status: Signed by the owner on 2026-11-12. A change is recorded as a new entry in section 15, decision history.
Implementation: Partial. The host serves `fgos doc check` (2026-12-27), with the commit moment's ticket checks (2026-12-27); the pre-commit gate calls `fgos doc check --staged` and refuses on findings, a failed commit moment or a host that cannot answer, and the Node script `doc-health.mjs` is deleted (2026-12-29); the identity rules wait for the document identity phase, and the registry repairs that write state or delete a file wait for the owner
Canonical: Yes
Provenance: Sections 6.2 to 6.5, 10, 11.1, 12 and 13 of the documentation area spec as of 2026-11-07, moved here when the owner split the area into subcomponents on 2026-11-12
Writer type: Agent draft writer
Canonical for: The documentation check command, its rules and the documentation commit gate
Use this when: Adding or changing a documentation body rule, wiring the check into a door or a hook, or reading a check finding
Do not use this for: Placement rules (Convention), the axes and locate (document identity), or registry lifecycle (knowledge-registry contract)
Last reviewed: 2026-12-29
Related:
- docs/platform/documentation/spec.md
- docs/platform/documentation/subcomponents/document-identity/spec.md
- docs/platform/convention/spec.md
- docs/platform/work-state/contracts/knowledge-registry.md
- docs/platform/governance.md
```

Read with: [documentation area spec](../../spec.md) (the map), [document identity](../document-identity/spec.md), [Convention spec](../../../convention/spec.md), [knowledge-registry contract](../../../work-state/contracts/knowledge-registry.md), [governance holder table](../../../governance.md#decision-scope-to-holder-table).

## 1. Current Summary

One command checks documentation: `fgos doc check`. It runs five body rules (links resolve, metadata header, dead backticked paths, verb reference, rule-claim owner) over the whole platform corpus, Convention check plus the same rules over a list of paths, the documents a change touched or the staged ones. The pre-commit hook calls it on the staged documents and refuses the commit on any finding. Before 2026-11-22 it ran three rules over the working tree, in the test suite only.

This subcomponent makes the check the one gate a documentation change passes, wherever the change is made:

- it takes a list of paths, so the write door and the hook check only what changed;
- it gains the body rules that keep claims honest: named verbs exist, a rule has one owner, and the rules document identity needs;
- it reads staged content and refuses the commit when it finds something, including when the host fails.

It replaced the Node script doc-health in one change (L10): every caller moved to the verb and the script was deleted on 2026-12-29, so there is one checker.

## 2. Scope

### 2.1. In scope

- The check command: inputs, rules, output, exit code (section 6.1).
- Body rules: the three existing ones, the verb reference rule (6.2), the rule-claim owner rule (6.3), and the hosting of document-identity rules (6.4).
- The commit gate: staged reads, the selected change types, host failure posture (6.5).
- Where registry lints run, and the registry repairs the gate would otherwise inherit (6.6).
- The sweep of known findings needed when the rules land (section 10).

### 2.2. Out of scope

- Placement verdicts. Convention decides them; the check calls `fgos convention check` and reports its verdict.
- What the identity rules mean. Document identity defines `area`, `question` and identifier resolution; this subcomponent runs those rules.
- A project's own checks. They are configuration of the write door (`docWriterDoor.checks`, [doc-writer-door 6.6](../doc-writer-door/spec.md#66-the-checks-of-the-commit-moment)), not rules of this command.
- A skill-name existence check.

## 3. Entry Points And Triggers

| Trigger | Entry |
|---|---|
| The write door's check step | the check command on the changed paths |
| A retrospective item commits documentation | `fgos-coding-knowledge` calls the same command before it commits |
| A commit stages files under `docs/` | pre-commit runs the command on the staged documents |
| `npm test` | the live self-check case (`fgos doc check --all`) checks the whole platform corpus |
| By hand | the command, with paths or without |

## 4. Actors And Access

| Actor | May | May not |
|---|---|---|
| `fgos doc check` | Read files or staged content, the classify answer, the command listing, the holder table | Write files; decide placement |
| Convention | Decide path, kind, cardinality and the reserved flags | Read document bodies |
| Pre-commit hook | Run the command on staged documents and refuse the commit | Skip it on a host error in an activated workspace |

## 5. Concepts

- **Finding.** One rule violation: file, line, rule id, message.
- **Canonical document.** A document Convention classifies as canonical and outside the past-state kinds (`history`, `decision`, `verification`). Most rules apply only to these.
- **Command listing.** The `commands[].name` set printed by `fgos --help --json`, the one machine list of `fgos` verbs, plus the hidden verb `internal`.
- **Rule claim.** A rule definition written as a bold rule id with its title in parentheses, for example `**RULn (title)**`, plus D-ADR numbers and the laws L1–L10. Its key is (holder, id), because an id is unique only inside its holder: 48 RUL ids are reused across holders with different meanings.
- **Holder.** The document that owns a rule, resolved through the governance holder table.

## 6. Behaviors And Operations

### 6.1. The check command

```txt
Runs when: the write door's check step, pre-commit on staged docs, the test suite, or by hand.
Blocked when: never; it only reports. A non-zero exit is the refusal.
What changes: nothing on disk.
Afterwards / side effects: prints each finding with file, line and rule id; exits non-zero on any finding.
```

The command is `fgos doc check`. Given a list of paths, it runs Convention check and every body rule on those paths. Without paths it checks the whole platform corpus, as the live test does today. This is the one documented command for acceptance item 6 of the documentation proposal.

| Rule | Status | Applies to |
|---|---|---|
| Links resolve | exists | all documents |
| Metadata header | exists | documents that are not metadata-exempt |
| Dead backticked paths | exists | canonical documents |
| Verb reference (6.2) | exists | canonical documents |
| Rule-claim owner (6.3) | exists | all platform documents |
| Identity rules (6.4) | new, defined by document identity | as document identity says |

The host serves the same rules as `fgos doc check [--all | --staged | --diff <base>] [<path>...] [--json]` (`packages/documentation/rust/src/doc_checks/`, wiring `apps/fgos/src/wiring/doc_check.rs`), so a project that has no Node, and a confined worktree, can run them. It writes nothing and exits 1 on a new finding. The scope picks the documents: none means the documents the working tree changed against `HEAD`, untracked ones included; `--diff <base>` the ones changed against that commit; `--staged` the ones the index changed; paths, those; `--all` the corpus. With a scope, a finding the base version of the same file also has is reported as `old` and does not refuse (a link the change broke by removing its target is new, though the file's text did not change). Convention runs in process, and the call carries its time budget of 12 seconds in its answer. A project without `docs/platform/governance.md` gets the links rule alone over its `docs/` Markdown: the other rules describe fgOS's own platform documents. `--staged` judges the index's text of the paths the commit changes (`index_blob_ids` of the Git door) and the working tree's text of every other document, so an unstaged edit on top of a staged path changes nothing. A call with no scope, `--diff` or `--staged` also runs the checks of the `commit` moment that need a ticket ([doc-writer-door 6.6](../doc-writer-door/spec.md#66-the-checks-of-the-commit-moment)). The vectors of `packages/documentation/contracts/doc-checks-vectors.v1.json` hold the answers of the deleted script, and the host reproduces them.

### 6.2. Verb reference rule

In a canonical document, each backticked `fgos <verb>` names a verb in the command listing, with two exceptions:

- the same line pins a commit sha, which is how documents already record a removed verb;
- the document's header says `Canonical: No`, as in an unsigned draft.

The exemptions are those of the dead-path rule. No pattern on prose context words is used.

Known limit: the command listing is the activated host's (`fgos --help --json`, section 9), so a commit that adds a verb and documents it in the same change is refused until the activated host carries the verb. Accepted for now (2026-11-22).

### 6.3. Rule-claim owner rule

The same rule id with the same title must not be defined in two holders. A second holder cites the owner instead of repeating the definition.

This catches the 7 duplicated claims found on 2026-11-06: the event-log rules numbered 1–3 and 5–8 (single append-only log, one write door, write order, expectation-checked writes, exit-code categories, item schema, dependency targets), each defined in both `docs/platform/work-state/spec.md` and `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`. It does not use the `Canonical for` header, which is boilerplate (one string is shared by 60 documents).

The same id with a different title under two holders is allowed: ids are holder-local.

### 6.4. Identity rules hosted here

[Document identity, section 8.4](../document-identity/spec.md#84-filling-and-checking-the-axes) defines three duties that run inside this command once its view exists:

1. extract narrowing values and update the search view;
2. report a narrowing value that does not resolve against its register (the verb and dead-path rules above are the first two kinds);
3. report a section with no `area`, a `question` outside its closed list, or a `question` that does not fit its document kind.

They land in the document identity phase, not in this subcomponent's first phase.

### 6.5. The commit gate

This is item `p-cd2ejz7wa5`. It comes first because a promise that "commit refuses" needs it. Its one contract change: Convention `classify` takes many paths and answers one shape (`{classifications: [...]}`), so the gate classifies every document it needs in one call:

- `fgos doc check --staged` reads the staged content (the Git index) for the paths the commit changes, not the working tree, so a commit cannot pass on unstaged edits.
- The pre-commit document block selects changed files with `ACMRD`, not `ACR`, so modified and deleted documents are checked, and it makes one host call, `fgos doc check --staged --json`, within the 20 s a hook gives a host call.
- In an activated workspace, a host error, a timeout or a host that does not know the verb (an older release was activated again) refuses the commit and names the fix; a warning would leave documents unchecked. Without a host binary the workspace is not activated and the hook warns and continues (`.githooks/pre-commit`).
- Convention runs once for all staged paths, inside the host call.
- Documentation findings refuse the commit (the owner's answer to the pre-commit posture question).

### 6.6. Registry lints and repairs

The registry lints judge history-derived state, so they run in `fgos knowledge status` (its `findings`, module `packages/documentation/rust/src/knowledge/lints.rs`), not in `fgos doctor`. The registry has no file projection; doctor does not read it. The lints are `doc-alias-broken`, `doc-active-duplicate`, `doc-current-path-missing`, `doc-source-unreachable`, `doc-near-duplicate`, `doc-provisional-aged`, `doc-topic-oversized`, `doc-role-underused`, `doc-source-conservation`.

Repairs the gate would otherwise inherit:

- `doc-provisional-aged` parses `updatedAt` before subtracting. Today it subtracts an ISO string, gets `NaN` and never fires. Choosing its age cutoff is a policy change and is named as one.
- `docRegistry.topicMaxDocs`, which the lints read, is declared in the config schema.
- The 19 tracked user documents missing from the registry are registered, and the one registered path missing on disk is resolved.
- The tracked, empty `.fgos/docs/enduser-docs-index.json` is removed if no reader is found; otherwise its readers move to `docs/enduser-docs-index.json`.

## 7. Rules And Invariants

1. **One checker.** Body rules live in `fgos doc check`; placement stays in Convention. No second checker is added.
2. **Named verbs exist.** A canonical document names only `fgos` verbs that run, unless it pins the commit that removed them.
3. **One owner per rule claim.** A repeated definition is a finding, not a style issue.
4. **Checks run where writing happens.** At the write door and in pre-commit on staged content, not only in the test suite.
5. **The check reads what will be committed.** Staged content, never the working tree, when run from the hook.

## 8. Contracts Owned

The output of the check command: one line per finding with file, line, rule id and message; exit code non-zero on any finding. This is the format the deleted script used extended by the new rule ids.

## 9. Contracts Consumed

| Contract | Owner | Use |
|---|---|---|
| `fgos convention classify` / `check` | [Convention](../../../convention/spec.md) | kind, canonical, metadataExempt, generated; placement verdict |
| `fgos doc ticket` tickets and the commit moment's checks | [doc-writer-door 6.5 and 6.6](../doc-writer-door/spec.md#65-the-ticket-and-the-write-moment) | the checks that need a ticket, run by `--staged` |
| `fgos --help --json` | the verb manifest (`packages/host-runtime/contracts/command-manifest.json`) and native descriptors (`apps/fgos/src/main.rs`) | command listing |
| Holder table | [governance](../../../governance.md#decision-scope-to-holder-table) | rule holders |
| Identity rules | [document identity](../document-identity/spec.md) | rule meaning, registers |

## 10. Edge Cases And Known Findings

Edge cases:

- A verb mentioned as removed with no sha is a finding. The fix is to add the removing commit sha, as documents already do for dead paths.
- A planned verb in a signed spec is a finding. A spec that plans a verb stays `Canonical: No` until the verb exists.
- A path that exists only as an untracked file passes on the machine that has it and fails elsewhere; reading staged content closes this for commits.

Known findings to sweep when the rules land:

- The 7 duplicated rule claims of 6.3: work-state keeps them, because they are event-log and write-door rules and the holder table names work-state for them; the runner subcomponent cites them.
- Removed or planned verbs named without a sha: `docs-lease` (holder-lock spec), `repair` (work-state spec), `evolve` (runner subcomponents) and `unlock` (runner spec). The planned `secrets` sits in an unsigned draft and is exempt.

Swept on 2026-11-22, with one deviation from the text above: the runner subcomponent's rules 1–3 and 5–8 were not repeats of the work-state rules but runner rules under borrowed titles, so they received titles of their own instead of citations (accepted by the lead, 2026-11-22); work-state keeps its definitions.

## 11. Open Questions

1. **Age cutoff for `doc-provisional-aged`.** *Decided 2026-11-12: as recommended.* A policy choice, not a fix. Recommendation: 30 days, reported, not refusing.
2. **The shell wrapper and `--`.** *Decided 2026-11-12: as recommended, a separate item.* The `fgos` shell function appends `--dir <root>` after the arguments, so `fgos convention check -- <path>` receives `--dir` and the root as extra paths and fails. Passing `--dir` before `--` works around it. Recommendation: fix the wrapper to place `--dir` before a `--` separator, as its own item, because the hook and the write door will call `convention check` with paths.

## 12. Implementation Alignment

| Behavior | Status | Evidence | Next action |
|---|---|---|---|
| One check command over paths | done | `e87c4981e` (the script, deleted 2026-12-29); now `fgos doc check` | — |
| Verb reference rule | done | `e87c4981e`; sweep `9a132efa9` | — |
| Rule-claim owner rule | done | `e87c4981e`; sweep `9a132efa9` | — |
| Staged reads and pre-commit wiring | done | `.githooks/pre-commit`: ACMRD paths, one host call `fgos doc check --staged --json`, findings, a failed commit moment and a host that cannot answer refuse (2026-12-29; before it `9a2545183` ran the script) | — |
| The check in the host (`fgos doc check`) | done | `packages/documentation/rust/src/doc_checks/`, `apps/fgos/src/wiring/doc_check.rs`; the vectors give the script's answers on fixtures and on the corpus (644 documents, 3133 links, no finding) | the hook and the callers moved to the verb and the script was deleted (phase 14 of the core write door plan, 2026-12-29) |
| Registry lints in `fgos knowledge status` | done | `a16fce064` | — |
| Lint repairs | partial | `df4a104dc`: `doc-provisional-aged` parses `updatedAt`, 30-day cutoff, reported as a warning; `docRegistry.topicMaxDocs` in the config standard and schema | registering the 20 unregistered end-user docs and retiring the deleted one are registry writes; removing `.fgos/docs/enduser-docs-index.json` (no reader found) is a deletion; both wait for the owner |
| Identity rules | planned | document identity 8.4 | document identity phase |

## 13. Verification

One owning proof per behavior, in the file that owns the module:

| Behavior | Owning proof |
|---|---|
| Path input, the verb rule and the rule-claim rule | the rule cases of `packages/documentation/rust/tests/doc_checks.rs` (the script's cases of `test/scripts/doc-health.test.mjs` retired with it) |
| Whole-corpus wiring | the live case of `test/scripts/doc-health.test.mjs`, which calls `fgos doc check --all` |
| The host's rules reproduce the script's answers (readers, rules, scenes), a project without governance gets the links rule alone, an old finding does not refuse | `packages/documentation/rust/tests/doc_checks.rs`, over `packages/documentation/contracts/doc-checks-vectors.v1.json` |
| `fgos doc check` over the binary: the corpus answer, the scopes of a call, the staged text and the commit moment's refusal | `apps/fgos/tests/doc_check.rs` |
| Staged reads and pre-commit wiring | the documentation cases of `test/e2e/root-file-guard-hook.test.mjs` |
| Aging-check fix | a case in `packages/documentation/rust/tests/knowledge_lints.rs` |

Done means: `npm test` and `cargo test --workspace` are green apart from tests that fail the same way on main, and the check command passes on the swept corpus.

## 14. Related Files

- [Documentation area spec](../../spec.md)
- [Document identity](../document-identity/spec.md)
- [Convention spec](../../../convention/spec.md)
- [Knowledge-registry contract](../../../work-state/contracts/knowledge-registry.md)
- [Governance](../../../governance.md)

## 15. Decision History Summary

- 2026-11-06, owner, after the architecture panel: item `p-cd2ejz7wa5`, an honest commit gate for documentation checks, opened apart from the identity work. Documentation findings refuse the commit; a host error refuses it in an activated workspace.
- 2026-11-12, owner: the documentation area is split into subcomponents; the checks become this spec, and their first phase comes first in the order.
- 2026-11-12, owner: section 11 accepted: `doc-provisional-aged` reports after 30 days without refusing; the shell wrapper's `--dir` placement is fixed as its own item.
- 2026-11-12, owner: spec signed.
- 2026-11-22, implementation: path input, the verb reference and rule-claim owner rules, the staged pre-commit gate and the aging repair are built. The verb and dead-path rules share one exemption test (a pinned commit on the line; classify not canonical or past-state; a `Canonical: No` header), so the dead-path rule now also skips `Canonical: No` documents. The command listing is the `fgos --help --json` answer of the workspace's host (section 9), asked only when a checked document names a verb; a commit that adds a verb and documents it in the same change is therefore judged against the activated host, and passes once that host carries the verb. Sweep: retired verbs in canonical documents pin their removing commit or name the current door. Runner rules 1–3 and 5–8 carried the work-state titles over runner bodies that say something else, so they were retitled after their own bodies rather than replaced by citations; work-state keeps its definitions. The 6 documents with invalid YAML frontmatter were already quoted on 2026-11-14 (`51f39d252`); none remains. Section 6.5's "changes no contract" no longer held: Convention `classify` was widened to many paths with one answer shape, its only caller moved in the same change.
- 2026-12-27, implementation (core write door plan, phase 11): the check runs in the host as `fgos doc check`, over a document source behind a port and Convention in process; a finding the base version of the same file also has is reported as old and does not refuse; a project without the governance document gets the links rule alone. The script stays the hook's checker until its callers move; the vectors keep the two answering alike.
- 2026-12-27, implementation (core write door plan, phase 16): `--staged` reads the index's text of the changed paths (the Git door's `index_blob_ids`), and a call that reads a commit's changes also runs the commit moment's ticket checks (doc-writer-door 6.6). The hook still calls the script.
- 2026-12-29, implementation (core write door plan, phase 14): the pre-commit hook calls `fgos doc check --staged` and the Node script doc-health and its link reader are deleted, so one checker remains; its rule cases live in the Rust suites and the end-user docs index, the decisions index and the id registry proofs stay in `test/scripts/doc-health.test.mjs`. A host that cannot answer, or does not know the verb, refuses a commit that touches documents.
