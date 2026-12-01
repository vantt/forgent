# Phase 4 report: declare and locate see every layering

Branch `component-authority-layerings/p04`, landed as `4252798e39`.

## Rounds

1. `unit-run-1796128058140-c48ad9e5` (gemini): steps 1-5 done; ended `blocked` because two new whole-model
   checks failed on the phase-3 model, which the phase may not edit.
2. `unit-run-1796129310726-dec93d54` (gemini, then deepseek): applied the lead decisions below; worker claim
   `done`, run `execution-failure` / `verdict-inconclusive`, nothing committed. The supervisor committed the
   six paths as `88c4f5db38` (event `52d476427acf6513`).
3. Review fixes: a deepseek round failed with no claim and left nothing; `claude` round committed
   `c255cfc7f9`.

## Lead decisions

- **Ring vs stack skips `none`.** All 4 conflicting edges paired a role with ring `none`. `none` carries no
  orchestration role (CAS-D16) and acceptance 10 refuses an upward dependency only between roles, so the
  shared rule skips a pair where either side is `none`. The whole-model check is clean and blocks.
- **Whole-model `sameAs` check reports, the door blocks.** 9 rows disagree: `packaging-distribution`,
  `learning-docs-registry`, `documentation`, `document-identity`, `write-door` (`stack: T9-surface`, ring
  `none`); `domain-registry-loader`, `group-thinking`, `enduser-docs-authoring`, `enduser-docs-index`
  (`stack: T7-domain`, derived domain-scope `core`). A new rule blocks only once clean (CAS-D23), so the
  model check prints the rows; the declare door refuses a disagreeing row now (acceptance 9). Phase 6 cleans
  the 9 rows and turns the model check blocking, writing `rust/tests/model_checks.rs` (inside the plan
  footprint).

## Verify

Lead's own run on the landed tip (scratch target dir): `cargo test -p fgos-component-authority` 56 unit + 29
`model_checks`, `cargo test -p fgos --test authority` 7, `cargo fmt --all --check` clean. Reviewer re-ran the
same on `88c4f5db38`: green; `locate work-driver` and `locate host-invocation-routing` return the successor
first with all four layerings.

## Review findings and dispositions

| # | Finding | Disposition |
|---|---|---|
| 1 | `locate.rs` module doc describes the old ranking | accepted; fixed in `c255cfc7f9` |
| 2 | ring-vs-stack edge walk written three times | accepted; one walk in `c255cfc7f9` |
| 3 | door refuses any `--update` of the 9 disagreeing rows | rejected: the rule acting; phase 6 fixes their data and `model_checks` proves it |
| 4 | planned rows exempt from required layerings | accepted (CAS-D14 (1): any component); fixed in `c255cfc7f9`, no planned row in the model |
| 5 | `domain-scope` derivation hardcodes `domains/`, `core`, `domain` | rejected: the one path-derived rule is a fixed rule kind in code (CAS-D5); making it data needs a new model field (RUL104); acceptance 2 targets the declared value and tier lists |
