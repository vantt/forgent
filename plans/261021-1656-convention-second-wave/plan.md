---
contract: plan-v1
title: "Convention second wave: the repo-root allowlist moves into the convention rules"
description: "Move the repository-root file allowlist out of .githooks/pre-commit into convention.rules.v1.json as placement rules, and have the hook ask the convention host about every staged path, not only docs/. Re-measured 2026-12-14 against main a2368a35e: the other families of the 2026-10-21 draft are already covered or have no real problem."
status: draft
priority: P3
created: 2026-10-21
revised: 2026-12-14
blockedBy: []
source:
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
  - docs/platform/convention/spec.md
  - changelog.d/261214-root-allowlist-in-convention.md
  - plans/261021-1656-convention-second-wave/**
---

# Convention second wave

## Why this plan was rewritten (2026-12-14)

The 2026-10-21 draft waited on the documentation cutover (`plans/260925-documentation-authority-unification`, now
`done`) and listed eight artifact families. Re-measured on main `a2368a35e`:

| # | Family (draft) | What main holds now | Disposition |
|---|---|---|---|
| 1 | Repo-root allowlist + scratch | `ROOT_FILE_ALLOWLIST` is still hardcoded in `.githooks/pre-commit` (line 39), apart from convention. The tracked root files equal the 15 listed names exactly | **Kept: this plan** |
| 2 | Skill render targets | A hand edit of `.agents/skills/**` is already caught by the drift guard in `test/setup/skill-wrappers.test.mjs` (the test "assembleSkills output matches the committed .agents/skills byte-for-byte"). Convention is path-only (spec section 3: `generated` is a classification flag), so it cannot tell a hand edit from a render | Dropped: an owning proof exists (principle 8) |
| 3 | Skill layout | `assembleSkills` already throws on duplicate names and skips a directory with no `SKILL.md`. Measured subdirectories: `references` (10), `scripts` (2), `_shared`; no stray layout found | Dropped: no real drift (RUL104). Listed under ideas |
| 4 | Contracts naming | 618 tracked files under `contracts/`, most of them fixtures, vectors and corpus in subdirectories. At the top level, 6 of 135 are unversioned. A `{name}.v{N}.json` template needs a token the name-template shape does not have (`{id}`, `{slug}`, `{type}`, `{YYMMDD-HHMM}` only) | Dropped: needs a new mechanism for a small drift. Listed under ideas |
| 5 | Decision records | Placement is enforced at `block` by `doc-decision-1..3`. File names mix `ADR-0NN-*` (19), `h-<hash>` (2) and free names (6). `fgos identity mint decision-file` still scans the retired `docs/decisions/` (`packages/identity/rust/src/mint.rs:288`) | Dropped here. The naming question depends on fixing the mint scan, which is outside this plan's frame, so it goes to its own backlog row. The draft's owner question OQ-1 is withdrawn |
| 6 | Domain `AGENTS.md` | 3 domains; `src/convention/domain-dirs.mjs` is the one domain catalog | Dropped: no drift (RUL104). Listed under ideas |
| 7 | Plan phases/reports | Phase files are read and checked by `scripts/plan-contract-check.mjs` | Dropped: already owned |
| 8 | Knowledge | `doc-knowledge-1` (`docs/knowledge/**/<file>`, block) | Dropped: already covered |

The re-measure also found a new gap. The hook's documentation gate sends only `docs/**` and
`plans/{reports,journals}/*.md` to the convention host (`DOCUMENTATION_SCOPE`, `.githooks/pre-commit`). No placement
rule outside those paths ever runs at commit time; only `npm test` catches it (`scripts/convention-conformance.mjs`).
`fgos convention check` answers no violation for a path that no rule covers (probed on `src/…`, `core/skills/…`,
`install.sh`). So asking about every staged path is safe, and it is the one change that lets the root rules replace
the hook's own list.

## Outcome

`convention.rules.v1.json` is the only list of which files may sit at the repository root. The pre-commit hook holds
no naming or placement list of its own. It asks the convention host about every staged path in one call, and a new
root file outside the rules is refused by that answer. Every other behaviour of the root guard stays: it runs only in
the fgOS source repository, it covers linked worktrees, `MERGE_HEAD` skips it, and a root addition still needs the
rule change landed on main in an earlier commit.

## Acceptance criteria

1. [core] The root rules exist and are proved: `cargo test -p fgos-convention --test golden` passes golden cases for
   an allowed root file (`install.sh`), a new unlisted root file (`notes.txt`, refused with `forbidden-placement`, block
   posture) and a nested path (`src/x.mjs`, not judged by the root rules).
2. [core] `.githooks/pre-commit` contains no `ROOT_FILE_ALLOWLIST` and no file-name list:
   `grep -c "ROOT_FILE_ALLOWLIST" .githooks/pre-commit` prints `0`.
3. [core] The hook refuses an unlisted new root file through the convention answer, accepts an allowed one, still
   refuses a rule change and a root addition in the same commit, refuses a new root file when no host binary
   resolves, and still skips during a merge:
   `node --test test/e2e/root-file-guard-hook.test.mjs` passes.
4. [core] The whole repository conforms: `node --test test/scripts/convention-conformance.test.mjs` passes, i.e.
   `fgos convention check --all` gives no block violation for the root rules on the current tree.
5. [core] Instruction and spec say one thing: `core/instructions/scratch-artifacts.md` names
   `convention.rules.v1.json` as the root list's owner, the rendered `AGENTS.md` matches it, and
   `docs/platform/convention/spec.md` lists the root kind and records the move in its "Lịch sử quyết định".
6. [core] The closing gate shows no new red against the branch point: `fgos release check --worktree <path>`.
7. [debt-ok] A `changelog.d/` fragment names the move (a user of the fgOS repo sees a different refusal message).

## Non-goals

- Families 2-8 of the 2026-10-21 draft (see the table above).
- Body or content checks (doc-health's), id allocation, and the project overlay (spec section 3.3, Q13 open).
  Repositories outside the fgOS source tree get no root rule enforced: the hook's fgOS-repo gate stays.
- No new rule shape, token, flag or checker (RUL104, L10).
- No doctor row: this is a rule about the fgOS repository's own files (install/setup/doctor gate).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Root-file placement rules (an allowed singleton per root file, plus a forbidden single-segment catch-all) in the convention rules contract | `convention` | Extends the existing contract with the existing `placement-glob` shape, `cardinality` and `forbidden`; survivor: `convention`; retired: `.githooks/pre-commit` `ROOT_FILE_ALLOWLIST` |
| The hook asks the convention host about every staged path, not only `docs/**` | `convention` | Reuses the one host call the documentation gate already makes (`hostPlacement` in `scripts/doc-health.mjs`); body rules keep the documentation scope; survivor: `convention`; retired: the hook's own `rootFileRefusal` name check |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Root allowlist into convention](phase-01-root-allowlist-into-convention.md) | - | packages/convention/contracts/convention.rules.v1.json, packages/convention/contracts/convention.golden.v1.json, packages/convention/rust/tests/golden.rs, .githooks/pre-commit, test/e2e/root-file-guard-hook.test.mjs, core/instructions/scratch-artifacts.md, AGENTS.md, docs/platform/convention/spec.md, changelog.d/261214-root-allowlist-in-convention.md | 1 | draft |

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
| The forbidden catch-all `<file>` matches more than root files, or wins over a more specific rule | Golden case for a nested path; `convention check --all` clean in criterion 4 | `<x>` is a single-segment wildcard and the more specific glob wins (`glob_specificity`, `packages/convention/rust/src/rules.rs`); the golden test proves both |
| Asking about every staged path slows commits or refuses a path no rule covers | e2e test with a non-doc staged path; the probe of 2026-12-14 answered no violation for an uncovered path | One host call for all paths, as today; no new call |
| No host binary (a workspace that is not activated): today's root guard works without the host | e2e case without a host | The root check fails closed: a newly staged root file with no host to judge it is refused by name (pointing at `fgos doctor` and `npm run fgos:dev`), so the guard is never weaker than today. Other paths keep the documentation gate's skip-with-warning |
| Rule change and root addition in one commit go unseen | e2e case kept | The hook compares the root rules of the staged rules file with HEAD's |

Rollback: `git revert` of the one landed commit restores the hook's own list; no state outside the repository is touched.

## Outstanding questions

None
