---
contract: plan-v1
title: "Each branch land records whether the exact tree of its branch was verified"
status: draft
base: 58cdd5cc7fb1f045602bb5349c9bd62d7221bccf
blockedBy: []
footprint:
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/land/verification.rs
  - apps/fgos/src/pack_exec.rs
  - apps/fgos/tests/pack_release.rs
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - packages/land/rust/observe-kinds.json
  - packages/host-runtime/contracts/domain-pack.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/rust/src/packs.rs
  - packages/host-runtime/rust/tests/packs.rs
  - domains/coding/pack.yaml
  - domains/coding/rust/tests/verify.rs
  - docs/platform/land/spec.md
  - docs/platform/host-invocation-routing/spec.md
  - changelog.d/261226-1243-land-records-branch-verification.md
  - plans/261226-1243-land-records-branch-verification/**
source:
  - plans/discussions/ds-k67yflabxj-discover-p-tf4smfnrei/DISCUSSION.md
  - p-tf4smfnrei
created: 2026-12-26
---

# Each branch land records whether the exact tree of its branch was verified

Mode: standard (3 flags: public contract, a recorded data shape, several components). Not smaller: the pack manifest, the
land answer and the land attempt record each gain a field.

## Outcome

`fgos land <branch>` puts a branch on main and trusts that its caller verified it. After this plan each branch land also
records what `fgos coding verify` last said about the exact tree at the branch tip: `passed`, `failed`, `none` or
`unreadable`. No land is refused, and none ends differently, because of it. The owner can then read how often code
reaches main unverified and decide about refusing with numbers (owner's answer to `q-w3jvzqtp4m`).

## Acceptance criteria

1. [core] A branch land writes the verification state of the branch tip's tree on its `fgos.land.attempt` record. Tests
   prove `passed`, `failed`, `none` and `unreadable`. Proof: `apps/fgos/src/wiring/land/verification.rs` (the four
   states), `apps/fgos/tests/pack_release.rs` (the record of a real land).
2. [core] A branch changed after its passing verify is recorded `none`, not `passed`. Proof: `pack_release.rs`.
3. [core] In each of those cases the land still ends as it would have without the record. Proof: `pack_release.rs`.
4. [core] The answer of `fgos land` for a branch shows the same state: in the JSON and the text of a
   delivered land, and in the refusal text of a refused one. Proof: `pack_release.rs`.
5. [core] Where no shipped pack declares verification records, and for a `--paths` land, the field is absent, not
   `none`. Proof: `pack_release.rs`.
6. [core] `docs/platform/land/spec.md` and `packages/host-runtime/contracts/domain-pack.v1.json` describe the field and
   the declaration. The spec still says that a land trusts its caller's verification.
7. [core][live-proof: secretary] 14 days after the release that carries this is activated, the secretary reads the share
   of `passed` among landed branches other than `discussion/*`, per machine, and reports it to the owner. When it is over
   half, the secretary asks the owner whether a land should now refuse.

## Non-goals

- Refusing a land.
- Changing `fgos coding verify`, `verify.checks` or what a pass means.
- Telling the branch's own red from red already on main.
- Sharing records between machines.
- Verifying main after a land (`p-ch3ylgdvwj`).
- Counting `fgos release check` as a verify record (D4).

## Facts, checked on 2026-12-26

- `fgos coding verify` files evidence at `.fgos/runtime/coding/verify/<tree>/<mergeBase>-<digest>.json` in the main
  checkout, with `tree`, `at` and `passed` (`domains/coding/rust/src/verify.rs`). A refused or interrupted verify writes
  nothing.
- Measured on fg-server2 for the 30 branches other than `discussion/*` that it landed since 2026-12-22 (its attempt
  records), by the tree of each landed tip: 6 `passed`, 3 `failed`, 21 `none`. Main holds 17 more such lands without a
  landed record here; no evidence for them is here either. The discussion's zero passes were counted on fg-server, another
  store, so the two numbers show no trend.
- The ticket that lets a confined lead run verify is delivered (plan `261223-2330-lead-verify-ticket`, `done`). The
  discussion expected a share near zero until then; it can now rise.
- Prior art: a pack already tells the land what to read through `generatedFiles` and `planModel`, both read by
  `packs.rs` from one walk over the shipped packs (`shipped_all`). This plan adds a third key the same way. No earlier
  reader of verify evidence exists: a search for `coding/verify` finds the writer, its tests and docs.
- `GitDriver::read_objects` already gives a commit's tree; the land crate and the coding pack both read it that way.

## Approach

**The declaration** (D3). `pack.yaml` gains an optional key `verificationRecords`: a literal repository-relative
directory, for coding `.fgos/runtime/coding/verify`. The contract fixes the layout under it:
`<tree>/<any name>.json`, one JSON object with `tree`, `at` (RFC 3339) and `passed` (boolean). `verify.rs` keeps its own
constant; its test file ties both the directory and the layout of a file it really wrote to the declaration.

**The tree** (D2). The land already resolves the branch tip in each attempt. `LandRun` reports the last tip it read,
delivered or refused, beside `outside_steps`. The host reads that commit's tree with `read_objects`. Reading the tip before the land
instead could record `passed` for a branch that moved in between.

**The state** (D1). A new host module, `wiring/land/verification.rs`, returns one of four words and has no error path:

| Found under `<dir>/<tree>/` in the main checkout | State |
|---|---|
| the directory does not exist, or lists cleanly with no `.json` entry | `none` |
| the directory cannot be listed to its end, or holds more than 64 `.json` entries | `unreadable` |
| any `.json` entry that is not a regular file (checked before it is opened), cannot be read, is over 1 MiB, is no such object, or names another tree | `unreadable` |
| otherwise the newest `at`; `failed` wins a tie | `passed` or `failed` |

One bad file makes the whole tree `unreadable`, because it could be the newest. A tree Git cannot name is `unreadable`
too. When several packs declare a directory, their files are judged together.

**When it runs.** After `land_with` returns, so outside the merge slot, for a delivered and for a refused land. On a
delivered land the "main moved" notice goes out first. The time counts in the existing tail step `build-result`: a new step
name would fail the closed list of the draft plan `261226-1159-land-slot-hold-live-measure`. The land crate learns nothing
about verification; it only reports its tip.

**Where it shows.** Attribute `fgos.land.verification` on `fgos.land.attempt`; key `verification` in the JSON answer; a
line `verification: <state>` in the text answer and in the detail of a refusal, where `steps reached` stands today.

**Alternatives rejected.**

- Asking the pack binary: the land starts no pack process (D3).
- Reading the state inside the land crate: it would put a domain's record format in the trunk transaction.
- Matching on the evidence's `head` commit: a rebuilt commit with the same tree is the same verified content (D2).
- A new Git function for the tree: `read_objects` already answers it.

### Risk map

| Part | Risk | Proof |
|---|---|---|
| A record that says `passed` for content that was not verified | medium | the tie, bad-file and moved-branch cases, one with the branch moving between two attempts |
| The read changes how a land ends | medium | the function returns a word, never a refusal; four real lands end delivered |
| A malformed key in a pack refuses every land | low | same rule as the two existing keys; the manifest ships with its reader; a test parses the shipped file |
| The `LandRun` field | low | built in one file; other callers read `result` |

impact-analysis: full by `fgos dispatch decide`, but callers were taken from a text search, not from the tool:
`run_land` has three callers (the verb, the fast lane, the discovery land); the last two land paths only, so they get no
field.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Read a tree's verification state for the land answer | `host-surface` | at: apps/fgos/src/wiring/land/verification.rs; uses: packages/durable-file/rust/src/lib.rs, packages/host-runtime/rust/src/civil_time.rs, packages/git/rust/src/lib.rs |
| Attribute `fgos.land.verification` of the attempt record | `land` | extends the kind the land crate declares |
| Report the branch tip an attempt read | `land` | extends `LandRun`; at: packages/land/rust/src/land.rs |
| Manifest key `verificationRecords` | `host-runtime/domain-pack.v1` | extends the existing contract and its one reader |
| The coding pack's declared directory | `coding-pack` | a value in the existing `pack.yaml` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The land records the state the pack's records hold](phase-01-land-records-verification.md) | - | apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/land/verification.rs, apps/fgos/src/pack_exec.rs, apps/fgos/tests/pack_release.rs, packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, packages/land/rust/observe-kinds.json, packages/host-runtime/contracts/domain-pack.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/rust/src/packs.rs, packages/host-runtime/rust/tests/packs.rs, domains/coding/pack.yaml, domains/coding/rust/tests/verify.rs, docs/platform/land/spec.md, docs/platform/host-invocation-routing/spec.md, changelog.d/261226-1243-land-records-branch-verification.md, plans/261226-1243-land-records-branch-verification/** | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land land-records-branch-verification/plan | lead |

At close the lead names criterion 7 as the one follow-up in its closing report, owner secretary, due 14 days after the
release that carries this is activated, and asks the secretary to open its row. The row carries this recipe, run on each
machine that lands, since records stay on their machine; a machine that was not read is named in the report:

```bash
fgos metrics query --kind fgos.land.attempt --where 'fgos.land.outcome^=landed' --since <activation> --by fgos.land.verification --json
fgos metrics query --kind fgos.land.attempt --where 'fgos.land.outcome^=landed' --where 'subject.id^=discussion/' --since <activation> --by fgos.land.verification --json
```

Subtract the second from the first. The share is `passed` over the four states; `--paths` lands carry none of them.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Criterion 1 narrowed: a land refused before it reads the branch tip (disk floor, lost claim, failed fetch, unknown branch) has no tree to look up, so its record carries no state. Nothing reached main, and criterion 7 counts landed branches only | pending |

### Split
One phase and one land: the key, its reader and the record are one contract and no part is useful alone. Nothing stored
earlier changes shape, so a `git revert` is a real way back.

## Owner questions

- The approval question of this plan, which carries the Beyond-the-rule item.

## Reality check

Reader: two fresh agents that did not write the plan, 2026-12-26: a reality check and a red team, both by reading code and records.
Worst case: the number understates verification. A branch verified on one machine and landed from another, or verified before it merged main again, is `none`; the share may stay under half (6 of 30 today) and the question about refusing is then never asked. No land is blocked by a record; a malformed pack key would refuse every land, as the two existing keys do.
Not checked: nothing was built or run; fg-server's records and evidence; Windows and macOS; whether `fgos coding verify` with a base equal to the tip passes with almost nothing selected.

| finding | disposition |
|---|---|
| The measurement named the wrong machine and counted lands made elsewhere | accepted: measured again, 30 lands on fg-server2; the comparison is dropped |
| A refused land's caller never saw the state, a silent narrowing of criterion 4 | accepted: the refusal text carries it, with a test |
| Criterion 7 had no recipe, and records stay per machine | accepted: queries and share definition under Host steps; both filters were run |
| A tree directory that cannot be listed could become `none` | accepted: only a missing or cleanly empty directory is `none`; unit case |
| The read after delivery had no bound on file kind or count and came before the "main moved" notice | accepted: regular files only, 64 entries, after the notice |
| The read's time should be a new tail step | rejected: a new name breaks the closed list in `measure-land-slot.py` of a draft plan; it counts in `build-result` |
| A stalled filesystem could still hang the read | rejected: the main checkout itself lives there, so the land's own steps would hang first |
| Only the directory, not the record layout, was tied to the writer | accepted: the writer's test asserts the declared layout of a real file |
| No test protected which tip is read | accepted: a case where the branch moves between attempts |
| The new Git read duplicated `read_objects` | accepted: dropped, with both Git files |
| The module's authority row was wrong once its uses are named | accepted: `host-surface` with `uses:`; the placement check passes |
| Two texts that list what a pack declares were missing | accepted: `pack_exec.rs` and the host invocation routing spec |
| "The lead checks that they ran" could not be done | accepted: the phase names a host proof |
| The record carries no target branch, so a land onto another branch counts too | accepted: said in the spec; no such field is added |

## Risks and rollback

- `failed` can come from red already on main, and `none` from a verify on another machine or a branch with only docs. The
  number shows how often a passing record exists, not how often code is bad. The spec says so.
- Plan `261225-1142-land-check-judges-content-and-branch-changes` (running) and two drafts touch `land.rs` or the land
  spec in other places. A conflict is met when main is merged before the land.
- Rollback: `git revert` of the landing commit. Attempt records already written keep one extra attribute, which queries
  that do not name it ignore.
