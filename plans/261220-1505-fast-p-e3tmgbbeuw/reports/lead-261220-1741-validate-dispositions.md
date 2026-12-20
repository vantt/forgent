# Validate-plan dispositions after the owner's grant

Lead report, 2026-12-20 17:41 (Asia/Saigon).

## What ran

- The owner granted validateApprove (`q-o67iqfa4fn`, answered approve). `q-yc3up3cqem` then defaulted, and its
  default ("stay parked until the grant") is moot because the grant exists; acked.
- Two reviewed validate passes (`unit-run-1797758925117-3fd38a4b`, `unit-run-1797759423197-633c8a21`) settled
  `policy-refusal`: the reviewer seat (executor xai) wrote an agent-result claim that failed schema validation. The
  producer passed both times. Recorded as friction `reviewer-seat-invalid-agent-result-claim`.
- The third reviewed pass (`unit-run-1797762769600-f917e90d`): producer pass and reviewer pass, red-team findings.
  The case reached `plan-validated`.

## Red-team findings

| Finding | Disposition | Evidence |
|---|---|---|
| The phase file still said "Parked" while the plan runs | accepted | The park line is replaced by a "Lifted" line naming the grant and the unit; `fgos coding plan check --as ready` answers ok |
| The validateApprove grant is not effective (`fgos gate check` answers ask) | rejected | `gate check` evaluates the policy, which asks, and does not look up a grant. The grant is `q-o67iqfa4fn` (answered approve), and the case's `plan-validated` milestone, whose evidence is the validate verdict plus the grant, is achieved (`fgos workflow status wf-run-1797754137915-49033788`) |
| Raw `node --test` on the herdr tests cannot run in this checkout | accepted | Reproduced in the main checkout: `git-addon-not-shipped` from `scripts/lib/native-door.mjs`. The slice now proves Node files through `fgos coding test run --base origin/main`, the doctrine's test door |
| Earlier: the Authority map names the wrong row | accepted earlier | The map names `config` (landed in `c-43410-1797759904858`) |

## Next

One writing unit in the case, a review of the diff by an independent reviewer, the pre-land verification of
`domains/coding/AGENTS.md` without the closing gate, then `fgos land fast-p-e3tmgbbeuw/p01`.
