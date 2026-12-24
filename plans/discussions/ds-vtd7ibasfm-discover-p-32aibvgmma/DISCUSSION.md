---
id: ds-vtd7ibasfm
title: "Discovery: The Git fetch-mapping fix does not repair missing or stale provenance, so two Event Store refusals cannot point at `fgos doctor --fix` (Git and Event Store, priority medium; owner approved 2026-11-15, routed to OPC)"
status: settled
source:
  - p-32aibvgmma
created: 2026-12-23
case: wf-run-1798053832443-78136909
---


discussion: open

## Hand-off

- **Outcome:** when the event store refuses because of its fetch-mapping record, the refusal itself says how to get out. A missing or incomplete record names `fgos doctor --fix`, which repairs it. A changed remote URL says that a person decides, how to see both URLs and how to go back. `doctor --fix` still never approves a changed URL.
- **Constraints:**
  - The guard stays: no path of `doctor --fix` records an approval of a URL that differs from the recorded one (D1).
  - One home for each text. Doctor repeats two of the three texts by hand today (`apps/fgos/src/wiring/doctor/git.rs:309` and `:362`, against `packages/event-store/rust/src/refspec.rs:23` and `:38`). The event store owns them and doctor reuses them (D3).
  - Result codes `event-store-refspec-missing` and `event-store-remote-changed` do not change. No text prints a URL, because a URL can carry credentials; it points at `fgos events status`, which already shows both.
- **Non-goals:** a verb that accepts a deliberate URL change (row `p-idrdttjvvn`); any change to what doctor repairs; any change to `packages/git`.
- **Acceptance criteria:**
  1. [core] Both `event-store-refspec-missing` refusals of `refspec::pinned_url` (record missing or incomplete, `refspec.rs:23`; mapping missing from the Git config, `refspec.rs:32`) name `fgos doctor --fix`. A test asserts it for each case.
  2. [core] The `event-store-remote-changed` refusal says that `fgos doctor --fix` does not approve a new URL, that `fgos events status` shows the recorded and the current URL, and that setting the remote back to the recorded URL clears it when the change was not intended. It names no command that does not exist. A test asserts it.
  3. [core] The doctor row `git-repository-config` and the store's refusals use the same text from one place.
  4. [core] The existing doctor tests that a moved remote is never approved stay green and are not weakened.
- **Open points that block only part:** none.
- **Source ids:** `p-32aibvgmma` (this work), `p-idrdttjvvn` (follow-up: the accept verb, which will add its name to the remote-changed text), `p-nbczrxpzlt` (plan `261223-0017-reboot-keeps-repository-identity`, which delivered the repair half).

## 1. Trạng thái hiện tại

Round 1, 2026-12-24. The scout answered the point discovery left open: the guard is deliberate, and the way out for a deliberate URL change already has its own row. The item narrows to the refusal texts. Because that drops one sentence of a Done-when the owner approved on 2026-11-15, it needs the owner's `Approve`. That is the only thing still open.

## 2. Mục tiêu & đề bài

The event store publishes to a Git remote, and it records which remote URL was approved when the fetch mappings were set up. Before it syncs it compares the remote with that record and refuses if the record is missing or names another URL. When the item was written, `doctor --fix` repaired neither case, so the refusals could only describe the condition. Since 2026-12-23 the fix repairs a missing or incomplete record. It refuses a changed URL on purpose. What remains is that a person or agent who meets either refusal still is not told what to do.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| S1 | Repair of a missing or incomplete record | **Done** | `install_fetch_mapping` in `apps/fgos/src/wiring/doctor/git.rs`; commits `ad9d8ade44`, `d9b91e1f3d`, `8c42ce5389`; tests in the same file |
| S2 | Is the never-approve guard deliberate? | **Yes** | Plan `261223-0017-reboot-keeps-repository-identity`, phase 2 step 3: "Do not repair a changed remote URL ... a person decides". Its review then closed two more ways around the guard (dispositions 7 and 8). |
| S3 | Did an earlier decision say otherwise? | **Partly** | D20 of plan `261018-0945-event-store-fgos-event-store` said sync refuses "until setup re-runs `ensureFetchMapping`", so setup was once meant to re-approve. D20 also gives the reason for the pin: tracked config can choose the push target. The 2026-12-23 plan is later and stricter. |
| S4 | Did the owner approve the guard in words? | **Not shown** | The owner approved that plan's outcome, criteria and non-goals. The guard is in the phase file, added under that approval, and is not in the criteria. |
| S5 | A way to accept a deliberate URL change | **Separate row** | `p-idrdttjvvn` (proposed). Today only restoring the old URL clears the refusal. |
| S6 | Can a person see both URLs? | **Yes** | `fgos events status --json` carries the provenance URL and the remote URL |

## 4. Quyết định đã chốt

These take effect with the owner's `Approve` of the hand-off above.

| ID | Decision | Why |
|---|---|---|
| D1 | `doctor --fix` never approves a changed remote URL | It runs every fix at once and agents run it unattended. Approving there would send event history to whatever address the config names, which is what the pin exists to stop. |
| D2 | This item delivers the refusal texts; the accept verb stays in `p-idrdttjvvn` | The texts are small and useful now. The verb is a new door with its own design. |
| D3 | The event store owns the refusal texts and doctor reuses them | Two hand-kept copies drift, and this change edits both. |

