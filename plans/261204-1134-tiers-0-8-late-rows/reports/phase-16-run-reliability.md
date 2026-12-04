# Unit-run reliability diagnosis

Phase 16; read-only investigation at source `7dccba08e1f7cfe13646dce66728046e53ed0a3f`.
Evidence cutoff: **2026-12-04T16:05:10.683Z**. No code, configuration, account state, release activation or Work state changed. No live units were launched: the retained captures already distinguish the stops, and this confined worker cannot read the private account inventory. This report is the only workspace write.

## Verdict

The failures are not one regression:

- Gemini actually exhausted **tetnu** and **mucdong**, not the owner's working **tetcu72** account. December 4 binds skipped both quarantined pools before launching anything. Re-login quarantine recovery (phase 13) is useful but **not the whole cause**.
- DeepSeek's earlier per-token-delta fix is present in the observed behavior. One December 4 run stopped after **10,514,115 counted stdout bytes**, although its raw stdout was 28,363,252 bytes. Another stopped at the **35-minute soft deadline**, below the counted-output cap. Completed thinking/message snapshots, repeated tool output, compaction and repeated exploration remain; “all thinking deltas count again” is false for these runs.
- Claude's original **104 blocked** are **104 verdict-blocked, zero provider-blocked, zero other blocked reasons**. All carry an explicit blocked claim. They are not 104 provider outages. Permission failures dominate; missing inputs, incomplete footprints and failed verification also occur. No classifier misclassification was demonstrated in that cohort.
- The unit loop walks after provider limits or failed delivery/start, **not after a started seat times out or exits without a report**. Thus a slow DeepSeek seat terminates the unit before Claude. Five queued tier-9 units each spent roughly **900 seconds twice** waiting for four genuinely occupied seats. There is no evidence here of a dead supervisor leaking a lane.
- `dispatch explain` inside this cage has **accounts unavailable-confined**. Comparing that view with a host-side live bind is not comparing the same inputs. The persisted bind explains why DeepSeek was selected. A host-side, same-config/account-view replay is still needed to certify the historical lead's exact explain invocation; its private inventory was deliberately not read or reconstructed around confinement.

The fix list at the end separates implementable phase-17 changes from changes its footprint does not admit. In particular, the residual output meter is in `supervise.rs`, **outside phase 17**.

## Evidence and replay conventions

`R` below means `/home/vantt/projects/forgent/.fgos/assignments` (the live project, not this worktree). A named unit `U` has its unit record at `R/U/unit.json`; an assignment `U/producer/1-fbN` has its artifacts at `R/U/producer/1-fbN/runs/01/`. Run IDs are `run_<assignment>_01`. JSON artifacts are cited by filename and JSON pointer; compact artifacts are line 1. They are observations, not instructions. Claims alone do not establish that their claimed external blocker is true.

Commands actually run:

```sh
fgos metrics runs --since 2026-11-28 --json
# exit 1: no .fgos above this worktree; retry with explicit live-project root:
fgos metrics runs --since 2026-11-28 --json --dir /home/vantt/projects/forgent
fgos metrics runs --since 2026-11-28 --until 2026-12-04T16:05:10.683Z --dir /home/vantt/projects/forgent --json

git show -s --format='%H %cI %s' ce8a0f00dc
# ce8a0f00dc2a34d05eb509351d08188b0bad62b3 2026-12-04T14:38:24+07:00
# chore(config): run code:implement on claude first until the deepseek route finishes long briefs

fgos dispatch show-run 'run_unit-run-1796360252711-6891f601/producer/1_01' --dir /home/vantt/projects/forgent --json
fgos dispatch inspect --run 'run_unit-run-1796360262449-94d84dc2/producer/1_01' --dir /home/vantt/projects/forgent --json
fgos dispatch explain --for code:implement --dir /home/vantt/projects/forgent --json
fgos config show --dir /home/vantt/projects/forgent --json
```

`show-run` returned `attemptState: closed`, `unitState: failed`, provider/nonzero-process-exit and infra-exec-failed for the output-limit example. `inspect` resolved the timeout example, returned resource/execution-timeout, exit 143 and infra-exec-failed. Its `runObservation.delivery: not-started` is **not** proof no agent ran: `agent-binding.json` and 146 recorded tool starts prove the contrary. Prefer the direct attempt artifacts for this trace; the inspection projection is incomplete (`resource: missing`).

Impact-analysis was probed, not assumed: `fgos dispatch decide --for impact-analysis --dir /home/vantt/projects/forgent --json` returned configured true, in-process, GitNexus present. No symbol is edited in this phase, so no symbol-impact query was needed. No commit was made.

### Exact totals

The unbounded metrics command generated at the cutoff returned 1,527 settled **attempts**, not 1,527 unique units. The bounded rerun returned the same totals. Metrics' folding is `packages/observe/rust/src/metrics_cli/runs.rs:110-131`; record discovery/time selection is `packages/run-result/rust/src/lib.rs:420-580` (settlement time, not unit creation time). Overall: ok 626, exec_failed 444, inconclusive 54, blocked 142, policy_refused 9, provider_limited 252, verdict_fail 0, unclassified 0. Overall ok rate **41.0%**.

| Executor | Attempts | ok | exec_failed | inconclusive | blocked | policy_refused | provider_limited |
|---|---:|---:|---:|---:|---:|---:|---:|
| claude | 673 | 490 | 25 | 28 | 121 | 9 | 0 |
| deepseek | 379 | 90 | 233 | 20 | 0 | 0 | 36 |
| gemini | 424 | 33 | 150 | 6 | 19 | 0 | 216 |
| glm | 34 | 0 | 34 | 0 | 0 | 0 | 0 |
| openai | 17 | 13 | 2 | 0 | 2 | 0 | 0 |

Split instant is **2026-12-04T07:38:24Z** (the Claude-first commit). “Pre” is strictly before it; “post” includes it. These are all-capability counts; changing only code:implement does not isolate other capabilities.

