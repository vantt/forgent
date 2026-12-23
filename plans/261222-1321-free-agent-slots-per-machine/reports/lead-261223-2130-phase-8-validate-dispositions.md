# Phase 8 validation: what was found and what was decided

Judge `c-328304-1798034393402` (unclear, three questions) and validation `c-330203-1798034568132` (producer ready with
constraints; reviewer and red team not ready). All decisions stay inside the approved frame.

| Finding | Decision |
|---|---|
| A worker seat has 8 GiB of memory and 35 minutes; four builds in it are not a host result | The worker writes the script, the lead runs the levels in a session without a memory cap |
| Disk: 27 GiB free, four full build folders need more; the `supervisor.*` floor is only 2 GiB | A 20 GiB floor in the script, checked before and during a repeat; a level that does not fit is reported as not measured |
| Repeat 2 could reuse a warm folder | A new, empty folder per copy and repeat |
| `CARGO_SLOTS = 1` leaves no build seat | Only 2 or more may win |
| "10 % more" and "runs per hour" were not defined; which pressure figure was not said | Defined in steps 3, 6 and 8 |
| Seats held cannot be read in a seat, nor by a lead | Replaced by the CPU used by others and the load before the start, which show any foreign build |
| Script, four levels and report left no spare run | One writing run for the script, one kept for a change of the constant |
| A changed constant leaves the how-to stale and needs a changelog file | Both files added, only for that case |
| Raw `cargo` is not the standard run with its queue (reviewer) | Kept on purpose: the queue would hold back the fourth copy. The copies get the job count the queue would give; the report states the limit |
