# Phase 4: Prove or close the head quota stop below the threshold

Row: p-auypprszfz. Capability: `code:implement`. Owning proof: the inline tests of `packages/session-host/rust/src/rotation/decide.rs` (`cargo test -p fgos-session-host rotation`).

## Inputs
- `backlog/p-auypprszfz-a-head-that-hits-its-account-quota-rotates-onto-another-account.md`; plan `plans/261122-2307-heads-rotate-on-their-own/plan.md` (done) and `docs/platform/session-host/spec.md` Stop section (line near 176) and decision entry of 2026-11-23.
- `packages/session-host/rust/src/rotation/decide.rs` (`weekly-quota-near-limit` branch, line near 164-180), `rotation/measure.rs`, `apps/fgos/src/wiring/session_rotation_hook.rs` (`stop`, `stop_inner`).
- Stop traces of a head lineage: `<lineage>/stop-trace.jsonl` (secretary and supervisor lineages under `.fgos/`), read only.
- The owner's `~/.fgos/private/accounts.yaml` shows the shared `claude` pool; it is read, never edited.

## Footprint
`packages/session-host/rust/src/rotation/decide.rs`, `packages/session-host/rust/src/rotation/measure.rs`, `apps/fgos/src/wiring/session_rotation_hook.rs`, `docs/platform/session-host/spec.md`, `backlog/p-auypprszfz-a-head-that-hits-its-account-quota-rotates-onto-another-account.md`, `changelog.d/261208-1153-head-quota-stop.md`, `plans/261208-1153-p1-stability-and-ci-group2/reports/head-quota-facts.md`.

## Steps
1. Facts in `reports/head-quota-facts.md`. Map each Done-when clause to evidence: (1) rotation and quarantine on a quota stop: the 0.9 path, its test names and the spec lines; (2) shared pool: the `claude` pool in the owner's file and the secretary's persona floor in `core/config-standard/secretary.yaml`; (3) fixture: the existing quota tests. Then answer the one open question: can a Claude Code head hit the provider's quota stop between two status-line readings (usage jumps from below 0.9 to 100 in one turn) and then never run its Stop hook, or run it with no usable record? Use the stop traces for a real case and the hook code for what a stop without a status record decides.
2. If the path is covered: add the missing proof only if one clause has no test (extend the `decide.rs` tests, one test, named by behavior), then write the spec sentence that says so.
3. If a gap exists: handle it inside the existing Stop hook and `decide` (a hook payload that names a quota stop, or a record with used at or above the threshold regardless of staleness, rotates hard with `weekly-quota-near-limit` and quarantines the account until `resetsAt`, or until a configured fallback when none is reported). Fixture first, then the fix. No new module, event or config key.
4. If clause 2 (one shared pool, no private one-account pool for the secretary) turns out to need an edit to `accounts.yaml`, do not write it: record the exact lines for the owner in the facts report and the closing report.
5. Mark the row `done` with the proof named, or narrow it to the owner-side pool edit. Add a `- Fixed:` fragment only if code changed.

## Verify
`cargo test -p fgos-session-host rotation` and, if the hook changed, `cargo test -p fgos --test session_rotation_hook` (the hook's own test target; find its name with `rg -n "mod tests" apps/fgos/src/wiring/session_rotation_hook.rs`).

## Rollback
Revert the touched Rust files, spec, row and fragment; the facts report is additive.