| Executor / period | Attempts | ok | exec_failed | inconclusive | blocked | policy_refused | provider_limited |
|---|---:|---:|---:|---:|---:|---:|---:|
| claude pre | 578 | 416 | 24 | 26 | 104 | 8 | 0 |
| claude post | 95 | 74 | 1 | 2 | 17 | 1 | 0 |
| deepseek pre | 364 | 89 | 229 | 16 | 0 | 0 | 30 |
| deepseek post | 15 | 1 | 4 | 4 | 0 | 0 | 6 |
| gemini pre | 424 | 33 | 150 | 6 | 19 | 0 | 216 |
| gemini post | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| glm pre | 28 | 0 | 28 | 0 | 0 | 0 | 0 |
| glm post | 6 | 0 | 6 | 0 | 0 | 0 | 0 |
| openai pre | 17 | 13 | 2 | 0 | 2 | 0 | 0 |
| openai post | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Claude's original 574 was an earlier moving-window reading, not today's pre-change total. Its original 104 blocked is exactly reproducible in the pre-change cohort. Do not silently use 121 as the denominator for the original question.

For code:implement specifically: pre Claude 361 ok / 462 attempts, DeepSeek 65/204, Gemini 27/173, GLM 0/1, OpenAI 11/12. Post Claude 74/86, DeepSeek 0/4; no Gemini or GLM attempts. The post-change DeepSeek attempts include units created earlier that settled later; this split is not a claim that the changed policy newly chose them. Post DeepSeek's remaining eleven attempts are five code:test (one ok, four inconclusive) and six review provider limits; post GLM's six are review lease refusals.

### Reproduce the counts and enumerate their run IDs

Run this read-only script from any directory. It emits each cohort's reason/code/stop counts, per-capability counts, all Claude blocked IDs and blockers, all Gemini failure account choices, and GLM failure IDs. It checks the frozen denominator against metrics. It never reads credential files or creates files. This corpus consists of v3 results with recorded outcomes; the assertions guard that assumption instead of pretending this script is a replacement for the owning classifier.

```sh
python3 - <<'PY'
from pathlib import Path
from collections import Counter, defaultdict
import json
R = Path('/home/vantt/projects/forgent/.fgos/assignments')
START, SPLIT, END = '2026-11-28', '2026-12-04T07:38:24Z', '2026-12-04T16:05:10.683Z'
# Compare canonical UTC timestamps; milliseconds are optional on SPLIT.
from datetime import datetime
def instant(s): return datetime.fromisoformat(s.replace('Z', '+00:00'))
split = instant(SPLIT)
cohorts, detail, caps, blocked = (defaultdict(Counter) for _ in range(4))
seen = set()
for p in sorted(R.glob('**/runs/*/result.json')):
    try: d = json.loads(p.read_text())
    except (OSError, ValueError): continue
    ts = d.get('settledAt') or d.get('timestamp', '')
    if not START <= ts <= END: continue
    rid = d['runId']
    assert rid not in seen, rid
    seen.add(rid)
    assert d['contract'] == {'id': 'assignment-run-result', 'version': 3}
    c = d['classification']; o = c['outcome']; f = c.get('failure') or {}
    e = d['executorId']; period = 'pre' if instant(ts) < split else 'post'
    key = (e, period)
    cohorts[key][o['category']] += 1
    stop = (d.get('runnerNote') or {}).get('summary', '')
    detail[key][(o['reason'], f.get('family'), f.get('code'), stop)] += 1
    a = json.loads((p.parents[2] / 'assignment.json').read_text())
    uid = d['assignmentId'].split('/')[0]
    u = json.loads((R / uid / 'unit.json').read_text())
    caps[(e, period, u['unit']['capability'])][o['category']] += 1
    if e == 'claude' and o['category'] == 'blocked':
        claim = d.get('agentClaim') or {}; text = claim.get('blocker', '').lower()
        kind = ('needs-writes' if claim.get('needsWrites') else
                'permission' if any(s in text for s in
                   ['permission', 'denied', 'approval', 'not granted',
                    'read-only file system', 'sandbox']) else 'input-or-verification')
        blocked[period][(o['reason'], kind)] += 1
        print('CLAUDE-BLOCKED', period, kind, rid, claim.get('blocker'))
    if e == 'gemini' and o['category'] not in ('ok',):
        b = a.get('binding') or {}
        print('GEMINI', period, rid, b.get('pool'), b.get('leaseAccount'),
              f, stop)
    if e == 'glm': print('GLM', period, rid, f, stop)
assert len(seen) == 1527, len(seen)
for label, groups in [('COHORT', cohorts), ('DETAIL', detail),
                      ('CAPABILITY', caps), ('CLAUDE-SPLIT', blocked)]:
    for key, counts in sorted(groups.items()): print(label, key, dict(counts))
PY
```

## (a) Gemini: which account, which quarantine, why no bind

All 424 Gemini attempts settled before the route-order commit. The saved assignment bindings select only these two account/pool pairs:

| Binding account | provider-quota | infra-exec-failed | ok | verdict-blocked | inconclusive |
|---|---:|---:|---:|---:|---:|
| gemini/tetnu | 109 | 79 | 31 | 17 | 6 |
| gemini-lite/mucdong | 107 | 71 | 2 | 2 | 0 |

Of the 150 infrastructure failures, **142 are quarantined-account lease conflicts**: 72 tetnu, 70 mucdong. The other eight are seven invalid Gemini 3.8 model invocations and one lane-pool-full refusal. The seven invalid-model runs are `unit-run-1796087944701-1ac1c659`, `1796089247561-cd97a91d`, `1796089252402-37f01364`, `1796089252650-6cf801b6`, `1796089270646-e5a0d2e1`, `1796089274396-8c428222`, `1796095209807-8c7c7004` (all producer/1_01). Their `stderr.log:1` says `invalid model selection`, naming `gemini-3.8-flash-medium` or `gemini-3.8-flash-high`. This is historical, not evidence the present Hydrogen name is wrong. The lane refusal is `run_unit-run-1795922719597-34ba6be9/producer/1_01`.

