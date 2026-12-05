# Closing report: 261205-0611-stabilize-land-door-gate-and-reads

All eleven phases are done. The closing release check on the integration branch is the gate below.

## Gate

| check | ticket | npm test | cargo test --workspace |
|---|---|---|---|
| first (pre-release head) | c-105226-1796487114942 | 1 fail (closing-block) | pass |
| second (post-release head) | c-1661-1796490124960 | 1 fail (closing-block) | pass, release target |
| third (closing tip afa4488796) | c-89622-1796501553461 | 6669 pass, 0 fail | 1 fail: `gateway_control` fake-cargo `Text file busy`, row p-mepuhdcxuy |
| fourth (same tip) | c-91790-1796503078690 | 6669 pass, 0 fail | pass (green: true) |

## Acceptance criteria

1. [core] met: p01, land 9ae2ee7a65.
2. [core] met: phase-2 report names the cause; [debt-ok] met: doc-tests green on the release target in
   c-1661-1796490124960 (670 build paths, all `.fgos/runtime/release/cargo-target`, no E0463).
3. [core] met: p03, land b1a94c6d3d; report `lead-261205-1922-phase-03-seed-cause.md`.
4. [core] met: p04, land 37ca4118d4.
5. [core] met: p05, land 9eb6adb7bd.
6. [core] met: p07, land 5a2766ac8f.
7. [core] met: p08, land 7732969a95, plus a980376be6 (status lists bounded so the reply fits the socket). Live through a
   lead socket after the 00:31 release and lead:SUPERVISOR's `fgos git compact`: settled ticket c-1661 (record,
   bounded log tail, journal text) and running ticket c-89622 (runner alive, PIDs 2461935 and 197381), ticket files
   byte-identical before and after; another persona refused `read-not-granted` is proven by the phase-8 tests.
8. [core] met: p09 (lands 32dd5f445c, a9305dab55); [debt-ok] open: `fgos authority render --check` after the next model
   land, not yet observed.
9. [core] met: p10, land 9016ef72be.
10. [core] met: p11, land 758a874c2d; report `lead-261205-2142-phase-11-shaper-save-cause.md`.
11. [core] met when the integration branch lands: each `source` row set done with its commit; the closing check c-91790-1796503078690 is green on tip afa4488796 (main plus the changelog and the rows).

## Work taken on in phase 6

- `fgos git status` printed 9 MB (every finished journal chain), cut by the forwarder at 256 KiB: fixed in a980376be6.
  The remaining scan cost (36-59 s) comes from the journal's size: lead:SUPERVISOR ran `fgos git compact` (8,996
  chains, 14,545 ledger entries archived).
- p-5dp7ira76a (owned here by the supervisor's widen under criterion 11): the clean-doctor closing-block test failed
  because 8cbadfc21f (this plan's phase-3 follow-up) wrote the test's global config at umask 664, so
  `config-global-permissions` failed and init ran `doctor --fix`. Proven by two unconfined diagnostics run by
  lead:SUPERVISOR (the test cannot run confined: the machine install.lock). Fixed in bca9ae3369 (`writeGlobalConfig`
  writes 0600).

## Debt and follow-ups

- [debt-ok] criterion 8 part: `fgos authority render --check` clean after the next model land.
- p-52fegurlvx (P1, opened): finished RemoteFetch and RemotePush journal chains are never compacted (23,827 of 33,650);
  every full journal scan, including `fgos git status`, grows with them.
- p-mepuhdcxuy (existing): the `gateway_control` fake-cargo test hit `Text file busy` in c-89622; another case of that
  row's class.

## Ideas for the owner (RUL104: none built)

None.

## Cleanup

Worktrees p06b and p06c were removed by their lands. Scratch diagnostic files under `reports/closing-block-diag*` are
untracked and not landed.
