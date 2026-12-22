# Dispositions: validate-plan of case wf-run-1797978654959-775b48aa

Run unit-run-1797978705239-47c5dfd2 (2026-12-22, outcome findings; `plan-validated` refused only for missing reality-gate lines, so rerun once).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The authority map names `execution-core`, but the production file belongs to `git` and the fixtures to `packaging-distribution` | accepted | Authority map corrected |
| 2 | Four active plans overlap the footprint (the mutation census in all four; `land.rs` and its test in `261223-0017-reboot-keeps-repository-identity`) | accepted | Advice, not a hold: rebase and regenerate before land. The census is a generated file, and the reboot plan has no code yet |
| 3 | The validation's latest commit changes tracked files | rejected | `92b600f885` is a backlog checkpoint that wrote this plan's widen, made before the run; the run's recorded `gitBefore` and `gitAfter` are equal |

The clarity check advised deleting the file on a failed write. Lead decision: complete an incomplete marker on a later call. Criterion 1 allows either, and only this one also covers a killed process and markers already broken on disk.

Run unit-run-1797979064787-6648c5f9 (2026-12-22, outcome policy-refusal: both reviewer rounds pass, both red-team rounds fail the reality gate).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 4 | No writable no-follow open on Windows; `windows_fs::open_no_follow` only reads | accepted for the brief, rejected as a scope problem | The same std call, `custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)`, also takes write access (`packages/durable-file/rust/src/lib.rs:477-483` opens for delete with it). It fits inside `write_cachedir_tag`, so `windows_fs.rs` and the write set do not change. Brief names the route |
| 5 | The owning test runs only on Linux | accepted | The repaired fixtures of `packages/distribution/rust/tests/targets.rs`, which is not limited to Linux, prove the repair on Windows too: their byte counts grow only when the marker is completed. The no-follow rule on Windows is proven by review and a Windows `cargo check`, not by a test |
| 6 | A foreign file holding a strict prefix would be overwritten while the brief says foreign content is unchanged | accepted | Brief reworded: a strict prefix counts as fgOS's own. Every caller passes only fgOS cargo caches, and no byte is lost, because the existing bytes are the first bytes of the signature |
| 7 | Impact analysis was only a grep although the tool is present | accepted, posture degraded | Lead ran `gitnexus impact write_cachedir_tag`: symbol not found, because the index is of 2026-11-30 (commit `e877495`), older than the function. `rg` cross-check: two production callers, `packages/distribution/rust/src/targets.rs:218` and `packages/execution/engine/src/confinement/policy/resolver.rs:720`; both take the result as before. The blast radius is confirmed by `rg` only |

Run unit-run-1797979457022-f6f03978 (2026-12-22, outcome findings; `plan-validated` achieved).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 8 | The verify's name filter can match no test and still pass | accepted | The brief requires `cachedir` in the test name and a reported count of at least 1 |
| 9 | The unit never runs the fixtures it changes | accepted | The brief and the verify also run `cargo test -p fgos-distribution --test all targets` |
| 10 | Two opens leave a gap in which a replaced foreign file would be overwritten | accepted | The read and write handle re-reads the content before it writes |
| 11 | A symlink or directory of that name could answer an error instead of Ok | accepted | A `symlink_metadata` check comes first; the test also covers a directory |
| 12 | No race test | rejected | Every caller passes fgOS's own caches, and the write is decided on the handle it goes through |
| 13 | Impact analysis is not a confirmed blast radius | accepted, already recorded | Degraded posture of row 7: stale index, `rg` cross-check, two callers |

Implement run unit-run-1797979903817-3b767661 (commit `663f9e7527`, outcome pass, no findings), then the independent review of that commit (pass).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 14 | Three comments about the marker writer are inexact | deferred | Not blocking, so no fix unit; row `p-lfac2clw5z` |
