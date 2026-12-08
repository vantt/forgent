# Head quota stop: facts (p-auypprszfz)

Read 2026-12-08 on branch p1-stability-group2/integration.

## Done-when clauses against evidence

1. Rotation and quarantine on a quota stop. Covered for a reading at or above 0.9.
   - `rotation/decide.rs` `decide`: weekly use at or above `thresholds.quota` returns hard with `weekly-quota-near-limit`, ahead of every other check. Test: `weekly_use_at_or_above_quota_rotates_hard_with_weekly_quota_near_limit_even_below_soft_and_with_pending_question_or_background_tasks`.
   - `apps/fgos/src/wiring/session_rotation_hook.rs` `stop_inner`: puts `stopFacts.quota` (`weeklyUsed`, `resetsAt`) on the `session rotate` request.
   - `src/session-host/head-start.mjs` (about line 930): quarantines the predecessor's leased account until `resetsAt` (`quota-limit`) before binding the successor; a missing lease or reset time is logged and the rotation goes on.
   - Spec: `docs/platform/session-host/spec.md`, "Stop, any head" and the decision of 2026-11-23.
2. One shared pool. Holds in owner-side state, nothing to edit.
   - `~/.fgos/private/accounts.yaml`: one `claude` pool with accounts `vantt` and `main`.
   - `.fgos/config.yaml` line 231: `personas.secretary.pool: claude` (owner 2026-11-22 20:55). `core/config-standard/secretary.yaml` names no pool or account.
3. Fixture. The `decide` test above is the owning proof of rotate-on-quota; the quarantine is read by the seat ranking (`seat-binding` `quarantined_until`) and the head bind (spec 2026-11-23).

## The open question: a quota stop between two status-line readings

Real cases: none. The 126 stop-trace lines under `.fgos/runtime/session-rotation/*/stop-trace.jsonl` (all 2026-11-27, six lineages) hold no quota reading and no `no-measure` stop; every line is `sidecar`, fresh, below soft. So there is no recorded jump from below 0.9 to 100.

From code, two separate cases:
- A turn that ends normally but whose status-line record is late: `measure` found no sidecar record newer than the hook and fell back to the transcript, whose measure had `quota: None`. A stale reading of 0.93 was ignored and the head did not rotate. This is a real gap and is fixed (below).
- A turn that dies on the provider's quota error: whether Claude Code runs its Stop hook on such a turn is not shown by any trace or by this repo's hook code; the hook reads only `transcript_path`, `session_id`, `last_assistant_message` and the task lists, and no payload field names a quota stop. The behavior is unproven, so no payload parsing was invented. If the Stop hook does not run, no hook-side change can catch it; the head then stops and the supervisor's watcher is the only observer. Left as the owner's question, with a recording owed (the `rate_limits` payload shape is also still unrecorded, spec line 181).

## Fix

`rotation/measure.rs`: when `measure` falls back to the transcript, it keeps the quota of the newest sidecar record of the same session, whatever its age, unless its `resetsAt` is not ahead of the hook's timestamp. Fixture: `a_stale_transcript_measure_keeps_the_last_sidecar_quota_that_has_not_yet_reset`. No new module, event or config key; `decide` and the hook are unchanged, so a stale 0.9 or more now rotates hard through the existing path.

Remaining limit: with no transcript at all the measure is still `None` and carries no quota.

## Owner-side lines

None to edit in `accounts.yaml` or `.fgos/config.yaml`. Open for the owner: record one real Claude Code Stop-hook payload from a quota-stopped turn to settle whether it fires.
