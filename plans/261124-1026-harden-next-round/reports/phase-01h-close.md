# Phase 1h: session layer close (T2–T3)

Measured on branch `plan/harden-next-round` at `4e69327a5a` (2026-12-15), against `74d843425c` (the 2026-12-14
column of `phase-00-recount.md` §1). Layer commits: `275a1cccf2`..`4e69327a5a` without `f2bbc57e7e` (phase 2).

## 1. Before and after

| Measure | `74d843425c` | `4e69327a5a` | Phase |
|---|---|---|---|
| `src/session-host/*.mjs` | 9 files, 3,452 lines | 1 file, 56 lines (`start-context.mjs`, repo tooling, moves in 4e) | 1e–1g |
| `src/session-rotation/*.mjs` | 2 files, 352 lines | 0 | 1g |
| delete guard, main-checkout reset (`src/git`, `src/runner`) | 2 files | 0 | 1b, 1d |
| beacon writer `src/runner/main-checkout-activity.mjs` | Node writer and reader | Rust op beside the reader (`holder-lock` `beacon.rs`); the Node file stays until the hook switch | 1c, 5o |
| `git ls-files 'src/*.mjs' 'bin/*.mjs'` (whole tree) | 249 files, 62,071 lines | 236 files, 57,235 lines (12 of the 13 files are this layer's, 1 is phase 2's) | 1a–1g, 2 |
| `"legacy-cli"` routes | 55 | 52: `session`, `request`, `main-checkout-reset` are native | 1d–1g |
| door rows naming S6b/S7 | 22 | 22 (the layer owned none) | – |
| doctor rows `bridge:S6b|S7` | 13 | 13 (the layer owned none) | – |
| Rust→Node bridges | 4 | 2: `run-supervisor/head_request.rs` `exec_payload` is gone; `supervision.rs` starts, stops and rotates heads through the host's own verbs; `doctor/bridge.rs` and `run.rs`→`admission-peer.mjs` remain (T9 5p, T6 3i), and `supervision.rs` still spawns legacy `workflow records` (T6) | 1e–1g |

## 2. One-door rows of the layer (`phase-00-recount.md` §3)

| Door row (job) | Kept door | Node door removed | State |
|---|---|---|---|
| delete-guard-keyword-list | `agent_hooks.rs` prefilter data; verdict `packages/git/rust/src/delete_guard.rs` | Node test matcher, `src/git` guard | closed (1b) |
| main-checkout-activity-beacon | `packages/holder-lock/rust/src/beacon.rs` | `src/runner/main-checkout-activity.mjs` | Rust op closed (1c); the Node writer is deleted with the pre-commit hook switch in 5o, as planned; the row keeps its `retiredBy` until then |
| execution-s-node-seam (session-host head-*) | `apps/fgos/src/wiring/head_session/`, `head_relay.rs`, run-supervisor relay | `src/session-host/head-*.mjs`, `src/session-rotation/*.mjs` | closed for the session part (1e–1g); the row's other Node entries belong to 3b, 3d, 3i, 3k, 5d–5n |
| lineage folder of a head (job the model lacked) | `fgos_session_host::placement` (one record door) | the Node writer | closed (1g) |

H6 (session-host and rotation never through a council) is closed by the decision record of 1a
(`docs/platform/session-host/spec.md` decision history). The delete-guard part of H7 is closed by 1b; the
decision-question and `runner/hook.mjs` parts stay with 5l.

## 3. Net Δ per language (layer commits, `git log --numstat`)

| Kind | Added | Deleted | Net |
|---|---|---|---|
| Node (`*.mjs`, `*.js` outside tests) | 63 | 4,871 | −4,808 |
| Tests (`test/**`, `*/tests/**`) | 2,156 | 5,773 | −3,617 |
| Rust (`*.rs` outside `tests/`, inline unit tests included) | 13,228 | 668 | +12,560 |
| Other (contracts, specs, model, changelog) | 1,875 | 441 | +1,434 |

Node + Rust + tests: +4,135. The Rust increase is the port itself and is paid for by the deletions named above:
the eight deleted `src/session-host` files (head start, stop, list, relay, grants and client; 3,396 lines),
the rotation writer (`src/session-rotation`, 352), the delete guard and main-checkout reset guard, and the 5,773
lines of Node tests whose behaviours now have Rust owners (named in each phase's commit). Rust is larger than the
Node it replaces because the native code carries the refusal vectors and unit tests inline
(`head_session/vectors.rs`, the `#[cfg(test)]` modules of `head_session/*.rs` and `rotate.rs`).

## 4. Owner ideas and live-proof items

Owner ideas met in this layer (RUL104: recorded, not done):

- The git door pushes by pinned URL, so a successful push never moves `refs/remotes/<remote>/<branch>`; every
  reader of "the trunk tip" lags one land behind until the next fetch. The fast-lane door was fixed locally in this
  layer (`4e69327a5a`: it catches up once more after its land before its lead reads its plan). Idea: have the git
  door's acknowledged push update the matching remote-tracking ref, as `git push <name>` does, so no caller needs
  its own catch-up. Evidence: the fast-lane wiring test went `grant-invalid` once its lead start ran for real.
- Live persona values of the start-context composer (`apps/fgos/src/wiring/context_engine/values.rs`) list only the
  project tree's agent definitions (`tiers_of(root, root)`), while the start's persona pin also reads the active
  release's `core/agents`. In a project that is not the fgOS checkout, a core persona (`lead`, `planner`,
  `supervisor`) would then be refused `start-fact-value-invalid` unless the project copies it into `fgos/agents`.
  Not reproduced on a real project here; on main since the when-key registry v2. Worth one live check by fg-server2.

`[core][live-proof: fg-server2]` items of this layer: `fgos doctor` and the smoke run green on the activated release
after the land, doctor wall time at or below 12 s, and the p50/p95 of `session start|stop|list|rotate`,
`request result` and `main-checkout-reset` before and after (acceptance 5).

## Verification

The phase rule of this plan's owner (2026-12-15) runs only affected tests per phase and leaves the whole-suite gate
(`npm test`, `cargo test --workspace`) to the plan's final gate before its one land; this close report records the
layer, and that gate certifies it. Affected tests run for the layer's last change: `cargo test -p fgos --test
supervision_verbs` 45/45 (unconfined, the four head start and stop proofs placing real heads), `cargo clippy -p fgos
--all-targets -- -D warnings` clean.
