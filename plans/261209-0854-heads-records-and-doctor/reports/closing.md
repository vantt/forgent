# Closing report: heads, records and doctor

Evidence is on main. Phase 6 steps 1 and 2 (merge, full gate) are the lead's; this report covers the row dispositions.

## Rows

| row | disposition | fixing commit or evidence |
|---|---|---|
| p-i3wtdpfeyk | done (already fixed) | `d06b613b3a`, `ee455dd153`; tests `the_other_contract_verbs_map_their_words_and_flags` (`apps/fgos/src/routing.rs`) and, in `test/session-host/head-request.test.mjs`, `a session stop with reason sleep carries wakeAt, plan and phase through to a stopped head` |
| p-eyasteoo6w | done | phase 1 `2fc660b6eb`: failure category and reason on the attempt object and record |
| p-dy7wrhz5vr | done | phase 1 `2fc660b6eb`: only `resume` has a real re-run path and is marked; `reopen` and `retry` are named non-goals |
| p-pjg5arkr7q | done | phase 1 `2fc660b6eb`: workflow and pattern on unit and attempt records (the writer/reader key mismatch fixed); the two council definitions filter to workflow-run attempts |
| p-lkbkcthzmi | done | `2c10a76a48` (every stop logs its measured fraction, decision, reason and outcome to `stop-trace.jsonl`); threshold named in `docs/platform/session-host/spec.md` section 8.3 and set in `core/config-standard/sessionRotation.yaml`; phase 2 `97c10fa809` (`reports/rotation-cost.md`) |
| p-lyyymkebsf | done | phase 3 `f55cc61e6d`; owning test `a_release_run_waits_while_a_fresh_lead_check_waiting_marker_exists_takes_the_seat_once_it_is_gone_ignores_a_marker_older_than_the_gate_wait_and_a_check_or_rollback_ignores_the_rule` in `packages/run-supervisor/rust/tests/head_request.rs`, plus `a_release_check_does_not_yield_to_a_fresh_waiting_marker_and_leaves_none_behind` |
| p-24dxhwq7zr | done (was already `done`) | measurement landed earlier (ops-metrics); the record gaps it named are closed by phase 1 `2fc660b6eb`; note added saying what is not claimed |
| p-eiwz6yypdg | stays proposed | phase 4 `1b444781d2`; measured 51.5 s, estimate 28-31 s against 12 s, not re-measured (see Named debt) |
| p-u4gmg3dqfx | stays proposed | phase 5 `40bb595cca`, `9a507f8470`; the rest is body gaps (see Named debt) |

## Named debt

### p-eiwz6yypdg: doctor did not reach 12 s

- Measured before (`reports/doctor-measure.md`): mean 51.5 s wall, 1.27 GB peak.
- Two fixes in `1b444781d2`: `delivered-not-on-trunk` makes one `for-each-ref refs/heads/fgw/` call instead of one Git run per work item (5.9 s to under 0.5 s estimated); the event store `status` verifies each ref history once (`WalkMemo`; 5 walks to 1 in the proof test; `event-store-machine-id` 22.8 s to about 5-8 s estimated).
- After: an estimate of about 28-31 s, **not re-measured**, because every release is held by owner question q-jwwi3gcfrr, so the activated release does not carry the fixes. The 12 s goal is not met.
- Next causes, in order: the other rows (about 18 s, led by `git-repository-config` 3.1 s), `event-store-open-root` facts (4.1 s, Git probes and config reads, no ref walk), and the non-walk part of `status`.
- Disposition: keep open (listed in `keepOpen`); re-measure after the next release, then fix the next cause inside the row or hand the figure to the owner to accept or defer. The umbrella plan `261207-1719-speed-stability-umbrella` still cites this row: this report is authoritative that the row stays open.

### p-u4gmg3dqfx: plans still failing or unreadable

79 of 89 were fixed by `186371db02`; phase 5 repaired the front matter of the rest. Read-only checks at this tip: `node scripts/plan-contract-check.mjs --all` reports one failing plan (`261118-1117-external-ui-integration-multica`); Lead-confirmed: `fgos resource-check --portfolio` (the same plan reader, activated release 0fc3fba9) reads 254 plans and refuses four, all phase-table-missing: `261017-1313-fgos-platform-program-board`, `261020-1757-test-governance-port-inventory-and-slow-file-extraction`, `261106-1216-doctor-readiness-only`, `261114-2051-rust-verb-migration-program`. None is refused for priority, front matter or source (criterion 9 met).

| plan | state | proposed disposition |
|---|---|---|
| `261118-1117-external-ui-integration-multica` (draft, P3) | fails the check: `source` not a list, six sections missing | owner's call: finish it, or withdraw it. Recommend withdraw unless the multica integration is still wanted; editing the body to satisfy the check is a non-goal |
| `261124-1026-harden-next-round` (draft, P1) | a draft with `priority` and `source` present; body gaps named in the plan's non-goals, not failing the check now | owner's call: finish it as the next HARDEN round or withdraw it; keep it a draft until then |
| `261017-1313-fgos-platform-program-board` (running) | the board holds no plan-v1 phase table, so the supervisor reader cannot read it | leave it as a board and mark it so; a one-line reader exemption for the board is a plan of its own, not a data repair |
| `261020-1757-test-governance-port-inventory-and-slow-file-extraction` (status `running`, P2) | refused, phase-table-missing: work is tracked in a rows table (P2G, P2H, P3, RS5, D1, H1-H5), not a plan-v1 phase table; the rows are done or parked with a trigger | owner's call whether to mark it `done` (phases 2 and 3 done; H2 and H3 parked with triggers); a phase-table rewrite is not a data repair |
| `261106-1216-doctor-readiness-only` (status `running`, P1) | refused, phase-table-missing: its `## Phases` table has another column shape (lane, depends on, parallel with, estimate); phases 01-08 and 10 landed, 09 open (WORK's rows and the `work-incidents` pointer) | owner's call: mark it `done` once phase 09 is handed off or withdrawn, else leave it running; no body edit here |
| `261114-2051-rust-verb-migration-program` (status `running`, P1) | refused, phase-table-missing: a program index whose only phase files are F0 (00-11); S1-S7 get their own plans when they start | leave as a program index and mark it so; the same reader exemption as the board |

Disposition: keep open (listed in `keepOpen`) until the owner decides the two drafts and the four refused plans; then close it with `fgos resource-check --portfolio` refusing no plan.

## Not done here

- Full gate (`npm test`, `cargo test --workspace`, `fgos release check`) is the lead's step 2 and is not recorded here.
- The coordination-help raise about the umbrella's claim on p-eiwz6yypdg (step 4) is the lead's: this report is the authoritative record that the row stays open.