## 5. Q&A log

- 2026-12-24, extraction from discovery. What the judge returned and the item as written, quoted as data:

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Half of the item is already done: the Rust doctor fix records a missing or incomplete provenance again. The other half, repairing when the recorded URL differs from the remote's URL, contradicts the guard now in code and tests, which leaves a moved remote for a person to decide. The two refusal texts in refspec.rs still name no repair.

**Open: the missing point**

> Should `fgos doctor --fix` approve a changed remote URL, as the item's Done-when says, reversing the current never-approve guard? Or should the guard stay and the item narrow to the refusal texts: the missing-record refusal names `fgos doctor --fix`, and the remote-changed refusal names a manual step that still has to be defined?

**Evidence**

> plans/backlog/p-32aibvgmma-the-git-fetch-mapping-fix-does-not-repair.md:18 - Done-when asks the fix to repair when provenance is missing or its URL differs from the current remote URL, and both refusal texts to name `fgos doctor --fix`; the item was created 2026-11-15.
> apps/fgos/src/wiring/doctor/git.rs:223-231 - MappingRecord::Incomplete is recorded again by the fix; MappingRecord::RemoteChanged means a person decides and the fix never approves it.
> apps/fgos/src/wiring/doctor/git.rs:1108-1117 - a moved remote is left alone; an incomplete record is written again.
> apps/fgos/src/wiring/doctor/git.rs:1668-1694 - test: mappings in config with no recorded approval are recorded again by git-publication-refspecs.
> apps/fgos/src/wiring/doctor/git.rs:1797-1838 - test: the fetch mapping fix never approves a moved remote, even when the record or config is incomplete.
> packages/event-store/rust/src/refspec.rs:21-24 and 36-39 - neither the missing-record nor the remote-changed refusal names a repair.
> docs/platform/git/spec.md:564 - the Git primitive ensureFetchMapping can re-approve the observed remote URL, so reversing the guard is a policy choice, not a missing capability.
> docs/platform/event-store/spec.md:641 - the spec says the doctor row fails on a changed URL; the searched lines of the Event Store and Git specs showed no rule saying whether the fix may re-approve it.
> git log: ad9d8ade44, d9b91e1f3d and 8c42ce5389 (2026-12-23) added the missing-record repair and the mapping approval review fixes, after the item was written; their commit bodies are empty.


**Outcome (the item as written)**

> The Git fetch-mapping fix does not repair missing or stale provenance, so two Event Store refusals cannot point at `fgos doctor --fix` (Git and Event Store, priority medium; owner approved 2026-11-15, routed to OPC)
> 
> 
> # Why
> 
> `installFetchMapping` (`src/setup/git-checks.mjs:109-119`, fix `git-publication-refspecs`) repairs only a missing or obsolete mapping. When the mappings are present but the recorded provenance is missing, or records another remote URL than the remote has now, it does nothing, and `ensure_fetch_mapping` (the only writer of provenance) is never called again. The refusals in `packages/event-store/rust/src/refspec.rs:23,38` therefore name the condition instead of a repair (S4 phase 11 review).
> 
> # Done when
> 
> The fix also repairs when provenance is missing or its URL differs from the current remote URL (inspectGit exposes the recorded provenance); a test per case; both refusal texts name `fgos doctor --fix` again.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.


- 2026-12-24, shaper: answered discovery's open point from the repository (S2 to S5). No direction question was needed before the approval question.

## 6. Thiết kế đã chốt {#design}

The three texts live in `packages/event-store/rust/src/refspec.rs`, beside the code that refuses. Doctor's row reads them from there. Detection, repair and result codes stay as they are.

| Condition | What the text tells the reader |
|---|---|
| No record, or it lacks a wanted mapping | Run `fgos doctor --fix` |
| A mapping is missing from the Git config | Run `fgos doctor --fix` |
| The record names another URL | `fgos doctor --fix` does not approve a new URL. `fgos events status` shows both. If the change was not intended, set the remote back to the recorded URL. |

A mapping can be missing from the config while the URL has also changed. The store then answers `event-store-refspec-missing` first, and the fix it names answers `event-store-remote-changed`. The reader reaches the right text in two steps, and nothing is approved on the way.

## 7. Danh mục hạng mục / task {#tasks}

### One task: the refusals name the way out {#task-refusal-texts}

- **Goal:** acceptance criteria 1 to 4. **Decisions:** D1, D2, D3. **Sibling:** `p-idrdttjvvn` comes later and extends the remote-changed text.
- **Likely files:** `packages/event-store/rust/src/refspec.rs`, `packages/event-store/rust/tests/offline_sync.rs`, `apps/fgos/src/wiring/doctor/git.rs`, one `changelog.d/` file. The planner traces the full footprint.
- **Draft verify:** `cargo test -p fgos-event-store offline_sync`, `cargo test -p fgos --bin fgos doctor::git`, then `fgos coding test run --base <branch point>`.