The latest actual Gemini provider calls before the December 4 wave are:

- `run_unit-run-1796336992607-f113cad7/producer/1_01`, tetnu, selected 2026-12-03T22:29:52.932Z. `stderr.log:1-2`: **Individual quota reached**, `RESOURCE_EXHAUSTED`, code 429, reset in **103h51m37s**. It exited 3 after 8.839 seconds. The audit fault is line **1079** of `/home/vantt/.fgos/runtime/provider-capacity/audit.jsonl`.
- The same unit's `producer/1-fb1_01`, mucdong, selected 22:30:02.382Z; reset in **103h51m28s**. Audit line **1081**. It exited 3 after 7.017 seconds. Both captures have no preserved agy transcript: `steps/finalize-home.json /detail/transcriptPath` is null, with `session-dir-undeclared`; stderr is the direct refusal evidence, not a guessed transcript.

Quarantines still in the account door's state when inspected (only non-secret quarantine fields read):

| Account | quarantinedAt | until | kind / resetKnown | Age at 04:57:33.192Z bind of tier-9 phase 1 |
|---|---|---|---|---|
| gemini/tetnu | 2026-12-03T22:30:01.770Z | 2026-12-08T06:21:38.756Z | temporary / true | 6h27m31.422s |
| gemini-lite/mucdong | 2026-12-03T22:30:09.864Z | 2026-12-08T06:21:37.851Z | temporary / true | 6h27m23.328s |
| gemini/tetcu72 | 2026-11-17T04:49:58.480Z | 2026-11-17T05:19:58.478Z | temporary / true | 17d00h07m34.712s old; **already expired**, not an active quarantine |

Audit lines **1078** and **1080** are the preceding self probes of tetnu and mucdong: direct agy `ok:false`, no detailed signal. No passing probe of tetcu72 appears in the retained audit. The expired tetcu72 entry cannot explain its non-selection; account state can retain accounts no longer present in the declared inventory.

On December 4, `unit-run-1796360252711-6891f601/unit.json /bindings/producer~11/0` records **no Gemini attempt**: both Gemini pools are in `binding.provenance.skipped` with `no-account-available`. Its `accountState.overlay` preserves both future quarantine deadlines, `probeable:false`, `probeFailed:false`; then it binds thehive/thehive. The same is true of the tier-9 phase-2 and queued phase-3 records. The pre/post metrics above count actual attempts, **not** candidates skipped before an attempt exists.

Code: `accounts/state.rs:185-209` keeps active temporary/manual-clear quarantines; `state.rs:792-793` refuses a quarantined named lease. `state.rs:612-618` makes only auth-token/manual-clear or unknown-reset quota candidates probeable; a known future reset is not such a candidate. `packages/seat-binding/rust/src/rank.rs:927-956` distinguishes absent/unusable inventory from no available account. `state.rs:1176-1195` **already clears quota/auth quarantine after all direct stores answer successfully**; the missing recovery is broader fresh-login/other quarantine handling, not “there is no passing-probe clear at all.”

**Phase 13 is only part.** Re-login can change the credential behind an account; the old known-reset quarantine can then be stale, and phase 13 addresses that. But these recorded accounts actually received quota refusals, while the owner's working account is different. Phase 13 cannot provision tetcu72 into a declared pool, prove a different credential should pay, or fix the earlier Gemini 3.8 model names. No instruction to clear still-valid quota evidence or copy credentials is implied.

## (b) DeepSeek and GLM

### DeepSeek: two different stop causes, not a delta regression

The original fix came from implementation `d2b3995062` (2026-12-03T20:44:58+07:00), public-API proof `8674c7c48b`, landed as **789da31df9** for p-3jtwwzchjl and p-ldgg5up76w. Current `packages/run-supervisor/rust/src/supervise.rs:455-542` subtracts complete `message_update` lines whose `assistantMessageEvent.type` ends `_delta`. Its owning proof is `packages/run-supervisor/rust/tests/lanes.rs:486`, `streamed_delta_lines_do_not_stop_a_run_but_real_output_past_the_limit_does`.

| Run (all producer/1_01) | Stop from gate-exit.json | Started / ended UTC | Raw stdout | Excluded delta bytes | Counted stdout | Tools |
|---|---|---|---:|---:|---:|---|
| unit-run-1796360252711-6891f601 | output-limit | 04:57:33.623 / 05:32:29.107 | 28,363,252 | 17,849,137 | **10,514,115** | 138 bash + 29 read; no edit/write |
| unit-run-1796360262449-94d84dc2 | soft-deadline | 04:57:43.072 / 05:32:44.562 | 28,960,545 | 20,120,848 | **8,839,697** | 128 bash + 18 read; no edit/write |
| unit-run-1796357167915-c1e565da | output-limit | see run.json /startedAt | 18,448,581 | 7,953,682 | **10,494,899** | 222 bash + 29 read + **7 edit** |

The envelope limit is **10,485,760** bytes, stdout plus stderr (`envelope.json /launch/maxOutputBytes`). Stderr adds 12, 0 and 12 bytes respectively. Small overshoot is consistent with polling, not a contradictory cap. The tier-8 phase-6 counterexample really did call edit: “all twelve ran with no edit” is not literally true of every related attempt. It does not make their delivery successful; no report was retained for the failed run.

In phase 1 there are 68,109 thinking_delta events (17,726,803 bytes), but they are **not counted**. Counted event bytes include 2,337,736 tool_execution_end, 2,152,146 message_end, 2,021,305 turn_end, 1,301,381 message_start, 1,150,690 tool_execution_update, 784,176 thinking_end, 463,079 agent_end. Thus the residual meter counts repeated copies of completed thinking and tool results, plus system/context framing. The output budget is not yet a count of unique final text/tool output. Extending the existing meter/proof is preferable to increasing a cap blindly, but the owning source is outside phase 17.

