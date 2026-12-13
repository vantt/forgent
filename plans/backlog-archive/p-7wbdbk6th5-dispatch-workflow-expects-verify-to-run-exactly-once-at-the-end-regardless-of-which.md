---
id: p-7wbdbk6th5
title: Dispatch workflow expects verify to run exactly once, at the end, regardless of which…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Dispatch workflow expects verify to run exactly once, at the end, regardless of which out-of-process agent provider (agy/gemini, codex, pi, claude) the work lands on -- today this is not enforced or even clearly stated, and one provider's real behavior violates it

Observed live during tsk-4bq's own Implement dispatch (2026-08-19, agy/gemini-3.6-flash-medium): the executor re-ran the item's own full `npm test` verify command at least 6 separate times mid-run (distinct background sub-invocations, each a full ~44-110s suite run: task-122, 128, 137, 169, 175, 183 in its own tool-call log), instead of running it once near the end after all edits were complete. This flooded the Monitor tee (already fixed as its own small, separate thing: executor-dispatch-fallback.md's Step B example now filters the tee instead of piping it raw) and wasted real wall-clock time -- roughly 5-6x the actual verify cost for one item.

Root cause is NOT confirmed -- this is the open question this item exists to answer, not something to guess past. Two real, textually-grounded candidates worth checking first (tier A, before assuming a fix is even needed elsewhere):

1. The dispatch prompt template itself may invite this. `src/runner/prompt-templates/worker-prompt-skill-pointer.txt`'s own "Expected proof" section reads: "Your work is judged only by this verify command, which the runner runs itself after you finish (your own report is never trusted on its own)." This frames verify as something the RUNNER checks, not something the worker must run itself -- yet `.agents/skills/_shared/coding-worker-contract.md`'s Layer 2 rule 2 says the opposite to the worker reading the skill-pointer chain: "Verify is a real shell command, run before you claim done... Run it yourself." These two texts are not strictly contradictory (both can run it), but neither explicitly says "run it exactly once, near the end, after every edit is already made" -- leaving room for a provider to interpret "the runner will check anyway" as license to self-check repeatedly and cheaply-but-often instead of once-and-confidently.

2. It may simply be how this specific provider/model (agy wrapping gemini-3.6-flash-medium) naturally works when given no explicit cadence instruction -- re-verifying after every small edit is a normal, even reasonable, agentic habit absent a stated constraint against it.

What "consistent regardless of provider" should mean here: the coding-worker-contract (or the prompt template, or both -- this item's own job is to figure out which, with real evidence, not guess) should state a provider-agnostic verify-cadence rule explicit enough that any out-of-process executor (agy, codex, pi, claude, or a future one) is equally likely to follow it -- run the real verify command once, when you believe you are actually done, not as a per-edit habit. Whether that requires a text change to the shared contract, the prompt template, both, or is provider behavior outside this repo's control to shape at all, is exactly what discovery/planning on this item needs to determine with real evidence (e.g. a second live dispatch, prompt text A/B, or reading how the other already-proven executors -- pi/tsk-47r, claude/tsk-1dsr -- behaved on this same axis in their own past proof-test transcripts, cited in coding-worker-contract.md's own "Live proof-test finding" sections).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ky
old status: blocked
kind: bug
deps: none
refs: none
