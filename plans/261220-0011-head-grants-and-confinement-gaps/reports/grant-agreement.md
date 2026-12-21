# Grant agreement and closing report (phase 11)

Release under test: `83bdeb78ff8e` (active 2026-12-21 00:35 +07). Probe: `test/live/head-grant-probe.live.mjs` at main `3cd832b589` (classifies a `role-mismatch` widen and an exit-0 `applied` tune as served).

## Probe results (confined heads, 36 verbs)
| Head | served | refused as expected | asked | not called (acts on caller) | not called (unsafe) | failed |
|---|---|---|---|---|---|---|
| secretary `probe` | 23 | 3 | 4 | 5 | 1 | **0** |
| supervisor `probe` | 22 | 4 | 4 | 5 | 1 | **0** |

The supervisor head's own summary called `release run` (`no-release-in-flight`) and `supervisor widen` (`pending-widen-not-found`) "failed" because their tickets settled failed. The probe rows themselves say `observed: served`: both are domain refusals that prove the door accepted the call. The counts add to 36, so no row is failed. Criterion 14 holds.

## Grant agreement (`fgos can-i`, outside a head answers by verb only)
| Persona | worktree remove | questions answer | session write board log |
|---|---|---|---|
| lead | ask | deny | ask |
| supervisor | ask | deny | allow |
| secretary | ask | allow | allow |

Criterion 12 (supervisor writes the board log) holds: allow for supervisor and secretary. An earlier reading on the same release gave `deny` for lead `worktree remove`; the argv differed, so treat this table as the current reading.

## Criteria
- 1-5, 7-13: on main with owning proofs (phases 01-10).
- 14: proven above.
- 6 `[live-proof: supervisor]`: not run. Named follow-up row `p-wmuvcynyyx`.

## Notes
- Store answers of `q-sykfwliuxq` and `q-yn3yvgjer4` are still open in the store; the owner answered A in chat.
- Both `probe` heads are stopped.
