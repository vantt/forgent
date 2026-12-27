# Phases 14, 15 and 13: kept state and own ledgers

Date: 2026-12-27 (Asia/Saigon). Branch `store-fast-front/p13`. Not merged, pushed or landed.

## Commits

| Commit | Content |
|---|---|
| `d765b978e8` | Phase 14: work items, questions and gates kept folded; work items written on a condition |
| `b4ecaad8a9` | Phase 15: choices, authority scores, documents in ledgers of their own; mail declared mergeable |
| `06c7f5eeaa` | Fix: the hosts read the split switch; the new key named among config differences |
| `2612dbdec0` | Phase 13: supervision queue, keeper history and release checks kept folded in their own ledgers |

## Decisions taken while building

- **The write switch is a config key, `store.splitLedgers` (default false).** Nothing tells which releases other machines run, so "write old until all have the new release" cannot be automatic. Old and new ledger are read as one either way.
- Documentation keeps the events it folds (a row per event), not a folded view: its fold needs work items looked up from outside.
- Keeper records carry `stepNo` and `returns` only in the new ledger, because `keeper::Decision` refuses unknown fields on older releases. The "latest" order by step number assumes no old release writes after the switch.

## Not done

- **Phase 15 step 4** (mail takes what is new from the store): not done. It needs a consumer position in the store or a change to the mailbox record and protocol, and a mail dropped from the cursor is never settled.
- Allocator ledger checks of phase 13: not applicable, no `supervision.ledger-*` events on this branch.
- `fgos coding test run` and `fgos coding verify`: not run, by instruction.
- R9 (old release loses no entry) is proven by a test over two ledgers, not by running an old release.

## Proof

- `cargo test --workspace`: one failure, `head_request::a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched`. It fails the same way at `9c1bb94cba`, before this work.
- `cargo test -p fgos-config` alone does not compile (`store_section.rs` needs `--features host-provider`); with the feature it passes.
- `node scripts/run-tests.mjs` with isolated HOME and state: 1464 pass, 9 fail. All 9 came from my environment (no session id, state directory mode 0775). The four files rerun with `FGOS_SESSION_ID` and mode 0700 pass.
- `cargo fmt --all --check`: clean.

## Scratch copy of real data

A clone under `/var/tmp/p13scratch` with its own bare origin, HOME and state; event refs fetched from this repository. Events were taken in by `events sync`.

| Check | Result |
|---|---|
| Work items, kept rows vs fold from zero (7,741 events) | equal; kept read 39 ms |
| Questions (2,640 events, 1,050 questions) | equal |
| Human gate (267 events) | 267 held in kept subjects (count compared, not content) |
| Queue (17,657 raised, 13 open) | open set equal |
| Keeper (10,229 records, 2,488 steps) | rounds and latest decision equal on every step |
| Documentation (28 events) | same events, same order |
| `fgos backlog show`, release build, 20 runs, load 23 on 24 cores | p50 79 ms, p95 88 ms (limit 300 ms) |
| Eight concurrent `backlog set`, three rounds | 24 of 24 succeed; completions about 140 to 200 ms apart, last at 1.45 s. Hold time is inferred from the spacing (under 1 s), not read from hold records |

Not compared on real data: choices and authority scores (kept state covered by unit tests only).

The long holds named in phase 14 step 4 are taken to come from full folds under the record lock; the cause was not read from hold records.

## Left behind

`/var/tmp/p13scratch`, `/var/tmp/p13base` (a build of `9c1bb94cba`, several GB), `/var/tmp/p13parity`, `/var/tmp/p13node.EJ6pWr`, `/var/tmp/p13home.*`, `/var/tmp/p13state`, `/var/tmp/*.log`. All scratch, safe to delete.

In the scratch clone, `fgctl init` downloaded the public release v0.2.0-rc.15 from GitHub into the scratch state.
