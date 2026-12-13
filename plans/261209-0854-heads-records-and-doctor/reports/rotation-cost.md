# Head rotation token cost — 2026-12-09

## Decision summary

Two completed, existing rotations were measured; no rotation or head was started. **The first successor API request alone consumed 62,234–63,049 new input tokens (almost all cache creation), plus 21,762–28,091 cache-read tokens.** At the backlog's eight rotations/day for one head, that is **497,872–504,392 new input tokens/day**, plus **174,096–224,728 cache-read tokens/day**, before subsequent startup calls. These are observed token counts, not prices or a causal estimate of savings from changing a threshold.

The opening is only about 16–17 kB; it is not the whole model context. Rules, skill catalog, tool definitions and subsequent reads explain why opening bytes alone substantially understate usage. Neither sampled first request was fully cold: both report cache hits. The thresholds are the owner's to change; none was changed here.

## Thresholds in force (unchanged)

- `core/config-standard/sessionRotation.yaml`: global soft **0.4**, hard **0.7**, quota **0.9**, fallback window **1,000,000** tokens; secretary and supervisor standard soft **0.15** (owner decision 2026-11-21). No persona hard override, so hard inherits 0.7.
- **Project override**, read on 2026-12-09 from `/home/vantt/projects/forgent/.fgos/config.yaml`, `sessionRotation.personas`: secretary `{soft: 0.3}`, supervisor `{soft: 0.3}`. Thus the currently configured effective soft is **0.30 for both heads**, not the standard's 0.15. The machine's `/home/vantt/.fgos/config.yaml`, machine `config.json` and project `config.json` contain no `sessionRotation` key. These files were read only.
- The two successor envelopes' release payloads also contain the same standard values (paths under `payloadRoot/core/config-standard/sessionRotation.yaml`). Historical project config snapshots were not available from these run records; the secretary's 0.302567 soft trace is consistent with 0.30, but is not proof of an exact historical configured value. The supervisor rotation is quota-triggered hard, not evidence that context reached 0.7.

## Sources and completed-rotation identity

All runtime paths below are relative to **`/home/vantt/projects/forgent/.fgos/`**, not this linked worktree (which has no `.fgos`). These are machine-local evidence, not portable repository links.

| Label | Lineage / rotation time UTC | Successor / completion evidence | Handoff |
|---|---|---|---|
| S | `secretary-miu`, 2026-12-07 09:20:34.849, soft | `assignments/head-secretary-miu-97/runs/01/`; envelope session generation 97; lineage `rotation.log` records `rotated:true`, `gen:97`, `oldEnded:true`, key `cmd_1796635235191_ef958d04` | `runtime/session-rotation/secretary-miu/261207-0920-1d8cb66b.md`, rotation id `66a8fc3c06ac23eb` |
| V | `supervisor-forgent`, 2026-11-28 11:01:49.598, hard / weekly quota | `assignments/head-supervisor-forgent-902/runs/01/`; envelope session generation 902; lineage `rotation.log` records `rotated:true`, `gen:902`, `oldEnded:true`, key `cmd_1795863709972_5eca7d3e` | `runtime/session-rotation/supervisor-forgent/261128-1101-5bf94694.md`, rotation id `ae64149ee0d2a8ee` |

Both `brief-1.md` files embed their respective handoff exactly once. Generations are matched by the envelope, embedded handoff/rotation id and completed rotation log, not by today's `placement.json`. Today's supervisor `latest.json` points to a later **failed** quota rotation (2026-12-05); `incidents.jsonl` records `bind-refused`, successor `none`. That attempt was excluded; a stop trace outcome `started` alone does not prove a rotation completed.

### Existing stop-trace behavior verified, not rebuilt

The spec already names the threshold in §8.3 and the host's trace in §8.8, “Stop, any head”; the standard already configures it. `src/session-rotation/rotate.mjs`, `recordStopTrace`, appends the host's stop facts and outcome. Two real traces were opened. Exact successful-request lines:

S, `runtime/session-rotation/secretary-miu/stop-trace.jsonl:914`:

