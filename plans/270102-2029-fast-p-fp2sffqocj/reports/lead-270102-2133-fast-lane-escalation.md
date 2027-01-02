# Fast-lane escalation of p-fp2sffqocj

2027-01-02, fast-lane lead (plan 270102-2029-fast-p-fp2sffqocj, withdrawn with no code written). Diagnosis from reading the source and the print commit f7e648dc5f; not yet reproduced by a test.

Cause: `new_path` in `apps/fgos/src/wiring/backlog_print.rs` falls back to `plans/backlog/<id>.md` when the convention door gives the row's id no name. `render` calls it for every recorded row that no trunk file holds, so a closed row with a hand-written id whose file was removed gets a badly named file again. The four rows are recorded as `wontfix` (shown as `dropped`).

Proposed fix, in two files: in `render`, a closed row that no file holds and that the convention door cannot name gets no file and no index row. An open row keeps the fallback, so no open work is hidden. `render_index` refuses an item with no path (`unknown-item`), so such rows must be taken out of the view it is given. Owning test: `apps/fgos/tests/backlog_print.rs` (record a hand-written id, close it, print: no file, no index row; a closed row with a minted id still gets its file; delete an already printed file by hand, print again: it stays gone). The print paragraph of `docs/platform/work-state/spec.md` says "writes every recorded row's file" and needs the exception.

Why not fast: the four files must be deleted from `plans/backlog-archive/`, and the fast lane admits no `plans/` path outside the plan's own directory (`fast-lane-not-small`).

Timing: the activated release still has the old print. It runs every 14400 s and last landed 2027-01-02 19:24 +07, so it can add the four files again from about 23:24 +07, and every 4 hours, until a release with the fix is active. The commit a release certifies must therefore have the files deleted and no old print after that deletion. `plans/backlog.md` links the four files until the next print.