The phase-1 stream contains four compactions and repeats the phase file four times, the plan three times. The phase-2 stream contains three compactions, including `Auto-compaction failed: Summarization failed: generation hit the token cap and the summary is incomplete`. Its first completed summary begins `No prior history`. These support **repeated exploration/context churn** as a contributor; they do not prove a threshold in brief length. No controlled short-versus-long experiment was run, and no arbitrary shorter timeout is justified by these observations.

Time bounds: both envelopes carry `idleMs:5400000` (90 minutes), but project `runner.timeoutMs` is **2100000** (35 minutes). An idle timeout longer than the whole attempt cannot win. Worse, any nonempty capture counts as activity (`packages/agent-protocol/rust/src/direct/mod.rs:40-45`), so streamed thinking continually resets silence. The supervisor's order is output cap, soft deadline, then idle (`supervise.rs:1074-1081`). This is **silence detection**, not evidence of useful progress. A new semantic-progress detector would be new mechanism/scope, not a small timeout fix.

The slowest successful DeepSeek attempt in the frozen corpus is **1,738.229 seconds** (`run_unit-run-1795863072777-72769b71/producer/1_01`); another December 4 code:implement success took **1,632.158 seconds** (`1796364671461-74d1eeb2`). Do not choose a 5- or 10-minute give-up bound and call it evidence-based. The existing 35-minute ceiling is real, but failover at that ceiling is missing.

Cause split of DeepSeek's infrastructure failures (pre / post):

| Cause | pre | post |
|---|---:|---:|
| output-limit runner note, nonzero-process-exit | 96 | 1 |
| no-report | 88 | 1 |
| execution-timeout | 18 | 2 |
| lane-pool-full before start | 17 | 0 |
| other nonzero exit with Settled note | 5 | 0 |
| gate-lost | 2 | 0 |
| start-refused:no-envelope | 1 | 0 |
| terminal:delivery-unknown | 1 | 0 |
| OpenRouter quarantined lease | 1 | 0 |
| **Total** | **229** | **4** |

Also pre/post: quota 30/6, inconclusive 16/4, ok 89/1. Do not call all 233 infrastructure failures long-brief timeouts. Some OpenRouter errors are real **402 credit refusals**: `unit-run-1796336992607-f113cad7/producer/1-fb2/runs/01/stdout.log` contains auto_retry_start/auto_retry_end errors asking for up to 907766 tokens with only 41096 affordable. The fixture/model budget and actual credit are different questions from thehive exploration.

### GLM: 0/28 was mostly never-started, not 28 model failures

Pre: **27 provider-capacity-lease-conflict** refusals, all `openrouter/openrouter` quarantined, plus **one infra-no-report**. Post: six more identical OpenRouter lease refusals, zero successes. Example refusal: `run_unit-run-1796211936673-d867a776/producer/1-fb3_01`, runner note `provider capacity refused for "openrouter": provider-capacity.lease-conflict (account "openrouter/openrouter" is quarantined)`; `result.json /classification/failure/code` agrees. The replay script enumerates all 33 refusal IDs.

The one actually running GLM attempt is `run_unit-run-1796170123253-5662385f/producer/1_01`, thehive/zai-org/glm-5.3-flash. It exits **0**, `gate-exit.json` says stoppedBy agent, no changed files and no report; stdout ends with `compaction_end` reporting **Auto-compaction failed: Turn prefix summarization failed: generation hit the token cap and the summary is incomplete**, then `agent_settled`. This is loss of a deliverable, not a fabricated quota refusal. Its saved session is 834,448 bytes (`steps/finalize-home.json`); it made 162 tool calls. That specific no-report path should be eligible for safe no-write failover, rather than top-up being proposed as its fix.

## (c) Claude's 104 blocked: classifier versus actual work

| Reason / cohort | pre (original 104) | post | total |
|---|---:|---:|---:|
| provider-blocked | 0 | 0 | 0 |
| verdict-blocked | **104** | 17 | **121** |
| any other blocked reason | 0 | 0 | 0 |

All 121 have `agentClaim.status: blocked`. At the classifier boundary they are **correctly preserved refusals**, not an invented provider-blocked category. At the work-delivery boundary a correct refusal can still be a real failure: the review or change did not finish. These two judgments are not mutually exclusive.

A reproducible textual triage of the blocked claims (needsWrites takes precedence, then the explicit permission keywords in the replay script) gives:

| Claim evidence bucket | pre | post | Interpretation |
|---|---:|---:|---|
| permissions/sandbox/approval denial | **74** | 15 | Unit could not do its task with supplied permissions; correctly refuses instead of claiming success |
| explicit needsWrites | **23** | 1 | Footprint excludes a required caller/test/contract; refuses rather than writing outside it |
| other missing input / dependency / verification | **7** | 1 | Blocker needs task-specific confirmation; not a provider outage |

This is a count of **reported** causes, not 121 independently re-proven external root causes. In particular, “no demonstrated misclassification” does not certify every claim's account of its environment. A mechanical classifier cannot determine whether a missing input truly was required. Relabeling all these claims as pass or provider-limit would destroy correct refusal evidence.

Concrete checks:

- Real harness failure and correct refusal: `run_unit-run-1796366054971-88b5ee9c/producer/1-fb2_01` (pre). `protected/session/-home-vantt-projects-forgent/717dc85c-ca7f-4e83-a78e-98131a83369b.jsonl:38,41,42` records actual tool results **This command requires approval**, not merely the worker's claim. The attempted fgos read verbs were denied. Across capabilities there are **43 pre + 9 post** blocked review attempts; periodic review permission is recurring, not 52 distinct provider outages. This is additional evidence for p-vxklimatrs beyond its old Gemini symptom.
- Correct missing-input/dependency refusal: `run_unit-run-1795846476180-8b665e5c/producer/1_01`. Its claim names missing watcher.mainCommits/noteShareMax/perHourMax schema entries; saved transcript `protected/session/-home-vantt-projects-forgent-worktrees-261125-1558-watcher-counts-main-commits-by-kind-p04c/ed664fa9-88cf-434d-8b08-854eab67a351.jsonl:44` shows the searched references only in the plans. It did not pretend to have edited nonexistent schema entries.
- Concrete incomplete footprint: `run_unit-run-1796367656401-c96c92bc/producer/1_01` says the changed hooks require the recorded golden `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json`, outside its scope; 12 tests passed, two golden comparisons failed. The following `run_unit-run-1796367988514-95a6f865/producer/1_01` then names the remaining out-of-scope contract `packages/distribution/contracts/agent-hooks.v1.json`. This is a planning/footprint issue, not a reason to weaken the tests or classifier.

