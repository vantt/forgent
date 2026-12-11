# Plan done principle (D-ADR0086, owner-approved 2026-12-11, option A)

Reused: unit `ready-plan-runs-unattended` ([core]/[debt-ok] marks, debt recording through the secretary), `plan-contract-check.mjs` mark check, `coordination-help` raise kind, `fgos release check --worktree`. Branch worktree-agent-a08ecc63b98438e33 (FGOS_RELEASE_BASE default for the release base) only changes how the base is chosen, so the rule says "measures against the base it is given" and does not name it.
Missing: no qualifier for release-provable criteria; no trunk-red rule. No existing trunk-red kind: used `coordination-help` with reason "trunk red: <check>".
Source of the rule: core/instructions/ready-plan-runs-unattended.md; others link. Decision narrative: docs/platform/run-supervisor/spec.md section 16 (holder via governance table; run-supervisor holds the lead release-check door). Reverting = one commit.
Checker: `[core][live-proof: <owner>]` accepted; missing owner or `[debt-ok][live-proof]` refused. Test in test/scripts/plan-contract-check.test.mjs.
D-ADR0086 minted through `fgos identity mint d-adr` (network worked).
