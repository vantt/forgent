# No-cage baseline for the live rows (criterion 7 comparison)

Run 2026-12-08 on the owner's machine, outside any head cage, `CARGO_TARGET_DIR=/home/vantt/.cache/forgent-cargo-target`,
free disk 100 GB, tree = main at 3a0c45b5e7.

| command | exit | result |
|---|---|---|
| `cargo test -p fgos-execution-engine --test confinement_request --locked` | 0 | 11 passed, 0 failed |
| `npm test -- test/scripts/check-decision-citation-drift.test.mjs` | 0 | 26 pass, 0 fail |

A confined head row that fails while these pass outside the cage is a cage failure; one that fails the same way here
is not (criterion 7).

Not run here, by design: `head-grant-probe.live.mjs` (needs a head's request socket and `FGOS_HEAD_*` env; outside a head
`fgos can-i` answers "operation 'can-i.decide' not found in catalog"), the friction/mailbox/questions rows, and the
two-peer spike (needs live Claude sessions and the confined launch).
