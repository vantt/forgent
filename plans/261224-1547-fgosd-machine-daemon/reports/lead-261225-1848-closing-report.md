# Closing report: fgosd, one machine daemon

All 12 phases are on main. The release built from main was activated on fg-server2 on 2026-12-25 and `fgosd`
pulses this project.

## Evidence

- Criteria 1-4, 6-11, 14-17: the tests each criterion names, in the full affected run before land and in the
  `fgosd` workflow on Linux, macOS and Windows.
- Criterion 5: the move is proven by `daemon_install.rs`; the old-timer case runs on Linux only. On fg-server2 one
  other project (`doors-audit-fixture`) stays on its own timer because its release ships no `fgosd`.
- Criterion 15: idle CPU read 0.007 s/min on Linux, 0.023 on Windows and 0.043 on macOS against 0.06, summed over
  160 s. A minute with 20 pulses read up to 0.156 s on Windows; the cause of slow pulses is `p-5hwg6mwj5z`.

## Follow-ups

- Criteria 12, 13, 18 (live proofs): `p-ovimsbhdlh`, owner supervisor, due 24 hours after activation.
- Open before this plan and still open: `p-kseqejvrjg`.
- Temporary directories left by test runs: `p-27whxsqinh`. Test daemons started by install cases can outlive the
  run.
