# Closing report: verify in minutes and two verify seats

Delivered on main with ffca8e650784fae10d564b879b9b2531e931e84c. Approved as delivered by the owner (q-rpt3thd6xx) after the code had landed.

## Criteria

Proven by a test on main: 1, 2, 3 (at the `test run` layer only), 4. Criterion 7 holds by its `rg` check. Criterion 6 is partly proven: a second ticket of one worktree is refused and seat directories are named per seat, but no test runs two verify tickets of different trees at ceiling 2.

## Named debt

- Criterion 5 (reuse of a green check, `verify.reuse`) was not delivered.
- The Outcome, the tools table, the footprint, the phase rows and the wording of criterion 4 still describe the plan before delivery.
- `p-ly3lpnt4xk` and `p-bipmnlr7uh` stay open. `release.gate.ceiling` stays 1.

## Follow-up

Criterion 8 (live proof) and phase 8 steps 2 and 5: row p-bgpcg6i5b7, owner `supervisor`, due 24 hours after the release that carries ffca8e6507 is activated.