```json
{"at":"2026-12-07T09:20:34.849Z","fraction":0.302567,"source":"sidecar","stale":false,"decision":"at-or-above-soft","reason":"soft","outcome":"started"}
```

V, `runtime/session-rotation/supervisor-forgent/stop-trace.jsonl:530`:

```json
{"at":"2026-11-28T11:01:49.598Z","fraction":0.13703,"source":"sidecar","stale":false,"decision":"weekly-quota-near-limit","reason":"hard","outcome":"started"}
```

Completion is established separately by the rotation logs above. Their predecessor sidecars report `context_window_size:1000000`: S under `assignments/head-secretary-miu-96/runs/01/protected/session/-home-vantt-projects-forgent/1d8cb66b-6948-4683-b7c4-62ec239fe79a.context-sidecar.jsonl` (last line, `ts:1796635235771`); V under `assignments/head-supervisor-forgent-901/runs/01/protected/session/-home-vantt-projects-forgent/5bf94694-b0a3-47b2-9984-390c4ea4c2b2.context-sidecar.jsonl` (last line, `ts:1795863709938`). Thus predecessor context = fraction × actual window, not successor usage.

## First successor request and opening size

Transcript paths relative to each successor's `runs/01/`:

- S: `protected/session/-home-vantt-projects-forgent/7a123d87-65d2-4459-bdd9-7850b74f0a4d.jsonl`, first usage line **38**, timestamp `2026-12-07T09:20:41.079Z`.
- V: `protected/session/-home-vantt-projects-forgent/b23dd63c-543e-4ed7-b140-922977da8b9f.jsonl`, first usage line **37**, timestamp `2026-11-28T11:02:03.695Z`.

| Rotation / generation | Predecessor fraction × window | Opening UTF-8 bytes (handoff + other start context) | First request `input_tokens` | First request `cache_creation_input_tokens` | First request `cache_read_input_tokens` | Total input processed |
|---|---:|---:|---:|---:|---:|---:|
| S / 97 | 0.302567 × 1,000,000 = **302,567** | **16,140** = 489 + 15,651 | **2** | **63,047** | **21,762** | **84,811** |
| V / 902 | 0.137030 × 1,000,000 = **137,030** | **16,868** = 1,650 + 15,218 | **2** | **62,232** | **28,091** | **90,325** |

Opening source: byte count of `brief-1.md`, subtracting the exact embedded handoff once to isolate the other start context. Do **not** add the handoff again. Character counts: S **16,100** = 489 + 15,611; V **16,828** = 1,650 + 15,178. For comparison only, characters / 4 gives **4,025** and **4,207 estimated tokens** respectively; these are not substitutes for the transcript usage and exclude CLI-injected system text.

Usage source: each assistant message's `message.usage` fields. New input = `input_tokens + cache_creation_input_tokens`; total processed input also includes `cache_read_input_tokens`. These are distinct accounting buckets. Multiple JSONL entries with the same `message.id` repeat usage for text/tool blocks: count once per message id, and do not add the nested `iterations` counters again. Output tokens are excluded from input figures.

## Startup beyond the first request

“Before useful work” needs an explicit boundary. In S the first conversational turn only checks questions, acknowledges rotation and recreates the handed-over cron, then ends at transcript line 82; it explicitly says the backlog and discussions were **not yet reread**. This is an observed startup lower bound, not a completed portfolio reload. In V, four setup requests check questions, acknowledge rotation and load the supervisor skill; the fifth request (line 82) issues the first operational queue inspection. Its input includes the skill text, so the startup-to-first-useful-action measure includes that request, but excludes the queue's returned data and all subsequent operational work.

| Sample / boundary | Unique API requests (first usage line numbers) | Uncached input | Cache creation | Cache reads | New input | Total processed input |
|---|---|---:|---:|---:|---:|---:|
| S, first turn through line 82 (portfolio reload incomplete) | 4: 38, 55, 77, 82 | 10 | 65,470 | 278,649 | **65,480** | **344,129** |
| V, through first operational queue call | 5: 37, 52, 61, 69, 82 | 12 | 68,433 | 390,684 | **68,445** | **459,129** |

