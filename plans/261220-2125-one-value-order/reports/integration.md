# Integration: one value order (phase 08)

## Landed

Phases 01-05 and 06 are on main (tip 36f474d32f). Phase 07 is parked until the decide component of row p-ufct7fpugf is done.

## Closing gate

`fgos coding verify --base origin/main` ended red only on the known trunk reds, none new: the attempt-lock test (row p-j6viqliokf), the census `unresolved-binary` site at `git.rs:42` (row p-3vlhph6wfn) and `help-routes.test.mjs` on a stale installed host. Its stop at the tests step meant the Node tests did not run in it; the affected ones were run by hand, 77 of 77 passed. No `fgos release check` was run: landing is a fast-forward push from this machine.

## Criterion 1 by hand on real data

`backlog query ready` answers one row (p-szbeke5db4, goal-less slot) and `backlog query order` ranks it 341 of 530, so on today's data the three readers cannot disagree in relative order: ready holds a single item. The one-order guarantee is proved by the property and order tests in `packages/work-item/rust/tests/` (the former supervision pull cases moved there with every assertion kept), not by this sample. The supervisor pull (`fgos supervisor plans`) lists plans, not rows, and none of the open ones is admissible today.

## Named debt

- Criterion 8 (live proof, owner secretary) and criterion 7's real run: phase 07, row p-ufct7fpugf. Until it lands every row has no mission, tier or effort, see `order-comparison.md`.
- Leftover rows: p-sxismrpk2q (worker report still offers P1-P3), p-2t7xmjgz7s (blank tier for rows only in a file), p-nydii5d6hz (`ValueProjection::apply` has no caller).