Classifier lines:

- `packages/execution/rust/src/run_result/writer.rs:78` gives timeouts resource/execution-timeout, before assessment; `writer.rs:138,145` maps explicit blocked claims to blocked verdicts on a completed execution.
- `packages/run-result/rust/src/lib.rs:147-149` puts provider/blocked into blocked/provider-blocked, before failed-execution rules.
- `lib.rs:168-174` puts failed/cancelled/completion-unknown executions with provider/resource/unknown family into infrastructure.
- `lib.rs:185` maps verdict blocked to blocked/verdict-blocked; `lib.rs:189` is the inconclusive/other-verdict fallback. Inconclusive remains separate (26 pre + 2 post Claude), not one of the 104.
- `packages/execution/rust/src/run_result/reader.rs:886-887` also preserves an explicit blocked claim in the legacy interpretation.

A separate **prospective classification problem**, not evidence about the original 104: p-vub24ygqlv's source fix landed as **92a43ab255** (implementation **f4542d3bb4**). `packages/execution/engine/src/steps/settle_attempt.rs:164-171` now maps **output-limit** to adapter_outcome blocked with cause output-limit, on the assumption another candidate cannot help. That is a machine resource limit, not a question a person must answer. It feeds the provider-blocked rule above. The sampled live December 4 result still says nonzero-process-exit/infra with an output-limit note; source behavior and historical release behavior must not be conflated. Correcting the writer-side mapping requires `steps/settle_attempt.rs` and its owning settlement test, outside phase 17. Do not change a read classifier alone and make stored v3 outcome caches contradict their classification.

## (d) Failover, lane occupancy, and explain

### One full December 4 trace

`unit-run-1796360262449-94d84dc2` (tier-9 phase 2):

1. Bound **04:57:42.783Z** to DeepSeek, invocation pi-cli-bwrap, pool thehive, leaseAccount thehive. Its unit prefer is Gemini; the frozen capability order is Gemini, DeepSeek, GLM, Claude. Both Gemini pools are skipped `no-account-available`; OpenRouter is also unavailable. No preceding Gemini run exists for this unit.
2. `run.json /startedAt` **04:57:43.072Z**; `agent-binding.json /at` **04:57:44.674Z**. Envelope `launch.maxOutputBytes:10485760`, `deadlines.idleMs:5400000`, lane ceiling 4/wait 900000. The timeout in effective-execution-contract is **2100000**.
3. Read/explored, made **146 tools**, no edit/write. Transcript retention reports **2,064,134 bytes**. Raw stdout 28,960,545; counted stdout 8,839,697, so output cap did not decide this run.
4. `gate-exit.json:1` records **soft-deadline**, exit 143, **05:32:44.562Z**. Duration from startedAt is **2101.490 s**, including launch/stop overhead; unit binding `durationMs` is **2102490**. No idle stop occurred.
5. Result is resource/execution-timeout, infra-exec-failed. Its unit.json has **one** binding/attempt and settles execution-failure at **05:32:45.562Z**. **Claude was never tried.** `packages/execution/engine/src/unit_run/run.rs:1540-1559` returns Done unless provider-limit, brief-not-delivered or not-started. The earlier start-failure fallback fix does not cover a seat that actually started and later timed out.

By contrast `unit-run-1796336992607-f113cad7` did walk: Gemini tetnu quota -> Gemini-lite mucdong quota -> DeepSeek OpenRouter quota -> Claude blocked (permission). The provider-limit walk exists; the timeout/no-report walk is what is missing. `unit_run/provider_limit.rs:199-257` already guards writing seats against retry over partial writes and pinned accounts before walking. Reuse those safeguards for any extended eligible-failure path. `packages/execution/rust/src/outcome/mod.rs:78-87,111-114` treats errors as rebindable **on resume**, which is not automatic same-run failover.

### Why five units were refused twice

At **05:12:44Z**, agent-binding / gate-exit intervals establish exactly four live workers:

| Occupant | Agent bound UTC | End UTC | Stop |
|---|---|---|---|
| unit-run-1796360252711-6891f601/producer/1 | 04:57:35.013 | 05:32:29.107 | output-limit |
| unit-run-1796360262449-94d84dc2/producer/1 | 04:57:44.674 | 05:32:44.562 | soft-deadline |
| unit-run-1796360262995-45695ba5/producer/1 | 04:57:45.239 | 05:32:45.102 | soft-deadline |
| unit-run-1796360263301-c25e4ae9/producer/1 | 05:07:38.235 | 05:42:38.172 | soft-deadline |

These are still running/stalled in useful-work terms, not units that have already exited. `lanes.rs:1-7,55-66` holds a kernel lock until supervisor exit; `lanes.rs:118-135` waits until deadline. `supervise.rs:685-705` takes the lane before launch and refuses `lane-pool-full` after the wait. `core/config-standard/workerSlots.yaml:6,8` sets 4 and 900. `controller/launch.rs:488-490` includes lane wait in deadlines, and `supervise.rs:682-685` subtracts unused wait; the earlier wait-budget fix is present, not a fresh reason to add 900 seconds to an already running worker.

The five tier-9 units below each have producer/1 **and producer/1-fb1**, no stdout and start-refused:lane-pool-full:

| Unit | First durationMs | Retry durationMs |
|---|---:|---:|
| unit-run-1796360262676-4a466b18 | 902059 | 907480 |
| unit-run-1796360263550-f86f7da5 | 901841 | 906511 |
| unit-run-1796360264227-a5358dbe | 901313 | 905343 |
| unit-run-1796360264645-edc8eea3 | 901723 | 904854 |
| unit-run-1796360264860-6b501e5d | 901369 | 904674 |

