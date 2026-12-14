# Validate and red team — convention second wave (2026-12-14)

Procedure: ak-plan `validate-workflow.md` (Light tier: 1 phase, Fact Checker) and `red-team-workflow.md` (Light: two
lenses, Security Adversary and Assumption Destroyer), applied by the implementing agent against main `74d843425c`.
The owner asked that validation questions be answered from code evidence, not asked. Every accepted finding is fixed
in `plan.md` and `phase-01-root-allowlist-into-convention.md`.

## Fact check (claims sampled from the 2026-12-14 draft)

| Claim | Result | Evidence |
|---|---|---|
| `ROOT_FILE_ALLOWLIST` hardcoded, line 39; `rootFileRefusal` | Verified | `.githooks/pre-commit:39`, `:45` |
| 15 tracked root files equal the list | Verified | `git ls-files` at root on `74d843425c`: the same 15 names |
| `DOCUMENTATION_SCOPE` / `checkDocuments` / `hostPlacement` | Verified (lines 544, 647; `scripts/doc-health.mjs:404`) | — |
| Nothing relevant changed between `a2368a35e` and `74d843425c` | Verified | `git log a2368a35e..74d843425c` on the footprint is empty |
| Rule rows carry a message the hook can print ("Its message points scratch files to...") | **Failed** | `Rule` has no message field (`packages/convention/rust/src/rules.rs:77-107`); `check_path` emits a fixed "path is forbidden by placement rule '<id>'" (`operations.rs:505-512`) |
| Spec section "Lịch sử quyết định" | **Failed** | the spec's section is `## 13. Decision history` |
| Changelog fragment `changelog.d/261214-root-allowlist-in-convention.md` | **Failed** | `changelog.d/README.md` requires `<yymmdd-hhmm>-<slug>.md` |
| `glob_specificity` resolves the catch-all | Verified | `rules.rs:250`; literal 3 > placeholder 2 |

Tier Light; claims checked 8; verified 5; failed 3; unverified 0. All three failures are fixed (refusal text in the
hook; section 13; fragment `261214-1130-root-allowlist-in-convention.md`).

## Validation questions, answered from evidence

1. **[Architecture] How should the hook ask about root files: widen the documentation gate to every staged path
   (draft), or have the root guard ask the host itself?** Answer: the root guard asks, with `convention classify`.
   Why: the documentation gate does not skip during a merge (the root guard must), it reads the documentation index on
   every call (`indexDocumentSource`, `.githooks/pre-commit:573`), and sending every path would print warn-posture
   naming warnings for `plans/` and `fixtures/` on unrelated commits. Widening moves to Ideas.
2. **[Assumption] Is `check` enough to judge a root file?** No: see red-team finding 1. `classify` answers a kind, so
   the hook can admit only `root-file` and treat `unknown-kind` (old host) as a refusal.
3. **[Scope] Should root rules be scanned by `check --all`?** No: see red-team finding 2; `scope: []`.
4. **[Risk] Keep the separate-landing rule (draft OQ-2)?** Yes. A developer whose `FGOS_HOST_BIN` points at a host
   built from the working tree (as `npm test` does, `scripts/run-tests.mjs:297`) could otherwise add a rule and the
   file in one commit. It now compares root rules (placement rules whose glob has no `/`) between HEAD and the index.
5. **[Scope] Do other documents describe the guard as the hook's own allowlist?** Yes:
   `docs/platform/git/spec.md:371` and
   `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md:219`; both are added to the footprint.
6. **[Assumption] Is `AGENTS.md` only touched by land?** `test/setup/instruction-projections.test.mjs:378` and `:407`
   fail when the tracked or staged managed block differs from a fresh render, so the branch regenerates it with
   `npm run build:skills` (the command `land.regenerate` runs) together with `.fgos/instructions/effective/rules.json`.

## Red-team findings

| # | Finding | Lens | Severity | Disposition | Fix |
|---|---|---|---|---|---|
| 1 | The rules are embedded in the host (`include_str!`, `rules.rs:5`) and the hook asks the activated host (`resolveActiveHostBin`). After landing and before a release with the root rules is activated, `convention check` answers "no violation" for any root file: with the hook's list deleted, the guard is open on every machine until activation | Security | Critical | Accept | Hook uses `convention classify` and admits only kind `root-file`; an old host answers `unknown-kind` and the commit is refused (fail closed). e2e case with an old host |
| 2 | `check_all` walks the filesystem (`operations.rs:294-353`), not git. A scoped `<file>` catch-all would report a linked worktree's root `.git` file and any ignored local root file as block violations, failing `convention-conformance` in every worktree | Assumption | Critical | Accept | `scope: []` on every root rule; `golden.rs` `check_all` walk extended with root `.git` and `notes.txt` |
| 3 | The existing golden case uses the root path `report-261006-1415-x.md` to prove `wrong-location`; the catch-all would turn it into `forbidden-placement` and silently change what the case proves | Assumption | High | Accept | Path moved to `notes/report-261006-1415-x.md`; same behaviour, still outside every root |
| 4 | Widening the documentation gate to every staged path (draft step 4) would also judge root paths during a merge (that gate has no `MERGE_HEAD` skip), contradicting "MERGE_HEAD skips this guard only" | Assumption | High | Accept | Root guard stays a separate function with its own skip; the documentation gate is unchanged |
| 5 | The packaged rules are the same in every project: an explicit `fgos convention check -- tsconfig.json` elsewhere now answers `forbidden-placement` | Security | Medium | Accept (documented) | No caller outside the fgOS tree checks root paths (`rg` of `conventionCheck`/`convention check` callers: `scripts/doc-health.mjs`, `scripts/convention-conformance.mjs` only); `scope: []` keeps `--all` off the root; recorded in Risks and spec 3.2 |
| 6 | The "comment decoys" e2e test proves a property of parsing JavaScript hook source; with the list in JSON the mechanism is gone | Assumption | Medium | Accept | Test retired with its mechanism; separate-landing owned by the rule-change case |
| 7 | A rule `message` for the scratch pointer would need a new field (RUL104) | Security | Medium | Accept | Text lives in the hook's refusal |
| 8 | Fail closed on no host could block contributors without an activated fgOS | Assumption | Medium | Reject | Only commits that add a root file call the host; today such an addition outside the 15 names is refused anyway, and the message names `FGOS_HOST_BIN` |

Findings: 8 (7 accepted, 1 rejected); 2 Critical, 2 High, 4 Medium.

## Whole-plan consistency sweep

Searched both plan files for `every staged path`, `hostPlacement`, `Lịch sử`, `261214-root`, `message points`: the
only remaining mention of widening is under Non-goals and Ideas. Outcome, criteria 1/3/5, Authority map, Risks,
footprint and phase steps agree. No contradiction left. `node scripts/plan-contract-check.mjs --plan
plans/261021-1656-convention-second-wave` prints `ok`.
