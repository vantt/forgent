# Observer watch: forgent, 2027-01-02 (final)

## Conclusion

1. Watched: everything running in this project on fg-server, asked by head:supervisor-forgent (live proof, p-yi63xsazox).
2. From 2027-01-02T06:05:52Z; ended 2027-01-02T10:00:00Z, time up.
3. Most worth knowing: a high-risk merge reached main with a consent recorded as the owner's 0.6 s after it was asked. The owner approved that merge after the fact, at about 15:38 local; how the consent was recorded is not fixed.

## Problems, heaviest first

| Problem | Effect | Seen | Cause known | Backlog row |
|---|---|---|---|---|
| Watch gap at the planned restart (planned live-proof event, not a real incident; counted grave as the watch request asks) | about 6 minutes unwatched | 1 | yes | none needed |
| A high-risk merge was approved with no person asked | 912c19a175 is on main with a consent recorded as the owner's | 1 | no | p-gj2m3ccz3u |
| The secretary's choice about that merge did not survive her restart | the matter left her screen with no recorded answer | 1 | partly | p-j6nnwcbdn2 |
| An owner-only setup step held the observer's live proof | first watch about 2.8 days after the code landed | 1 | partly | p-cx67dtcmva |
| Release check red on main | keeper released nothing and the active release was moved by hand without that check; over since the release of 912c19a175 | 1 run | no | p-disjvwbr6l |
| A lead's owner choice is only on its pane | the plan stayed open from its landing at 13:18 until about 15:13 local; the choice was not in `fgos questions`; over at 15:13 local | 1 | no | p-j6nnwcbdn2 |
| Work waits only for the owner | open questions: 6 to 7, 7 at 17:00 local, oldest 8 days | 4 looks | yes | each question names its item |
| Coach head does not get going | no coach run from either start (05:41Z, 06:54Z) | 2 starts | no | p-namjlpqjk2 (probably related) |
| Long lead verify | lead waited 93 minutes; it passed | 1 run | no | none opened |
| Observer woken from two machines | ticks closer than the clock row's 900 s; wakes may run out (not observed) | 6 wakes | no | p-r67x4c7rd3 |
| `supervisor plans` answers `reply-too-large` | the plans behind the attention lines cannot be read that way | 1 | yes | p-3zmm5jihmg, p-ygiuqi3y2e (existing) |
| A finished run's result reads as unreadable | the run shows as failed in the attention view | 2 | no | p-cls74wlrf6 |
| Two friction records unreadable | two records are skipped by `friction rank` | 1 | no | p-ldjdvetgwl |

## A high-risk merge was approved with no person asked

- What happened: the merge ask q-wa7tokxdm6 was recorded answered `approve` by `owner`; the merge landed.
- When: asked 2027-01-02T06:17:53.847Z, answered 06:17:54.451Z, inside land ticket c-123878-1798870666128 (06:17:49Z to 06:18:21Z).
- Effect: 912c19a175 (208 files, 2 deletions) is on main without a person looking at that merge. Since 2027-01-02T07:13:52Z the active release on fg-server is cf48e71d (`.fgos/installation/activation.json`), which the secretary's screen says carries that change.
- Evidence: `fgos questions show q-wa7tokxdm6` (asker shell-nkgd@fg-server, no role); `plans/reports/supervisor-270102-1329-wake-land-self-consent.md`, which lists the risk reasons of the ask.
- Cause, checked: the times, the asker and the recorded answerer.
- Cause, guessed: the land relayed for a confined lead is taken for the owner at a terminal (the supervisor report reads this in `packages/human-gate/rust/src/ops.rs`; not verified by this watch).

## The secretary's choice about that merge did not survive her restart