Their saved attempts mark `briefNotDelivered:true`. The generic lost-brief retry returns to the same candidate (`provider_limit.rs:158-169,229-231`, MAX_BRIEF_RETRIES at line 23), so a second attempt waits on the **same machine-wide pool**, not on fresh provider capacity. Run-loop receipt handling is `run.rs:1978-2004`. Distinguish machine pool saturation from a briefly lost delivery; rotating executor cannot create a fifth seat. The evidence does **not** justify increasing ceiling, deleting lane files, or killing other sessions. Nor does it prove stale-lock leakage.

### Resolve the route-walk disagreement without comparing unequal views

The saved tier-9 bindings contain:

- frozen capability prefer **Gemini -> DeepSeek -> GLM -> Claude**;
- `bindingInput.ask.unitPrefer:[gemini]`, no hard account pin;
- both Gemini pools skipped **no-account-available**, thehive selected, OpenRouter skipped;
- `accountViewDigest: sha256:a57fc9063702c32f3e431c7bdc4391855f29f32d34b265d4fe967658c885f3cd` and `configDigest: sha256:ab4cc5966d1cc09beec97e908de599afbb19b88a39e814b8d8479c32aca50139`.

Today's confined explain command returns Claude first (the later commit), then Gemini, with DeepSeek/thehive and OpenRouter **pool-unusable: pool has no account**, and empty account lists. `fgos config show ...` explicitly returns **accounts: unavailable-confined**; the environment has `FGOS_CONFINED=1`. This explains why this worker's explain cannot validate the host's walk. It is not evidence that thehive had no account when the saved unit obtained a lease.

This boundary is deliberate: `packages/config/rust/src/machine.rs:229-240` does not open accounts.yaml for a confined session. A host run loads live inventory into its snapshot for binding, but strips it from persisted config snapshots (`packages/execution/engine/src/unit_run/start.rs:381-407`; `packages/execution/rust/src/runner_config/snapshot.rs:38`). State's leftover tetcu72 key is **not** proof tetcu72 is declared and usable in that inventory.

Prior fixes are **02ca6600fc** (explain over live lease overlay/account_view) and **f2845ee0e9** (one account readiness rule), both before this wave. Current callers share `with_lease_overlay` (`apps/fgos/src/wiring/unit_run_host/accounts.rs:59-76`); explain calls it at `apps/fgos/src/wiring/dispatch_decide.rs:614-623`. Candidate readiness is one rule in `packages/seat-binding/rust/src/rank.rs:918-956`. p-2gucjbaqev's old mismatch must not be declared recurrent merely because a confined explain lists fewer usable pools. p-n7k252st2o's refresh-ahead unexpected-shape is also **not** the failure recorded in these December 4 examples.

**Remaining evidential boundary:** no same-time host explain artifact carrying the historical lead's account view is available in these records. Confirming its exact reported invocation needs a host-side read/replay, not a sandbox escape or fake account list. The report resolves the saved live choice and the reproducible confined-explain discrepancy; it does not claim an unobserved host replay passed.

## Reproduce the capture, timing, quarantine and lane checks

The following commands were used in equivalent read-only Python passes. This consolidated rerun emits the event byte accounting, tools, compaction error text, saved transcript sizes, timing and per-unit attempt chain, then the four occupied seats. Audit lines are read as metadata only. No login stores are opened.

```sh
python3 - <<'PY'
from pathlib import Path
from collections import Counter
from datetime import datetime
import json
R = Path('/home/vantt/projects/forgent/.fgos/assignments')
def read(p): return json.loads(p.read_text())
def t(s): return datetime.fromisoformat(s.replace('Z', '+00:00'))
units = ['unit-run-1796360252711-6891f601', 'unit-run-1796360262449-94d84dc2',
         'unit-run-1796357167915-c1e565da', 'unit-run-1796170123253-5662385f',
         'unit-run-1796336992607-f113cad7', 'unit-run-1796360262676-4a466b18',
         'unit-run-1796360263550-f86f7da5', 'unit-run-1796360264227-a5358dbe',
         'unit-run-1796360264645-edc8eea3', 'unit-run-1796360264860-6b501e5d']
for uid in units:
    u = read(R / uid / 'unit.json')
    print('UNIT', uid, u['unit'].get('capability'), u['settlement'])
    print('CHAIN', [(a['assignmentId'], a.get('durationMs'), a.get('outcome'),
                     a.get('briefNotDelivered'))
                    for chain in u['bindings'].values() for a in chain])
    for p in sorted((R / uid).glob('producer/*/runs/*')):
        if not (p / 'result.json').exists(): continue
        d = read(p / 'result.json'); run = read(p / 'run.json')
        print('RUN', d['runId'], run.get('startedAt'), run.get('settledAt'),
              d['classification'], d.get('runnerNote'))
        for name in ['gate-exit.json', 'steps/finalize-home.json']:
            if (p / name).exists():
                try: v = read(p / name)
                except ValueError:
                    print(name, 'empty/unparseable (possible pre-launch refusal)')
                    continue
                if name.startswith('steps/'):
                    v = {k:v.get('detail', {}).get(k) for k in ['transcriptPath', 'homeLayout']}
                    # homeLayout is metadata, never contents of auth files.
                print(name, v)
        events, sizes, tools = Counter(), Counter(), Counter()
        total = excluded = 0
        if not (p / 'stdout.log').exists(): continue
        for line in (p / 'stdout.log').open('rb'):
            total += len(line)
            try: ev = json.loads(line)
            except ValueError: continue
            sub = (ev.get('assistantMessageEvent') or {}).get('type', '')
            key = (ev.get('type'), sub); events[key] += 1; sizes[key] += len(line)
            if line.startswith(b'{"type":"message_update"') and sub.endswith('_delta'):
                excluded += len(line)
            if ev.get('type') == 'tool_execution_start': tools[ev.get('toolName')] += 1
            if ev.get('type') == 'compaction_end':
                print('COMPACTION', ev.get('errorMessage') or
                      str((ev.get('result') or {}).get('summary', ''))[:90])
        print('BYTES', total, 'excluded', excluded, 'counted', total-excluded,
              'stderr', (p/'stderr.log').stat().st_size, 'TOOLS', tools)
        print('EVENTS', events, 'EVENT-BYTES', sizes)
for p in R.glob('**/runs/*/agent-binding.json'):
    try:
        a = read(p); g = read(p.parent/'gate-exit.json')
        if t(a['at']) <= t('2026-12-04T05:12:44Z') < t(g['exitedAt']):
            print('OCCUPANT', read(p.parent/'result.json')['runId'], a['at'], g['exitedAt'])
    except (OSError, ValueError, KeyError): pass
A = Path('/home/vantt/.fgos/runtime/provider-capacity/audit.jsonl')
for n, line in enumerate(A.open(), 1):
    d = json.loads(line)
    if d.get('provider') in ('gemini', 'gemini-lite') and (
       d.get('assignmentId', '').startswith('unit-run-1796336992607-f113cad7') or
       n in (1078, 1080)):
        print('AUDIT', n, d)
PY
```

