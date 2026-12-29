# Where the way of checking is fixed today

Date: 2026-12-26. Read-only scan for backlog row `p-6ql7xbzfcl`, on the owner's direction: one central check command stays;
how a change is checked belongs to the coding pack, ships with the best defaults, and a project may customize it.
Method: `git grep` over the coding pack, core crates outside their test modules, shipped rules, skills and workflows, and CI;
the lines below were then read. Nothing was run in another project.

## Already data

- `verify.checks` and `verify.tests` per project; `coding/deliver` names only `fgos coding verify` (RUL-WF-35).
- Core crates embed no cargo or npm check of a project. A unit's own check comes from `capabilities.<name>.unitVerify` / `verify`.

## Fixed in the pack's code

| Place | What |
|---|---|
| `domains/coding/rust/src/test/cargo.rs`, `default_checks` | the default Rust checks and clippy flags; a declared list replaces all of them |
| `domains/coding/rust/src/test/toolchain.rs` | only Rust and Node have an adapter; Node has no default checks |
| `domains/coding/rust/src/test/select.rs`, `run.rs` | defer over 20 CPU s; heavy from 100 Node files or 6 crates; rerun at most 10; 3 build slots. The pack reads only `verify.checks`, `verify.tests` and `startContext.languages` in these modules, plus `verify.compileCache` |
| `domains/coding/rust/src/plan/rules.rs` | seven `*_REQUIRED_FROM` dates of this repository; 8 steps per phase |

## Data, but of this repository and not overridable

- `packages/supervision/contracts/plan-vocabulary.v1.json`, `fastLane`: `maxFiles` 6 and `guarded` paths such as
  `packages/component-authority/model/**`, compiled into the pack.

## Texts in the release payload

- `domains/coding/instructions/coding-rust-compile-loop.md` (scope `domain`) names `npm run fgos:dev`, a script of this repository.
- `domains/coding/AGENTS.md` and `skills/fgos-coding-implement/references/verify-and-commit.md` list this repository's checks.
- `core/skills` (secretary, supervisor, run, `_shared`) name `scripts/*.mjs` and `npm test` of this repository.
- `core/instructions` that name them carry `scope: repo`. The files are in the release; whether another project loads them was not checked.

## More than one list of checks

`verify.checks`, `release.checks`, `capabilities.code:implement.verify` / `unitVerify`, and `.github/workflows/ci.yml` each
state checks (format is in three, clippy only in CI and the default Rust checks). The doctrine also has two commands before a
land: `fgos coding verify`, then `fgos release check --worktree`.

## Rules

No rule found states the direction in general; RUL-WF-35 states it for the workflow gate only. D-ADR0099 places the default
ladder in the Rust adapter.

## Not checked

Marketing and other domains; how other projects on this machine configure checks; which core rules they load.
