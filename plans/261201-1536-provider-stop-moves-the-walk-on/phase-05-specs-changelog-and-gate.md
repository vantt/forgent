# Phase 5: Specs, changelog and the full gate

Parked: docs and changelog landed (becd6ce688), waiting on one green `fgos release check` on main at or after becd6ce688, since three runs on tip 1dfe4fcd4a went red only on `Disk quota exceeded` under the gate TMPDIR `/tmp/r` and one timing test outside this plan; lifts: supervisor

Capability: `code:implement` (the gate run is the lead's host step). Acceptance criteria 5 and 6 of `plan.md`.

## Inputs

- `plan.md` of this plan; the commit summaries of phases 1-4 (the posture measurement of phase 3, the Node twin
  and `max_tokens` findings of phase 4).
- `docs/platform/agent-protocol/spec.md` (the `blocked(usage-limit)` wording; 402 not listed).
- `docs/platform/runner/spec.md` (bind and explain), `docs/platform/runner/contracts/unit-run-result.md`
  (`infrastructureReason`, commit, `incompleteReason`).
- `docs/platform/agent-confinement/spec.md` (refresh-ahead).
- `changelog.d/README.md` (fragment scheme).
- Documentation write door: `fgos doc locate` for each claim before writing.

## Files it may write

- `docs/platform/agent-protocol/spec.md`
- `docs/platform/runner/spec.md`
- `docs/platform/runner/contracts/unit-run-result.md`
- `docs/platform/agent-confinement/spec.md`
- `changelog.d/261201-1536-provider-stop-moves-the-walk-on.md`
- `plans/261201-1536-provider-stop-moves-the-walk-on/reports/**`

## Steps

1. Merge the four phase branches into the integration worktree.
2. Update each spec at the unit `fgos doc locate` returns: an exit-0 run with no outbox result is read for a
   provider stop; a 402 or out-of-credits is `usage-limit`; a provider stop beats an inferred pass and commits
   nothing; explain binds with the live overlay and the bind's account view; an API-key pi login is
   `unsupported-layout` for refresh-ahead.
3. Write the changelog fragment (user-visible: units stopped by quota or credits fall back instead of failing
   exit 11 or landing a partial commit; `dispatch explain` shows quarantined accounts).
4. Lead host step: `fgos release check --worktree <path>`.
5. Write the closing report in `reports/` (name from `fgos convention path`): each criterion with its proof,
   criterion 5 met or named debt, the Node twin finding, and the four backlog rows to close for the secretary.

## Verify

`fgos release check --worktree <path>` green (`npm test`, `cargo test --workspace`);
`node scripts/plan-contract-check.mjs --plan plans/261201-1536-provider-stop-moves-the-walk-on` ok.

## Rollback

`git revert <sha>` of this phase's squash commit (docs and changelog only).