Quarantine ages are subtraction of the saved `boundAt` and audit `at`, not file mtimes. State is mutable; its current quarantine may change after this report. The saved unit accountState overlay and the audit event identify the historical observation.

## Verification of the brief

- (a) Account-pair counts and all failed Gemini IDs are reproducible; exact quota text, quarantine times/age, December 4 skipped bindings and the phase-13 boundary are named above. Current private inventory and the historical lead's exact host explain remain explicitly unconfirmed.
- (b) Output cap versus soft timeout is proved with gate records and byte accounting; the prior delta fix is identified by implementation and landing commits. GLM's 28 pre-change runs split 27 lease refusals plus one compaction/no-report, with six later lease refusals separated.
- (c) Original 104 = 104 verdict-blocked; 0 provider-blocked, 0 other. The 17 later blocked are separated. Textual cause buckets and the distinction between truthful refusal and unsuccessful delivery are explicit. No unsupported claim that every external blocker was independently validated.
- (d) A complete bind-to-stop trace, the absence of a next candidate, four occupant intervals, ten lane waits, and the unequal explain/account views are recorded with source locations.
- The bounded metrics rerun and artifact census both returned **1,527**. The first report replay check exposed an empty pre-launch `gate-exit.json`; the replay now reports that unavailable record instead of trying to decode it. Both embedded Python replays were then executed successfully, followed by section/source-path checks (see verification command below). No test suite was launched: this phase changes no executable behavior, and its Verify step is the evidence/report check, not phase 17's Rust suites or live-unit gate.
- No backlog row is closed here. p-atqxw6gly4 needs phase 17's long-brief proof or the authorized route-order outcome. p-xfydaawll4 still needs the owner's model-ladder placement decision; this diagnosis does not invent one. p-ufhofv22m3 remains open on implementation and the later per-route metrics window.

Verification command (run against this report, not product code):

