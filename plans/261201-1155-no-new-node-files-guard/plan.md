---
contract: plan-v1
title: "A new Node .mjs file under src/ or scripts/ turns npm test red unless it is added to a plain list with its reason"
description: "Backlog p-2a3mlt6ufk as narrowed by the owner on 2026-11-30: a plain text list of today's src/**/*.mjs and scripts/**/*.mjs files, and one check in the architecture test that fails when a real .mjs file is not on the list (new code is Rust) or a listed file no longer exists (the list only shrinks)."
status: running
priority: P1
blockedBy: []
base: ae41c98dc0ef0a5d76fb6c898ea3bd368aa9df3d
source:
  - p-2a3mlt6ufk
  - plans/standing-orders.md
created: 2026-12-01
footprint:
  - plans/261201-1155-no-new-node-files-guard/**
  - test/node-files-baseline.txt
  - test/architecture.test.mjs
lead: head:lead-forgent-261201-1155-no-new-be848
host: fg-server2-jdp2bv
---

# A new Node .mjs file under src/ or scripts/ turns npm test red unless it is added to a plain list with its reason

Answers backlog row `p-2a3mlt6ufk` (owner approved 2026-11-23, narrowed by the owner via the secretary on
2026-11-30: only new `.mjs` files are stopped, not growth of existing ones; no digests, no pre-commit hook). The
operator session relayed the owner's order to plan it after the Step 1b plans. The rule's wording (`p-ob4tkazsbg`) and
the twins' retire dates (`p-po4nkcyzfq`) are separate rows and wait.

No `host`: no machine is named.

## Outcome

`test/node-files-baseline.txt` lists every tracked `src/**/*.mjs` and `scripts/**/*.mjs` file of main (348 on
2026-12-01), one repo-relative path per line, sorted, with no digests. A check in `test/architecture.test.mjs`, which
already guards structure and runs in `npm test`, reads the real tracked `.mjs` files of those two trees and:

- fails when a real file is not on the list, with a message that new code is Rust, or that the reason must be
  written as a `# reason:` comment on the line that adds the file;
- fails when a listed file no longer exists, so a deleted file leaves the list in the same change and the list only
  shrinks.

## Acceptance criteria

1. [core] `test/node-files-baseline.txt` exists and equals the tracked `src/**/*.mjs` and `scripts/**/*.mjs` files
   of the plan's merge base (`git ls-files`), sorted (read the file; the new check passes on it).
2. [core] The new check fails, naming the file, when a tracked `.mjs` under `src/` or `scripts/` is missing from the
   list, and when a listed path does not exist; it passes otherwise. Proved by a test in `test/architecture.test.mjs`
   that runs the check's pure function on a small in-memory list and file set (`node --test test/architecture.test.mjs`).
3. [core] The check reads tracked files (`git ls-files`), so an untracked scratch file never fails it (same test).
4. [core] `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
   <integration worktree>`).

## Non-goals

- Stopping growth of existing `.mjs` files, digests of them, or a pre-commit hook (dropped by the owner 2026-11-30).
- `bin/`, `test/`, `core/`, `domains/` and `packages/` `.mjs` files (the row names `src/` and `scripts/` only).
- The rule's wording in doctrine (`p-ob4tkazsbg`) and twin retire dates (`p-po4nkcyzfq`).
- A changelog fragment: this is a rule about the fgOS repo's own files, not something a user of fgOS sees.

## Authority map

`fgos authority locate` returned only door rows about the Node execution seam and retired Node code, none owning
"refuse a new Node file". The structure guard already lives in `test/architecture.test.mjs` (checks (a)-(f) over
`packages/component-authority/model/`); this adds one more check there.

| New thing | Model row | Note |
|---|---|---|
| Check "no new Node file in src/ or scripts/" | component-authority | survivor: `test/architecture.test.mjs` (the structure guard in `npm test`); retired: none. Not written into the model, whose layerings plan `261127-1247` is reshaping it |
| `test/node-files-baseline.txt` | component-authority | a plain list beside the test that reads it, like `test/suite-baseline.json` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The list and the check](phase-01-list-and-check.md) | - | test/node-files-baseline.txt, test/architecture.test.mjs | 1 | ready |
| 2 | [Integrate and gate](phase-02-integrate-and-gate.md) | 1 | plans/261201-1155-no-new-node-files-guard/reports/** | 2 | ready |

One code phase; nothing to parallelise. Capabilities: phase 1 `code:implement`, phase 2 `code:test`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. A test in `npm test` over the repo's own files; no grant, component, decision kind or irreversible step.

### Split

One phase in one release: reverting its merge removes the list and the check together.

## Owner questions

None. The owner fixed the scope on 2026-11-30.

## Risks and rollback

- **A plan in flight adds an `.mjs` file.** Its land turns red after this lands. That is the intended guard; the
  message tells the author to write Rust or add the line with `# reason:`. If a running plan already planned a new
  `.mjs`, its lead adds the line with the reason in that plan's own change.
- **Rebuilt list drifts while this plan runs.** Phase 1 builds the list from its own merge base, and the integration
  phase rebuilds it if main gained or lost an `.mjs` since, so the list matches the tree it lands on.
- **Rollback.** Revert the merge commit.
