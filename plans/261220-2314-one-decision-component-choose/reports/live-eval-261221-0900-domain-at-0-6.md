# Live eval of the `domain` kind, Clef `clef-flash`, threshold 0.6 (acceptance criterion 7)

Run once on 2026-12-21 from the `odc` worktree: `cargo test -p fgos-choice-clef --test live_eval -- --ignored --nocapture`.
Both secret values resolved through the secrets seam (consumer `clef`); no value was printed or logged.

Over the first 40 open backlog rows whose `domain` fact is set (title as the only state text):

| right | wrong | silent | silent rate |
|---|---|---|---|
| 26 | 11 | 3 | 8% |

Error classes seen: none (no timeout, HTTP error or malformed answer; the run took 18 s).

All 11 wrong answers are `chose council` for a row whose fact says `coding`. Likely cause, not yet tested: the option
meanings come from the first `# ` heading of each `domains/<name>/AGENTS.md`; `domains/coding/AGENTS.md` has none
(its headings start at `## `), so the coding option's meaning is the bare word `coding` while `council` and
`marketing` get a descriptive sentence. Giving `coding` a descriptive meaning is a follow-up (backlog row opened by the
phase 2 delivery); it changes data, not code. Accuracy over rows the model answered at 0.6: 26 of 37 (70%).

## Re-run after the coding meaning (2026-12-21, row p-pdmohitfvw)

`domains/coding/AGENTS.md` now opens with a `# ` heading, so the coding option's meaning is a sentence. Same command, same 40 rows,
threshold 0.6: right 37, wrong 1, silent 2 (silent rate 5%). The cause named above is confirmed: the 11 wrong answers fell to 1.