```sh
python3 - <<'PY'
from pathlib import Path
import re, subprocess
p = Path('plans/261204-1134-tiers-0-8-late-rows/reports/phase-16-run-reliability.md')
s = p.read_text()
blocks = re.findall(r"```sh\npython3 - <<'PY'\n(.*?)\nPY\n```", s, re.S)
# Only the two evidence replays; do not recursively run this verification block.
for i, code in enumerate(blocks[:2], 1):
    r = subprocess.run(['python3', '-c', code], capture_output=True, text=True)
    print('replay', i, 'exit', r.returncode, 'output-lines', len(r.stdout.splitlines()))
    assert r.returncode == 0, r.stderr
for heading in ['## (a)', '## (b)', '## (c)', '## (d)', '## Fix list']:
    assert heading in s, heading
paths = set(re.findall(r'`((?:packages|apps|core)/[^` :;]+)', s))
assert all(Path(p).exists() for p in paths), paths
print('VERIFY PASS: replays, required sections, explicit source-path existence')
PY
```

Verification output:

```text
Evidence replay blocks plus verify: 3
replay 1 exit 0 output-lines 588
replay 2 exit 0 output-lines 158
VERIFY PASS: replays, required sections, explicit source-path existence
```

Preview attempt: `mdview open /home/vantt/projects/forgent-worktrees/261204-1134-tiers-0-8-late-rows-p16/plans/261204-1134-tiers-0-8-late-rows/reports/phase-16-run-reliability.md` was refused with `attempt to write a readonly database` (SQLite code 8). No preview URL was created; the cage was not bypassed.

## Fix list — phase 17 input

Each **in** row names only files already admitted by phase 17. Each **out** row is a remainder for the lead/secretary, not authorization to edit outside this assignment. A row says what behavior it addresses; no row alone claims closure of the broad reliability item.

| Cause and evidence | Smallest cause-aligned fix / owning proof | Files | In / out and row closure |
|---|---|---|---|
| Started seat times out or exits without a report and the unit ends before Claude: `1796360262449-94d84dc2`, GLM `1796170123253-5662385f`; `run.rs:1557-1559` | Extend the existing walk to **settled execution-timeout and no-report** failures only when the prior worker is closed and the writing seat provably changed no path/HEAD. Reuse existing partial-write, pin, failed-account, tried-candidate and launch-ceiling guards; never quarantine a provider merely for a local timeout. Keep the current 35-minute ceiling pending a justified bound. Extend `a_pool_member_that_fails_to_start_is_followed_by_the_next_member_in_the_same_run` (unit_run.rs:3038) with started-timeout/no-report -> next candidate and partial-write/pin countercases. | `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/src/unit_run/provider_limit.rs`, `packages/execution/engine/tests/unit_run.rs` | **in**. Addresses p-ufhofv22m3 and the failover part of p-atqxw6gly4; neither closes until the real route proof and later metrics criterion are met. |
| A known lane-pool-full refusal is treated like a lost brief and repeats the same 900-second wait: five units / ten waits above; `run.rs:1978-2004`, `provider_limit.rs:158-169,229-231` | Distinguish machine pool saturation from a lost delivered brief using the existing receipt's start-refused reason. End that attempt chain with a named not-started/pool-full result rather than automatically re-waiting on the same global pool. Preserve the one lost-brief retry for genuine delivery loss. Extend the owning unit-run retry proof and prove no next provider is launched just to wait for the same seat. Do not alter kernel lock ownership or raise the ceiling. | `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/src/unit_run/provider_limit.rs`, `packages/execution/engine/tests/unit_run.rs` | **in**. Removes repeated waiting for p-ufhofv22m3; it does not itself make four busy seats free or satisfy a stalled-work progress detector. |
| Active quarantine survives a genuinely fresh login; phase-13 prerequisite. The observed tetnu/mucdong locks instead follow actual quota replies, and passing quota/auth probes already clear (`state.rs:1176-1195`). | Consume phase 13's fresh-login/passing-probe recovery and tests; verify it retains a still-failing known-reset quota lock. Do **not** duplicate phase 13 or clear these accounts without such evidence. | `packages/execution/engine/src/accounts/state.rs`, `packages/execution/engine/tests/accounts.rs` (phase 13 owns the initial change) | **in**, dependency verification only; p-5tgrsqevy3 closes through phase 13's proof, not because this report found a working different account. Does not close all of p-ufhofv22m3. |
| Output meter still counts repeated completed thinking/message/tool payloads: `1796360252711-6891f601`, counted 10,514,115; `supervise.rs:455-542` | Extend the existing meter to count substantive completed text/tool output once, not duplicated transport snapshots/context framing. Extend `streamed_delta_lines_do_not_stop_a_run_but_real_output_past_the_limit_does` with the recorded completed-event shapes, retaining the true-output cap proof. Do not undo the delta fix or just increase the cap. | `packages/run-supervisor/rust/src/supervise.rs`, `packages/run-supervisor/rust/tests/lanes.rs`, its existing `tests/fixtures/pi-stream-sample.jsonl` | **out**: supervise.rs and the fixture are outside phase 17's footprint. Lead requests a footprint/phase decision through coordination-help. Addresses residual p-atqxw6gly4/p-ufhofv22m3; prior rows' delta behavior remains fixed. |
| Source maps output-limit to blocked/person wait, although it is a machine resource stop: `settle_attempt.rs:164-171`; p-vub24ygqlv's 92a43ab255 differs from sampled live infra result | Correct the writer-side stop mapping to a named resource/infrastructure failure and carry cause through result and safe fallback, preserving real human prompts as blocked. Extend `an_output_limit_stop_settles_with_the_limit_named_as_its_cause` (settlement.rs:1674), not only the read classifier. Check activated Rust bytes before declaring source behavior shipped. | `packages/execution/engine/src/steps/settle_attempt.rs`, `packages/execution/engine/tests/settlement.rs`, potentially the owning `packages/execution/rust/src/run_result/writer.rs`; in-scope unit_run/read-classifier files only as required by that full change | **out**: writer-side files and settlement test are outside phase 17. Addresses future false blocked counts and p-ufhofv22m3, **not** the original Claude 104. |
| Working tetcu72 is not one of the selected accounts; a confined explain hides inventory and reports pool-unusable: saved binding vs `machine.rs:229-240` | Host operator reads the existing account door and same-input explain, confirms which accounts are declared, and binds/probes the intended working account through the existing door. Change machine account inventory only with its authority; do not copy logins or expose private inventory to workers. Explain should state unavailable-confined rather than imply a host-certified empty pool. | Machine's `~/.fgos/private/accounts.yaml` only if authorized; `apps/fgos/src/wiring/dispatch_decide.rs` / config account-view projection if diagnostic wording needs code | **out**: machine/global config, private reads and dispatch_decide.rs are outside phase 17. No new grant is implicit. This is the remaining host replay for p-2gucjbaqev's reported recurrence and p-ufhofv22m3. |
| Claude truthfully reports denied required commands or inputs (74 permission, 23 needsWrites, 7 other pre): transcript 717dc85c...:38/41/42, golden-contract example | Repair the specific brief's input transport/footprint or have its already-authorized host executor perform the required host step. Periodic review must have a permissible read route before rerun. Never relabel its blocked result as success, widen grants implicitly, or weaken failing goldens. | Owning phase briefs/input artifacts; periodic-review confinement/permission configuration and owner-approved host route as needed | **out**: broader briefs/config/permission boundary, p-vxklimatrs already an owner pick. No classifier change is justified for the 104; p-ufhofv22m3 cannot close by reclassification. |
| Gemini's old 3.8 names failed, but Hydrogen is accepted in owner's valid/invalid-name hand tests; Neon/Carbon/Orchestrator placement unsettled | Keep valid Hydrogen IDs now; obtain owner's ladder/effort choice and verify one real Gemini unit once its account is usable. Do not choose a new model merely to hide account quotas. | `.fgos/config.yaml` modelPolicies only after the model choice; account readiness outside that file | **out** for the unsettled owner pick, even though modelPolicies itself is an allowed path. p-xfydaawll4 remains open; historical 3.8 failures do not justify claiming the present Hydrogen table broken. |
| Thinking bytes keep silence timer active; 90-minute idle exceeds the 35-minute attempt, but successful DeepSeek work takes up to 1738.229 s | Retain an evidence-backed bound and implement safe timeout failover (first row). A shorter route-specific bound or semantic-progress detector needs a separate evaluated design, not a guessed 5-minute cutoff. Do not restore DeepSeek ahead of Claude until a long-brief unit finishes; leave ce8a0f00dc's order otherwise. | A global timeout change would touch `.fgos/config.yaml` outside modelPolicies/roles; a semantic activity change touches `packages/agent-protocol/rust/src/direct/mod.rs` and supervisor watch code | **out** for shortening/progress redesign: outside allowed config subsection/source footprint and potentially new mechanism. Current order is retained, no config write here. p-atqxw6gly4 and p-ufhofv22m3 remain subject to their full acceptance proofs. |