Auditable per-request triples (`input`, `cache creation`, `cache read`): S `(2,63047,21762)`, `(2,226,84809)`, `(4,2008,85035)`, `(2,189,87043)`; V `(2,62232,28091)`, `(2,205,90323)`, `(2,223,90528)`, `(4,240,90751)`, `(2,5533,90991)`.

V's full first conversational turn ends at line 178 after **14** unique API requests: input **30**, cache creation **83,235**, cache reads **1,349,840**, new input **83,265**. It inspects leads and writes/closes a wake report; counting that whole turn as rotation overhead would incorrectly include useful work. Neither startup measurement isolates the incremental cost versus keeping the predecessor alive.

## Eight rotations per day: owner-facing arithmetic

The row `plans/backlog-archive/p-lkbkcthzmi-the-secretary-rotates-every-one-to-two-hours-and-no-owner-visible-threshold-explains-it.md`, “Why”, records **eight soft rotations on 2026-11-23** for one head. That is **8/day**, equivalent to 24/8 = **3 hours per rotation averaged over a full day**, not a uniform observed schedule or a forecast. Apply that count to each sample separately; do not add the heads together.

| Basis × 8/day | New input/day | Cache-read input/day | Total processed input/day |
|---|---:|---:|---:|
| S, first request only | **504,392** | **174,096** | **678,488** |
| V, first request only | **497,872** | **224,728** | **722,600** |
| S, observed startup first turn (incomplete reload) | **523,840** | **2,229,192** | **2,753,032** |
| V, startup through first operational queue call | **547,560** | **3,125,472** | **3,673,032** |

These counts are not dollar equivalents: cache creation and reads have different pricing, and provider/account cache reuse varies. Raising a context threshold does not address quota-triggered rotation (V). The measured startup cost makes threshold review worthwhile, but does not establish a safe new value or a linear saving; no threshold recommendation was implemented.

## Limitations, document placement and verification

- Real transcripts and predecessor sidecars were readable from this sandbox; no usage fallback was needed. `fgos metrics query --kind fgos.run.settled --json` was **not requested directly**: the plan assigns that host step to the lead's coordination-help route, and this assignment is not a lifecycle driver. No settled-run metrics export was supplied. Transcript usage supplies the narrower startup measurement without confusing whole-run usage with rotation cost.
- No complete historical effective config snapshot or tokenized system/start-context breakdown was supplied. Opening bytes measure the delivered brief only; the transcript's input buckets measure the larger actual API context. S's deferred portfolio reload is named measurement debt, not silently counted as zero or complete.
- This is two samples, different dates and rotation reasons, not a representative distribution. Runtime artifacts may be pruned; source paths and exact trace/usage numbers are recorded here for audit.
- Documentation placement: grow Session Host §8.8 next to “Stop, any head”, as the brief requires; the report is phase evidence, not a second product authority. `fgos doc locate` with the existing phase file as the scoped draft initially lacked the worktree store, then timed out at 60 seconds; a read-only retry with explicit main `--dir` returned the Session Host rotation sections and mentions. No scratch file outside the allowed scope was written. Generic phase terms (`decision`, `reason`, `outcome`, `code:review`) produce unrelated/truncated mentions; this measurement changes none of their contracts. Only the Session Host measurement statement is grown. Convention lookup was run; its generic timestamped report suggestion was not used because this assignment explicitly fixes `reports/rotation-cost.md`.
- Verification: two completed rotations joined to successor envelopes and handoffs; usage deduplicated by message id; opening byte/character counts and ×8 arithmetic checked from read-only runtime files. `node scripts/doc-health.mjs` passed (634 platform documents, 3,010 local links, zero findings); `git diff --check` passed. Markdown preview via `mdview open` failed because its database is read-only in this sandbox; no preview URL was available. Only this report and one added spec line are authorized. Config is unchanged; verify with `git diff --exit-code -- core/config-standard/sessionRotation.yaml` and `rg 'sessionRotation' core/config-standard`. No code symbols changed, so code impact analysis and runtime test suites are not required for this measurement-only phase; integrated full gates belong to phase 6.
