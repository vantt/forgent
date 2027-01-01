# Verdict: rehearsal stage 2, 2027-01-01

**Not passed yet: no stop condition held and the seat did everything asked, but two small defects must be fixed before stage 3.**
Result: `rehearsal-270101-1536-stage-2-result.md`; raw files in `/var/tmp/allocator-rehearsal-4/out`. Commit `ddf35fbcbe`. I read the raw
files of part B, the takeover, the origin-away runs and the race runs against the result; they agree.

Shown: one seat holder at a time; takeover after about 640 s with a limit of 600 s, epoch 1 to 2 once; the old holder wrote nothing; equal
boards once synced; under a hold no step over 22.6 s (stage 1: 238 s) and no new claim; claims stayed at 48.

| Finding | Judgement |
|---|---|
| 1. With origin away the board does not say why | Defect, a pass condition of this stage. `allocator/board.rs` `survey` turns a seat that cannot be read into "no holder". Fixed in phase 16, round 6 |
| 2. A machine nobody has pinned is not listed | As designed: a machine is trusted from its first verified signature (identity spec, section 5a). fg-server2 has fg-server and design-lap pinned and confirmed. To check on fg-server before stage 4. No change here |
| 3. A listed item is not started while the event queue is empty | Defect. The keeper runs admission only for an open event or a waiting head (`keep.rs`), and an assignment written by another machine is neither. Work would wait for an unrelated event. Fixed in phase 16, round 6 |
| 4. The claim of a lead that never started stays | As decided in round 5: a lead's claim is admission's, its plan is `running`, and a lead that is gone is the supervisor's to restart. No supervisor can live in the copies. It did not grow |
| 5. ssh origin refused inside fgOS's user namespace | Real, outside this plan, and our origin is https. Gets its own backlog row |

Weak points that remain: no head could start, so "no work claimed by both" rests on the host tests of criteria 1 to 3, not on this stage. The seat
holder's allocator step took 13.6 to 16.7 s over a link with 20 ms delay, against 2.4 to 10.7 s on the machine that holds origin; stage 3 measures it against the real
origin, and a step over 60 s stops it.

Stage 2 is not run again as a whole: both defects have a host test over two clones and one origin, and nothing in the seat changes.
