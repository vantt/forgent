# Phase 12: live proofs (2026-11-30 14:15 +07): both criteria recorded as named debt

Criteria 5 and 6 are `debt-ok`. Neither could be met, and both are blocked by the same gap.

**The gap.** The gemini accounts are quarantined, and the only way to lift a quarantine is through a probe, which agy accounts do not have. `gemini/tetnu` and `gemini-lite/mucdong` carry a `quota-limit` quarantine. It was recorded with "until 07:08:58Z / 07:09:07Z" but `resetKnown false`, and it was still in force at 07:12Z. The door that lifts a quarantine, `probe-account --leg direct --record`, answers `no-probe` ("no probe exists for this credential layout") for the agy credential layout. So no gemini run can reach agy until the quarantine is lifted some other way.

**Gemini budget.** Used: 0 of 3. Every attempt was refused at the lease, before anything launched.

## Runs

The supervisor's full output for steps 1 to 4 is in `reports/supervisor-261130-phase-12-probes.txt`.

1. `fgos dispatch explain --for classify`: family gemini, invocation `agy-herdr-bwrap`, picked through `tierFallback.standard`. mucdong sits in pool `gemini-lite`.
2. `fgos dispatch inspect`: mucdong is quarantined (quota-limit) until 07:09:07Z, and tetnu until 07:08:58Z.
3. `probe-account --provider gemini --account mucdong --leg harness`: `nothing-to-probe`.
4. `probe-account ... --leg direct --record`: `no-probe`, recorded true. The quarantine was not lifted.
5. Writer check, run by the lead at 07:12Z in worktree `…-p12` with `fgos run --provider gemini --capability execute`: unit `unit-run-1796022737003-fc70d573`.
   - Attempts `producer/1` and `1-fb1` (gemini, `agy-cli-bwrap`) were refused with `provider-capacity-lease-conflict` ("account gemini/tetnu is quarantined").
   - Fallback `1-fb2` (deepseek, `pi-cli-bwrap`) wrote the file, and the runner committed it as `ae9e7f7768` on `standardize-invocation-and-account-config/p12`.
   - So the commit proves the runner's writer path, not agy. The branch is not landed. Its only content is a scratch line.

## Named debt (for the phase-13 closing report and a backlog row)

- **Criterion 5:** the mucdong low-tier harness `ok` is unproven. agy accounts have no probe, so their quarantine cannot be lifted through the door.
- **Criterion 6:** no agy writer run in a worktree yet, so the `--new-project` question is still open. Same cause as criterion 5.

The follow-up is an agy probe, or another door that lifts an agy quota quarantine. Then repeat step 5 with `--provider gemini`.

No repo file changed in this phase: `core/config-standard/runner.yaml` and the golden are untouched.