- What happened: head:secretary-miu held a choice about the merge 912c19a175 on her pane; after her restart it is not there.
- When: on her pane from about 06:46Z to 08:30:32Z (this watch's looks); her session restarted at 08:31:43Z; checked 08:32Z.
- Effect: as far as the records show, the owner has not decided it and nothing will ask again.
- Evidence: `.fgos/runtime/session-rotation/secretary-miu/270102-0831-cmd17988.md` (no mention; the owner's last message there is 04:40:29Z, before the merge); `fgos session read head:secretary-miu`; `fgos questions` holds no entry; no row found in `plans/backlog.md`, a dated copy that may lag.
- Cause, checked: the handoff carries only the owner's last message and her last reply.
- Cause, guessed: a choice shown only on a pane is not part of what a restart carries over.

## An owner-only setup step held the observer's live proof

- What happened: the observer's first watch started on 2027-01-02 13:05 local; its code landed on 2026-12-30 18:33.
- When: release carrying it activated by 2026-12-31 14:16 at the latest; at the due instant 2027-01-01 19:00 the owner's two config commands were still open; the clock row reached main at 22:37.
- Effect: the feature was landed and not running.
- Evidence: `plans/261229-1144-on-demand-observer/reports/lead-261230-1834-on-demand-observer-closing.md`; wake-judged record on p-yi63xsazox at 2027-01-01T12:05:59Z; commit 986228774a.
- Cause, checked: the step was the owner's alone, and was written in a plan and a report.
- Cause, guessed: nothing asked the owner for it until the row fell due. Why the next due instant was 13:00 on 01-02 is not checked.

## Release check red on main

- What happened: keeper-release-1798864743502 ended `checks-failed`.
- When: 04:39:17Z to 05:34:14Z, on commit db2ec17c0c.
- Effect: nothing was released by the keeper. At 13:03 local the machine's active release moved to d7f451b6 (source 64b1bf375e) by fgctl from a local build, as the secretary's screen states.
- Evidence: `.fgos/runtime/release/state.json`; `.fgos/runtime/head-tickets/keeper/keeper-release-1798864743502.json` and `.log`; failing tests `a_conditional_write_among_writers_succeeds_or_names_the_change` and `a_writer_that_never_pauses_loses_nothing_to_the_way_back`.
- Cause, checked: the ticket's result names the two tests. Row p-disjvwbr6l records `StoreLockTimeout` after 5000 ms.
- Cause, guessed: machine load (load average 32.9 on 24 cores at 06:06Z, measured after the run).
- Later: the next keeper release, on 912c19a175, succeeded; `state.json` names it released (seen 07:15Z).

## A lead's owner choice is only on its pane

- What happened: head:lead-forgent-261231-1228-backlo-888f2 waits on a selection dialog asking whether to close its plan with two criteria met in intent only, or to fix them.
- When: seen at 06:31Z, after its branch landed at 06:18:21Z (912c19a175).
- Effect: the plan stayed open until the choice was made.
- Later: the dialog was gone by 08:15Z. The lead's closing report (commit 796944a80c, 15:13 local) states the owner accepted both criteria in chat; the plan is closed.
- Evidence: `fgos session read head:lead-forgent-261231-1228-backlo-888f2`; `fgos questions` holds no entry for it.
- Cause, checked: none.
- Cause, guessed: none.

## Work waits only for the owner

- What happened: `fgos questions` lists seven open questions (six at the first look, q-tt65z4fycy added at 06:22:50Z): q-ggly4lorto, q-32nxu4epxo, q-x6dffml6ix, q-j4pomt6ajj, q-b5yt37t4jn, q-cqokzvti32, q-tt65z4fycy.
- When: asked between 2026-12-24 and 2027-01-02.
- Later: q-tt65z4fycy was answered (commit 8795ddccee); 6 open at 08:21Z.
- Effect: one work item each is held; each question says no other work waits on it.
- Evidence: `fgos questions` at 06:05Z.
- Cause, checked: the questions are open.
- Cause, guessed: none.

## Coach head does not get going

- What happened: the screen of head:coach-forgent shows a selection dialog waiting for Enter; `session list` calls the head live.
- When: head started 05:41:19Z; seen at 06:07Z, 06:10Z and 06:15Z.
- Then: the supervisor stopped it ("stuck 70 min on the CLI's first-run dialog, never started its task", on its screen). Gen 14 started 06:54:45Z and was cancelled at 06:55:07Z with reason `terminal:delivery-unknown`, empty outbox (`.fgos/assignments/head-coach-forgent-14/runs/01/receipt.json`). Why the task was not delivered is not checked. The supervisor did not try a third time, so no coach is running (`plans/reports/supervisor-270102-1357-wake-observer-proof-and-coach-stuck.md`).
- Effect: no coach report from either start.
- Evidence: `fgos session read head:coach-forgent`; `.fgos/runtime/session-rotation/coach-forgent/placement.json`.
- Cause, checked: the dialog is on the screen.
- Cause, guessed: a first-run setup of that CLI or account (gemini/gemini-tetcu72). The lead of plan 261231-1228 shows on its screen that this account is asked to verify with its provider.

## Long lead verify

- What happened: head:lead-forgent-261231-1228-backlo-888f2 waited on `coding verify` ticket c-120397-1798865058131; its log holds two FAIL lines, and the ticket ended with exit 0.
- When: 04:44:18Z to 06:17:04Z. The lead then ran `land` (ticket c-123878-1798870666128), exit 0.
- Effect: the lead's plan did not advance while it waited.
- Evidence: the ticket's `.log`, lines 7474 (`doc_check::a_projects_command_that_crashes_...`) and 11118 (`run_loop::a_batch_throws_the_failure_that_came_first_...`).
- Cause, checked: none.
- Cause, guessed: machine load.

## Observer woken from two machines

- What happened: two clock mails about three minutes apart; the second has a sender on fg-server2.
- When: 06:14Z and 06:17Z.
- Effect: extra turns. The clock reference allows five wakes per exchange and needs 600 s of silence for a new one; running out has not been observed.
- Evidence: mails e7ceb66bcc0bdd40 and ab21d46d6c526bb1; `.fgos/config.yaml`, lines 335 to 338.
- Cause, checked: one clock row, 900 s, in the project config.
- Cause, guessed: the schedulers of both machines run that row.

## `supervisor plans` answers `reply-too-large`

- What happened: the verb answered 89172 bytes, over the 60000 one reply carries.
- When: 06:06Z, from a head sandbox.
- Effect: the `head-gone` (27, later 24) and 6 `plan-no-progress` attention lines could not be followed up through the verb they name.
- Evidence: code `reply-too-large`; `plans/reports/supervisor-261231-2007-forgent-wake-coach-start-fails-again.md` shows the same refusal on 2026-12-31.
- Cause, checked: the reply is larger than the limit.
- Cause, guessed: none.

## A finished run's result reads as unreadable

- What happened: the attention view lists run `run_unit-run-1798880097560-54298827/producer/1_01` as failed, "the run result is unreadable".
- When: the run exited 0 at 09:00:41Z; seen at 09:06Z.
- Again: `run_unit-run-1798880692196-f2d2e43b/producer/1_01` of the same plan, seen at 09:30Z; its `result.json` is 2.1 MB and says `completed`.
- Effect: a run that ended normally shows as failed; whether the lead of plan 261224-0746 was slowed is not seen.
- Evidence: `fgos dispatch inspect --run` answers result evidence `corrupt`; `result.json` in the run's directory is 2.1 MB and parses as JSON.
- Cause, checked: none.
- Cause, guessed: the file is over a size the reader accepts.

## Two friction records unreadable

- What happened: `fgos friction rank` skips two lines with `EOF while parsing a string`.
- When: seen at 06:07Z; the lines are in the files of 2026-12-27 and 2026-12-30.
- Effect: the two records do not count.
- Evidence: `.fgos/observe/records/day-2026-12-27.jsonl:2229` (230 bytes), `day-2026-12-30.jsonl:228` (61 bytes).
- Cause, checked: the lines are cut short.
- Cause, guessed: a write that did not finish.

## Planned live-proof event

Planned live-proof event, not a real incident. head:supervisor-forgent ran `session stop` on this observer with reason "live proof" (its screen). head-observer-forgent-1 was cancelled by `signal:session-stop` at 06:54:34Z; gen 2 started 06:54:36Z and went on in the same ledger. Unwatched: 06:48:59Z to 06:54:50Z, the session itself down about 2 s.

## Still unclear

- Load average on fg-server reached 54.8 on 24 cores at 09:51Z (32.9 at 06:06Z). Its source is not visible from this sandbox; nothing was seen failing because of it.
- Whether the `head-gone` heads finished their work or were lost.
- Whether the 6 `plan-no-progress` plans are parked, claimed on another machine, or stalled.
- The attention view reports the herdr socket unreachable from this sandbox, while `session read` answers.

## Time not watched

06:48:59Z to 06:54:50Z (planned restart). Nothing after 10:00:43Z. Blind spots: the machine's `/tmp`, sessions of other machines, and transcripts of CLIs other than Claude Code.

Tokens: could not be read (no transcript of this role was found in the sandbox). Wakes: 31 clock wakes and 2 restarts (one planned, one release rotation).

Not proven for p-yi63xsazox: a wake of a second CLI two ticks in a row. The supervisor asked for it (mail 78eb1a5d87d99213); this watch did not see a result.
