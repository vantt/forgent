---
contract: plan-v1
title: "Convention second wave: the repo-root allowlist moves into the convention rules"
description: "Move the repository-root file allowlist out of .githooks/pre-commit into convention.rules.v1.json as placement rules, and have the hook ask the convention host (one classify call) about each newly staged root file. Re-measured 2026-12-14 against main 74d843425c: the other families of the 2026-10-21 draft are already covered or have no real problem."
status: done
priority: P3
created: 2026-10-21
revised: 2026-12-14
blockedBy: []
source:
  - p-juhjtvai27
  - plans/261021-1656-convention-second-wave/plan.md (draft of 2026-10-21, b2763b5e48)
  - archive/plans/261006-1415-fgos-convention-component/plan.md
footprint:
  - packages/convention/contracts/convention.rules.v1.json
  - packages/convention/contracts/convention.golden.v1.json
  - packages/convention/rust/tests/golden.rs
  - .githooks/pre-commit
  - test/e2e/root-file-guard-hook.test.mjs
  - core/instructions/scratch-artifacts.md
  - AGENTS.md
  - .fgos/instructions/effective/rules.json
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/convention/spec.md
  - docs/platform/git/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - changelog.d/261214-1130-root-allowlist-in-convention.md
  - plans/261021-1656-convention-second-wave/**
---

# Convention second wave

## Why this plan was rewritten (2026-12-14)

The 2026-10-21 draft waited on the documentation cutover (`plans/260925-documentation-authority-unification`, now
`done`) and listed eight artifact families. Re-measured on main `a2368a35e` and re-validated on `74d843425c` (no commit
between the two touches `.githooks/pre-commit`, `packages/convention`, `scripts/doc-health.mjs`, the root-guard test,
the scratch instruction or the convention spec):

| # | Family (draft) | What main holds now | Disposition |
|---|---|---|---|
| 1 | Repo-root allowlist + scratch | `ROOT_FILE_ALLOWLIST` is still hardcoded in `.githooks/pre-commit` (line 39, checked by `rootFileRefusal`, line 45). The tracked root files (`git ls-files` at root) equal the 15 listed names exactly | **Kept: this plan** |
| 2 | Skill render targets | A hand edit of `.agents/skills/**` is already caught by the drift guard in `test/setup/skill-wrappers.test.mjs` (the test "assembleSkills output matches the committed .agents/skills byte-for-byte"). Convention is path-only (spec section 3: `generated` is a classification flag), so it cannot tell a hand edit from a render | Dropped: an owning proof exists (principle 8) |
| 3 | Skill layout | `assembleSkills` already throws on duplicate names and skips a directory with no `SKILL.md`. Measured subdirectories: `references` (10), `scripts` (2), `_shared`; no stray layout found | Dropped: no real drift (RUL104). Listed under ideas |
| 4 | Contracts naming | 618 tracked files under `contracts/`, most of them fixtures, vectors and corpus in subdirectories. At the top level, 6 of 135 are unversioned. A `{name}.v{N}.json` template needs a token the name-template shape does not have (`{id}`, `{slug}`, `{type}`, `{YYMMDD-HHMM}` only) | Dropped: needs a new mechanism for a small drift. Listed under ideas |
| 5 | Decision records | Placement is enforced at `block` by `doc-decision-1..3`. File names mix `ADR-0NN-*` (19), `h-<hash>` (2) and free names (6). `fgos identity mint decision-file` still scans the retired `docs/decisions/` (`packages/identity/rust/src/mint.rs:288`) | Dropped here. The naming question depends on fixing the mint scan, which is outside this plan's frame, so it goes to its own backlog row. The draft's owner question OQ-1 is withdrawn |
| 6 | Domain `AGENTS.md` | 3 domains; `src/convention/domain-dirs.mjs` is the one domain catalog | Dropped: no drift (RUL104). Listed under ideas |
| 7 | Plan phases/reports | Phase files are read and checked by `scripts/plan-contract-check.mjs` | Dropped: already owned |
| 8 | Knowledge | `doc-knowledge-1` (`docs/knowledge/**/<file>`, block) | Dropped: already covered |

The re-measure also found that the hook's documentation gate sends only `docs/**` and `plans/{reports,journals}/*.md`
to the convention host (`DOCUMENTATION_SCOPE`, `.githooks/pre-commit` line 544), so no placement rule outside those
paths runs at commit time. The 2026-12-14 validation (section "Validation and red team" below) decided not to widen
that gate in this plan: the root guard asks the host about root paths itself. Widening is listed under ideas.

## Outcome

`convention.rules.v1.json` is the only list of which files may sit at the repository root: one `root-file` singleton
row per admitted name, and one forbidden catch-all (`unplaced-root`, glob `<file>`) that refuses every other root
file with `forbidden-placement`. The pre-commit hook holds no naming or placement list of its own. For the newly
staged root paths of a commit (added, copied, renamed) it asks the convention host in one `convention classify` call
and admits a path only when the answer is kind `root-file`; any other answer, a host that predates the root rules, a
host error or no host at all refuses the commit (fail closed). Every other behaviour of the root guard stays: it runs
only in the fgOS source repository, it covers linked worktrees, `MERGE_HEAD` skips it, and a commit that adds a root
file may not also change the root rules (the rule change lands on main first).

## Acceptance criteria

1. [core] The root rules exist and are proved: `cargo test -p fgos-convention --test golden` passes golden cases for
   an allowed root file (`install.sh`, kind `root-file`), a new unlisted root file (`notes.txt`, `forbidden-placement`,
   block posture, kind `unplaced-root`) and nested paths (`src/x.mjs` not judged; `docs/platform/README.md` keeps its
   own kind), and `check --all` never scans the repository root.
2. [core] `.githooks/pre-commit` contains no `ROOT_FILE_ALLOWLIST` and no file-name list:
   `grep -c "ROOT_FILE_ALLOWLIST" .githooks/pre-commit` prints `0`.
3. [core] The hook refuses an unlisted new root file through the convention answer, accepts an allowed one, still
   refuses a root-rule change and a root addition in the same commit, refuses a new root file when no host binary
   resolves or the host predates the root rules, and still skips during a merge:
   `node --test test/e2e/root-file-guard-hook.test.mjs` passes.
4. [core] The whole repository conforms: `node --test test/scripts/convention-conformance.test.mjs` passes, i.e.
   `fgos convention check --all` gives no block violation on the current tree.
5. [core] Instruction and spec say one thing: `core/instructions/scratch-artifacts.md` names
   `convention.rules.v1.json` as the root list's owner, the rendered `AGENTS.md` matches it (regenerated by
   `npm run build:skills`, never hand-edited), and `docs/platform/convention/spec.md` lists the root kinds and records
   the move in its section 13 "Decision history".
6. [core] The closing gate shows no new red against the branch point: `fgos release check --worktree <path>`.
7. [debt-ok] A `changelog.d/` fragment names the move (a user of the fgOS repo sees a different refusal message).

## Non-goals

- Families 2-8 of the 2026-10-21 draft (see the table above).
- Widening the documentation gate to every staged path (listed under ideas).
- Body or content checks (doc-health's), id allocation, and the project overlay (spec section 3.3, Q13 open).
  Repositories outside the fgOS source tree get no root rule enforced: the hook's fgOS-repo gate stays, and the root
  rules carry an empty `scope`, so `fgos convention check --all` never scans any repository's root.
- No new rule shape, token, field, flag or checker (RUL104, L10). The refusal text lives in the hook, not in a new
  rule `message` field.
- No doctor row: this is a rule about the fgOS repository's own files (install/setup/doctor gate).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Root-file placement rules (kind `root-file`, one allowed singleton per root file, plus kind `unplaced-root`, a forbidden single-segment catch-all) in the convention rules contract | `convention` | Extends the existing contract with the existing `placement-glob` shape, `cardinality` and `forbidden`; survivor: `convention`; retired: `.githooks/pre-commit` `ROOT_FILE_ALLOWLIST` |
| The root guard asks the convention host about newly staged root paths | `convention` | Reuses the existing `convention classify` operation through the existing host door `invokeHost` (`src/native/host-bin.mjs`); survivor: `convention`; retired: the hook's own name check in `rootFileRefusal` and its JavaScript-source diff of the allowlist block |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Root allowlist into convention](phase-01-root-allowlist-into-convention.md) | - | packages/convention/contracts/convention.rules.v1.json, packages/convention/contracts/convention.golden.v1.json, packages/convention/rust/tests/golden.rs, .githooks/pre-commit, test/e2e/root-file-guard-hook.test.mjs, core/instructions/scratch-artifacts.md, AGENTS.md, .fgos/instructions/effective/rules.json, packages/git/contracts/mutation-census.v1.json, docs/platform/convention/spec.md, docs/platform/git/spec.md, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, changelog.d/261214-1130-root-allowlist-in-convention.md | 1 | draft |

One phase. The rules and the hook must change in the same commit: a hook without its list and with no root rules
yet would admit any root file (L10: move the consumer and delete the old path in the same change). The work fits one
short lead.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase in one big step: the two halves (rules and hook) cannot land apart without opening a hole, and the
reverse path is one `git revert` of a commit that touches no state outside the worktree.

## Ideas (not done; owner chooses, RUL104)

- **Ask the convention host about every staged path at commit time.** Today only `docs/**` and
  `plans/{reports,journals}/*.md` reach a placement rule in the hook (`DOCUMENTATION_SCOPE`). Benefit: a misplaced
  `fixtures/**` or `plans/backlog/**` file would be caught at commit, not only by `npm test`. Cost found on
  2026-12-14: every commit would read the documentation index source, and warn-posture naming rows (`plan`,
  `backlog-item`, fixtures) would print warnings on unrelated commits. Evidence of a real miss: none measured.
- **Skill layout rule** (`core/skills/<skill>/SKILL.md` singleton, `references/**`, `scripts/**`, `_shared/<file>`, and
  the same under `domains/<domain>/skills/`). Benefit: a stray file in a skill directory would be refused at commit.
  Evidence today: none; `assembleSkills` already covers the failure that matters (a missing or duplicate `SKILL.md`).
- **Versioned contract names** (`<name>.v<N>.json`). Needs a new template token. Evidence: 6 unversioned top-level
  contract files out of 135 (`command-manifest.json`, `command-route-annotations.json`, `command-routes.json`,
  `observe-names.json`, `domain-entry-steps.json`, `frame.v1.txt`); renaming them moves their loaders.
- **Domain `AGENTS.md` singleton.** Evidence: none; 3 domains, one catalog.

## Owner questions

None. The draft's OQ-1 (decision-record scheme) is withdrawn: it depends on the decision-file mint, which goes to its
own backlog row. OQ-2 is decided in the phase file: the separate-landing rule stays, keyed on the root rules. OQ-3 is
moot with family 4 dropped.

## Risks and rollback

| Risk | Proof point | Mitigation |
|---|---|---|
| The forbidden catch-all `<file>` matches more than root files, or wins over a more specific rule | Golden cases for nested paths; `convention check --all` clean in criterion 4 | `<x>` is a single-segment wildcard and the more specific glob wins (`glob_specificity`, `packages/convention/rust/src/rules.rs:250`); a literal root name (specificity 3) outranks `<file>` (2), so the 15 singletons never tie with the catch-all |
| `check --all` scans the filesystem, not git: a linked worktree has a `.git` file at its root and a checkout can hold ignored local files (`.env`), which a scoped catch-all would report as block violations | Extended `check_all` case in `golden.rs` with a root `.git` file and a root `notes.txt` | Every root rule has `scope: []`, so `check --all` never enumerates the root (`check_all`, `packages/convention/rust/src/operations.rs:294`). Root files are judged only as explicit paths: the hook's staged root paths |
| The rules are embedded in the host binary (`include_str!`, `rules.rs:5`), so the hook judges with the activated release's rules, not the committed file. After this lands and before a release carrying the root rules is activated, `convention check` on a new root file answers no violation | e2e case with a host that answers `unknown-kind` | The hook asks `convention classify` and admits only kind `root-file`; an old host answers `unknown-kind` for every root file, so a new root file is refused until the new release is activated. Fail closed, never weaker than today |
| No host binary (a workspace that is not activated): today's root guard works without the host | e2e case without a host | A newly staged root file with no host to judge it is refused by name, pointing at `fgos doctor` and at `FGOS_HOST_BIN` for a built host. Commits that add no root file never call the host |
| Rule change and root addition in one commit go unseen | e2e case kept | The hook compares the root rules (placement rules whose glob has no `/`) of the staged rules file with HEAD's |
| The packaged rules are the same in every project, so an explicit `fgos convention check -- tsconfig.json` in another project now answers `forbidden-placement` | Spec section 3.3 | Same class as the existing `docs/**` catch-all: nothing outside the fgOS source tree calls `check` on root paths (no doctor row, the hook's fgOS-repo gate, `scope: []` keeps `--all` off the root). The project overlay (Q13) is where a project would change it |

Rollback: `git revert` of the one landed commit restores the hook's own list; no state outside the repository is touched.

## Validation and red team

Session of 2026-12-14, answered from code evidence on `74d843425c` (owner instruction: no interview). Full findings
and how each was fixed: [reports/validate-redteam-261214.md](reports/validate-redteam-261214.md).

## Outstanding questions

None
