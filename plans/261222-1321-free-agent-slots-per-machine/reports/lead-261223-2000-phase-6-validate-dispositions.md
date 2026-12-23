# Phase 6: dispositions of the plan validation

Case `wf-run-1798029417167-7abf96af`, ticket `c-305344-1798029698533`, outcome `findings`. Both producers and one red-team pass
say READY WITH CONSTRAINTS; the other red-team pass and both reviewer passes say NOT READY. All name the same gaps. Nothing
reopens an owner decision, and every file is in the plan's footprint.

| Finding | Disposition |
|---|---|
| `apps/fgos/tests/backlog_door.rs` calls the changed function and is not in the write list | accepted: added; no other phase of the wave writes it |
| Due but unseated leads are not subtracted, so a machine invites a plan it then refuses | accepted (step 1, with a test) |
| Fixed mode is undefined; a machine without a level could publish nothing | accepted: admission's own count (step 1) |
| An unreadable seat pool looks like fixed mode | accepted: no number (step 1) |
| `Option<u64>` against the record's `Option<u32>` | accepted (step 2) |
| The fast-lane reserve is not named | decided: left out on purpose (step 1) |
| The new rule has no pure home for its proof; the old test name would match the last check | accepted (step 4, tests) |
| `backlog_checkpoint` also compiles `presence.rs` | accepted (verify) |
| A function that always answers 0 would pass the listed tests | accepted: a positive case read back from origin |
| `backlog-door.v1.json` still says "fresh and not busy" | left: the words stay true ("not busy" is now "would take a lead"), and the file is outside the plan's footprint |
